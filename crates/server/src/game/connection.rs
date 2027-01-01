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
use tokio::sync::{mpsc, oneshot, watch};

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
    let mut connection = Connection {
        game,
        peer: Peer::new(messages, cancel),
        binding: None,
        arrivals: VecDeque::new(),
    };

    loop {
        tokio::select! {
            biased;
            _ = cancelled.changed() => break,
            Some(value) = outbound.recv() => {
                let send = socket.send(Message::Text(value.to_string().into()));
                if !matches!(tokio::time::timeout(Duration::from_secs(5), send).await, Ok(Ok(()))) {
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
                Some(Ok(Message::Ping(_) | Message::Pong(_))) => {},
                _ => break,
            },
        }
    }

    if let Some(binding) = connection.binding {
        let _ = binding
            .room
            .send(
                Event::Disconnect {
                    participant_id: binding.participant_id,
                    peer: connection.peer,
                },
                &connection.game.inner.clock,
            )
            .await;
    }
    let _ = tokio::time::timeout(Duration::from_secs(1), socket.send(Message::Close(None))).await;
}

impl Connection {
    async fn handle_text(&mut self, text: &str) {
        let parsed = read_request(text);
        let id = parsed
            .as_ref()
            .ok()
            .map(|request| request.request_id.as_str());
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
