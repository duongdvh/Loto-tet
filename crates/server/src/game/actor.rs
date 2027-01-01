mod commands;

use std::{collections::BTreeMap, future::pending};

use loto_core::{GameError, Role, Room};
use serde_json::{json, Value};
use tokio::sync::{mpsc, oneshot};

use super::{
    protocol::{Command, Error},
    snapshot::{build_private_state, build_public_state, get_role_name},
    Game, Peer, SESSION_RETENTION_MS,
};

pub(super) enum Event {
    Open {
        opening: Opening,
        request_id: String,
        peer: Peer,
        reply: oneshot::Sender<Result<String, Error>>,
    },
    Command {
        participant_id: String,
        peer: Peer,
        request_id: String,
        command: Command,
    },
    Disconnect {
        participant_id: String,
        peer: Peer,
    },
}

pub(super) enum Opening {
    Host { participant_id: String },
    Join { name: String, role: Role },
    Resume { session_token: String },
}

struct Session {
    token: String,
    host_token: Option<String>,
    peer: Option<Peer>,
    expires_at_ms: Option<u64>,
}

pub(super) struct Actor {
    game: Game,
    room: Room,
    sessions: BTreeMap<String, Session>,
    sender: mpsc::WeakSender<Event>,
    published_revision: u64,
    opening_deadline_ms: Option<u64>,
}

impl Actor {
    pub fn new(game: Game, room: Room, sender: &mpsc::Sender<Event>) -> Self {
        let deadline_ms = game.inner.clock.now_ms().saturating_add(5_000);
        Self {
            game,
            room,
            sessions: BTreeMap::new(),
            sender: sender.downgrade(),
            published_revision: 0,
            opening_deadline_ms: Some(deadline_ms),
        }
    }

    pub async fn run(mut self, mut inbox: mpsc::Receiver<Event>) {
        loop {
            let deadline_ms = self.get_deadline_ms();
            let wait = async {
                match deadline_ms {
                    Some(ms) => tokio::time::sleep(self.game.inner.clock.delay(ms)).await,
                    None => pending::<()>().await,
                }
            };
            let event = tokio::select! {
                event = inbox.recv() => match event { Some(event) => Some(event), None => break },
                () = wait => None,
            };
            let now_ms = self.game.inner.clock.now_ms();
            self.room.advance(now_ms);
            self.sessions
                .retain(|_, session| session.expires_at_ms.is_none_or(|ms| now_ms < ms));
            if self.room.can_drop(now_ms) || self.opening_deadline_ms.is_some_and(|ms| now_ms >= ms)
            {
                break;
            }
            self.sync_host_tokens();
            if let Some(event) = event {
                self.handle_event(event, now_ms);
            }
            self.publish_changes();
        }
        self.unregister();
    }

    fn get_deadline_ms(&self) -> Option<u64> {
        let has_candidate = self
            .room
            .get_participants()
            .any(|participant| participant.role == Role::Player && participant.is_connected);
        [
            self.room.get_next_draw_at_ms(),
            self.room
                .get_claim_window()
                .map(|window| window.closes_at_ms),
            self.room
                .get_host_transfer_at_ms()
                .filter(|_| has_candidate),
            self.sessions
                .values()
                .filter_map(|session| session.expires_at_ms)
                .min(),
            self.opening_deadline_ms,
        ]
        .into_iter()
        .flatten()
        .min()
    }

    fn unregister(&self) {
        if let (Some(sender), Ok(mut rooms)) = (self.sender.upgrade(), self.game.inner.rooms.lock())
        {
            let code = self.room.get_room_code();
            if rooms
                .get(code)
                .is_some_and(|room| room.same_channel(&sender))
            {
                rooms.remove(code);
            }
        }
    }

    fn handle_event(&mut self, event: Event, now_ms: u64) {
        match event {
            Event::Open {
                opening,
                request_id,
                peer,
                reply,
            } => {
                if !reply.is_closed() {
                    let outcome = self.open(opening, &request_id, &peer, now_ms);
                    if let Err(Ok(id)) = reply.send(outcome) {
                        let _ = self.disconnect(&id, &peer, now_ms);
                    }
                }
            }
            Event::Command {
                participant_id,
                peer,
                request_id,
                command,
            } => {
                let outcome = self.execute(&participant_id, &peer, command, &request_id, now_ms);
                match outcome {
                    Ok(reply) => peer.send(reply),
                    Err(error) => peer.send(error.reply(Some(&request_id))),
                }
                self.sync_host_tokens();
            }
            Event::Disconnect {
                participant_id,
                peer,
            } => {
                let _ = self.disconnect(&participant_id, &peer, now_ms);
            }
        }
    }

    fn open(
        &mut self,
        opening: Opening,
        request_id: &str,
        peer: &Peer,
        now_ms: u64,
    ) -> Result<String, Error> {
        let fresh_host_token = self.game.get_token()?;
        let (participant_id, previous_role) = match opening {
            Opening::Host { participant_id } => {
                self.insert_session(&participant_id, self.game.get_token()?);
                self.opening_deadline_ms = None;
                (participant_id, Role::Host)
            }
            Opening::Join { name, role } => {
                let id = self.game.get_token()?;
                let token = self.game.get_token()?;
                self.room.join(&id, &name, role, now_ms)?;
                self.insert_session(&id, token);
                (id, role)
            }
            Opening::Resume { session_token } => {
                let id = self
                    .sessions
                    .iter()
                    .find(|(_, session)| matches_token(&session.token, &session_token))
                    .map(|(id, _)| id.clone())
                    .ok_or(GameError::InvalidSessionToken)?;
                let role = self.get_role(&id)?;
                self.room.reconnect(&id, now_ms)?;
                (id, role)
            }
        };

        let role = self.get_role(&participant_id)?;
        let session = self
            .sessions
            .get_mut(&participant_id)
            .ok_or(GameError::InvalidSessionToken)?;
        if let Some(previous) = session.peer.replace(peer.clone()) {
            previous.close();
        }
        session.expires_at_ms = None;
        session.host_token = (role == Role::Host).then_some(fresh_host_token);
        peer.send(json!({"type":"session_ready","request_id":request_id,"room_code":self.room.get_room_code(),
            "participant_id":participant_id,"role":get_role_name(role),"session_token":session.token,
            "host_token":session.host_token}));
        if role == Role::Host && previous_role != Role::Host {
            peer.send(json!({"type":"host_granted","host_token":session.host_token}));
        }
        self.sync_host_tokens();
        if self.published_revision == self.room.get_revision() {
            self.send_state(
                &participant_id,
                peer,
                &build_public_state(&self.room, &self.game.inner.clock),
            );
        }
        Ok(participant_id)
    }

    fn insert_session(&mut self, id: &str, token: String) {
        self.sessions.insert(
            id.to_owned(),
            Session {
                token,
                host_token: None,
                peer: None,
                expires_at_ms: None,
            },
        );
    }

    fn get_role(&self, id: &str) -> Result<Role, Error> {
        self.room
            .get_participants()
            .find(|participant| participant.participant_id == id)
            .map(|participant| participant.role)
            .ok_or_else(|| GameError::NotInRoom.into())
    }

    fn disconnect(&mut self, id: &str, peer: &Peer, now_ms: u64) -> Result<(), Error> {
        self.require_current_peer(id, peer)?;
        self.room.disconnect(id, now_ms)?;
        let session = self.sessions.get_mut(id).ok_or(GameError::NotInRoom)?;
        session.peer = None;
        session.host_token = None;
        session.expires_at_ms = Some(now_ms.saturating_add(SESSION_RETENTION_MS));
        Ok(())
    }

    fn require_current_peer(&self, id: &str, peer: &Peer) -> Result<&Session, Error> {
        self.sessions
            .get(id)
            .filter(|session| {
                session
                    .peer
                    .as_ref()
                    .is_some_and(|current| current.matches(peer))
            })
            .ok_or_else(|| GameError::NotInRoom.into())
    }

    fn sync_host_tokens(&mut self) {
        let host_id = self
            .room
            .get_participants()
            .find(|participant| participant.role == Role::Host && participant.is_connected)
            .map(|participant| participant.participant_id.as_str());
        for (id, session) in &mut self.sessions {
            if host_id != Some(id) {
                session.host_token = None;
            } else if let Some(peer) = session
                .peer
                .as_ref()
                .filter(|_| session.host_token.is_none())
            {
                match self.game.get_token() {
                    Ok(token) => {
                        peer.send(json!({"type":"host_granted","host_token":token}));
                        session.host_token = Some(token);
                    }
                    Err(_) => peer.close(),
                }
            }
        }
    }

    fn publish_changes(&mut self) {
        let revision = self.room.get_revision();
        if revision == self.published_revision {
            return;
        }
        self.published_revision = revision;
        let public = build_public_state(&self.room, &self.game.inner.clock);
        for (id, session) in &self.sessions {
            if let Some(peer) = &session.peer {
                self.send_state(id, peer, &public);
            }
        }
    }

    fn send_state(&self, id: &str, peer: &Peer, public: &Value) {
        let private = self.room.get_private_state(id).map(build_private_state);
        peer.send(json!({"type":"state","room":public,"private":private}));
    }

    fn broadcast(&self, event: &Value) {
        for peer in self
            .sessions
            .values()
            .filter_map(|session| session.peer.as_ref())
        {
            peer.send(event.clone());
        }
    }
}

fn matches_token(expected: &str, supplied: &str) -> bool {
    expected.len() == supplied.len()
        && expected
            .bytes()
            .zip(supplied.bytes())
            .fold(0, |difference, (a, b)| difference | (a ^ b))
            == 0
}
