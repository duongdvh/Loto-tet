use std::{collections::VecDeque, time::Duration};

use axum::{
    extract::{
        ws::{Message, WebSocket, WebSocketUpgrade},
        State,
    },
    http::{header, HeaderMap, StatusCode, Uri},
    response::{IntoResponse, Response},
};
use loto_core::GameError;
use serde_json::Value;
use tokio::{
    sync::{mpsc, oneshot, watch},
    time::{self, Instant, MissedTickBehavior},
};

use super::{
    actor::{Event, Opening},
    mailbox::Mailbox,
    protocol::{read_request, Command, Error, Request},
    Game,
};

const MAX_MESSAGE_BYTES: usize = 4_096;
const MAX_REQUESTS_PER_SECOND: usize = 12;

#[derive(Clone)]
pub(super) struct Peer {
    messages: mpsc::Sender<Value>,
    cancel: watch::Sender<bool>,
}

impl Peer {
    pub(super) fn new(messages: mpsc::Sender<Value>, cancel: watch::Sender<bool>) -> Self {
        Self { messages, cancel }
    }

    pub(super) fn send(&self, value: Value) {
        if self.messages.try_send(value).is_err() {
            self.close();
        }
    }

    pub(super) fn close(&self) {
        self.cancel.send_replace(true);
    }

    pub(super) fn matches(&self, other: &Self) -> bool {
        self.messages.same_channel(&other.messages)
    }
}

struct Connection {
    game: Game,
    peer: Peer,
    binding: Option<Binding>,
    arrivals: VecDeque<u64>,
}

struct Binding {
    room: Mailbox,
    participant_id: String,
}

pub(crate) async fn upgrade(
    State(game): State<Game>,
    headers: HeaderMap,
    ws: WebSocketUpgrade,
) -> Response {
    if !is_allowed_origin(&headers) {
        return StatusCode::FORBIDDEN.into_response();
    }
    ws.max_frame_size(MAX_MESSAGE_BYTES)
        .max_message_size(MAX_MESSAGE_BYTES)
        .on_upgrade(move |socket| serve_socket(socket, game))
}

fn is_allowed_origin(headers: &HeaderMap) -> bool {
    let Some(origin) = headers.get(header::ORIGIN) else {
        return true;
    };
    let origin = origin
        .to_str()
        .ok()
        .and_then(|origin| origin.parse::<Uri>().ok());
    let host = headers
        .get(header::HOST)
        .and_then(|host| host.to_str().ok());
    origin.is_some_and(|origin| {
        matches!(origin.scheme_str(), Some("http" | "https"))
            && origin
                .path_and_query()
                .is_none_or(|path| path.as_str() == "/")
            && origin
                .authority()
                .zip(host)
                .is_some_and(|(authority, host)| authority.as_str().eq_ignore_ascii_case(host))
    })
}

async fn serve_socket(mut socket: WebSocket, game: Game) {
    let (messages, mut outbound) = mpsc::channel(32);
    let (cancel, mut cancelled) = watch::channel(false);
    let heartbeat_interval = game.inner.heartbeat_interval;
    let mut connection = Connection {
        game,
        peer: Peer::new(messages, cancel),
        binding: None,
        arrivals: VecDeque::new(),
    };

    poll_socket(
        &mut socket,
        &mut connection,
        &mut outbound,
        &mut cancelled,
        heartbeat_interval,
    )
    .await;
    connection.disconnect().await;
    let _ = time::timeout(Duration::from_secs(1), socket.send(Message::Close(None))).await;
}

async fn poll_socket(
    socket: &mut WebSocket,
    connection: &mut Connection,
    outbound: &mut mpsc::Receiver<Value>,
    cancelled: &mut watch::Receiver<bool>,
    heartbeat_interval: Duration,
) {
    let start = Instant::now() + heartbeat_interval;
    let mut heartbeat = time::interval_at(start, heartbeat_interval);
    heartbeat.set_missed_tick_behavior(MissedTickBehavior::Delay);
    let mut ping_index = 0_u64;
    let mut pending_pong = None;

    loop {
        tokio::select! {
            biased;
            _ = cancelled.changed() => break,
            _ = heartbeat.tick() => {
                if pending_pong.is_some() {
                    break;
                }
                ping_index = ping_index.wrapping_add(1);
                let ping = ping_index.to_be_bytes();
                if !send_frame(socket, Message::Ping(ping.to_vec().into())).await {
                    break;
                }
                pending_pong = Some(ping);
                // A slow write must not consume the time allowed for the reply.
                heartbeat.reset();
            }
            Some(value) = outbound.recv() => {
                if !send_frame(socket, Message::Text(value.to_string().into())).await {
                    break;
                }
            }
            incoming = socket.recv() => match incoming {
                Some(Ok(Message::Text(text))) => connection.handle_text(text.as_str()).await,
                Some(Ok(Message::Binary(_))) => {
                    if connection.allow_message(None) {
                        connection.peer.send(Error::INVALID_MESSAGE.reply(None));
                    }
                }
                Some(Ok(Message::Pong(payload))) => {
                    if pending_pong.as_ref().is_some_and(|ping| payload.as_ref() == ping) {
                        pending_pong = None;
                    }
                }
                Some(Ok(Message::Ping(_))) => {},
                _ => break,
            },
        }
    }
}

async fn send_frame(socket: &mut WebSocket, message: Message) -> bool {
    matches!(
        time::timeout(Duration::from_secs(5), socket.send(message)).await,
        Ok(Ok(()))
    )
}

impl Connection {
    async fn disconnect(self) {
        if let Some(binding) = self.binding {
            let _ = binding
                .room
                .send(
                    Event::Disconnect {
                        participant_id: binding.participant_id,
                        peer: self.peer,
                    },
                    &self.game.inner.clock,
                )
                .await;
        }
    }

    async fn handle_text(&mut self, text: &str) {
        let parsed = read_request(text);
        let id = match &parsed {
            Ok(request) => Some(request.request_id.as_str()),
            Err(reply) => reply.get("request_id").and_then(Value::as_str),
        };
        if !self.allow_message(id) {
            return;
        }
        let request = match parsed {
            Ok(request) => request,
            Err(reply) => {
                self.peer.send(reply);
                return;
            }
        };
        let Request {
            request_id,
            command,
        } = request;
        if let Err(error) = self.dispatch(&request_id, command).await {
            self.peer.send(error.reply(Some(&request_id)));
        }
    }

    fn allow_message(&mut self, id: Option<&str>) -> bool {
        let now_ms = self.game.inner.clock.now_ms();
        while self
            .arrivals
            .front()
            .is_some_and(|first_ms| now_ms.saturating_sub(*first_ms) >= 1_000)
        {
            self.arrivals.pop_front();
        }
        if self.arrivals.len() >= MAX_REQUESTS_PER_SECOND {
            self.peer
                .send(Error::from(GameError::RateLimited).reply(id));
            return false;
        }
        self.arrivals.push_back(now_ms);
        true
    }

    async fn dispatch(&mut self, request_id: &str, command: Command) -> Result<(), Error> {
        let is_open = matches!(
            command,
            Command::CreateRoom { .. } | Command::JoinRoom { .. } | Command::ResumeSession { .. }
        );
        if matches!(command, Command::Unknown) {
            return Err(Error::UNKNOWN_TYPE);
        }
        if let Some(binding) = &self.binding {
            if is_open {
                return Err(GameError::AlreadyInRoom.into());
            }
            let event = Event::Command {
                participant_id: binding.participant_id.clone(),
                peer: self.peer.clone(),
                request_id: request_id.to_owned(),
                command,
            };
            binding.room.try_send(event, &self.game.inner.clock)?;
            return Ok(());
        }

        let is_resume = matches!(command, Command::ResumeSession { .. });
        let (room, opening) = match command {
            Command::CreateRoom { name } => {
                let (room, participant_id) = self.game.create_room(&name)?;
                (room, Opening::Host { participant_id })
            }
            Command::JoinRoom {
                room_code,
                name,
                role,
            } => (
                self.game.find_room(&room_code)?,
                Opening::Join {
                    name,
                    role: role.into_core()?,
                },
            ),
            Command::ResumeSession {
                room_code,
                session_token,
            } => (
                self.game.find_room(&room_code).map_err(|error| {
                    if error.code == "ROOM_NOT_FOUND" {
                        GameError::InvalidSessionToken.into()
                    } else {
                        error
                    }
                })?,
                Opening::Resume { session_token },
            ),
            _ => return Err(GameError::NotInRoom.into()),
        };
        let (reply, result) = oneshot::channel();
        room.send(
            Event::Open {
                opening,
                request_id: request_id.to_owned(),
                peer: self.peer.clone(),
                reply,
            },
            &self.game.inner.clock,
        )
        .await
        .map_err(|_| get_closed_room_error(is_resume))?;
        let participant_id = result
            .await
            .map_err(|_| get_closed_room_error(is_resume))??;
        self.binding = Some(Binding {
            room,
            participant_id,
        });
        Ok(())
    }
}

fn get_closed_room_error(is_resume: bool) -> Error {
    if is_resume {
        GameError::InvalidSessionToken.into()
    } else {
        Error::ROOM_NOT_FOUND
    }
}
