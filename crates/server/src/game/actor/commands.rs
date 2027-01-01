use loto_core::{ClaimOutcome, GameError, Role};
use serde_json::{json, Value};

use super::{matches_token, Actor};
use crate::game::{
    protocol::{Command, Error},
    snapshot::get_reaction_name,
    Peer,
};

impl Actor {
    pub(super) fn execute(
        &mut self,
        id: &str,
        peer: &Peer,
        command: Command,
        request_id: &str,
        now_ms: u64,
    ) -> Result<Value, Error> {
        let session = self.require_current_peer(id, peer)?;
        if let Some(token) = command.host_token() {
            if self.get_role(id)? != Role::Host {
                return Err(GameError::Forbidden.into());
            }
            if !session
                .host_token
                .as_ref()
                .is_some_and(|expected| matches_token(expected, token))
            {
                return Err(Error::INVALID_HOST_TOKEN);
            }
        }

        match command {
            Command::SetWaiting { is_waiting } => self.room.set_waiting(id, is_waiting, now_ms)?,
            Command::SelectTickets { ticket_ids } => {
                self.room.select_tickets(id, &ticket_ids, now_ms)?
            }
            Command::SetRoundConfig { round_config, .. } => {
                self.room
                    .set_round_config(id, round_config.into_core()?, now_ms)?
            }
            Command::StartRound { .. } => {
                self.room
                    .start_round(id, &self.game.get_token()?, self.game.get_seed()?, now_ms)?
            }
            Command::SetNumberMarker {
                round_id,
                ticket_id,
                number,
                is_marked,
            } => self.room.set_number_marker(
                id,
                &round_id,
                (&ticket_id, number),
                is_marked,
                now_ms,
            )?,
            Command::Claim {
                round_id,
                draw_index,
                ticket_ids,
            } => return self.claim(id, request_id, &round_id, draw_index, &ticket_ids, now_ms),
            Command::SendReaction { reaction } => {
                let reaction = self.room.send_reaction(id, reaction.into_core()?, now_ms)?;
                self.broadcast(&json!({"type":"reaction","participant_id":id,
                    "reaction":get_reaction_name(reaction),"sent_at_ms":self.game.inner.clock.to_unix_ms(now_ms)}));
            }
            Command::TransferHost { participant_id, .. } => {
                self.room.transfer_host(id, &participant_id, now_ms)?
            }
            Command::ReturnToLobby { .. } => self.room.return_to_lobby(id, now_ms)?,
            Command::EndSession { .. } => self.room.end_session(id, now_ms)?,
            Command::Unknown => return Err(Error::UNKNOWN_TYPE),
            Command::CreateRoom { .. }
            | Command::JoinRoom { .. }
            | Command::ResumeSession { .. } => return Err(GameError::AlreadyInRoom.into()),
        }
        Ok(self.ack(request_id))
    }

    fn claim(
        &mut self,
        id: &str,
        request_id: &str,
        round_id: &str,
        draw_index: u8,
        tickets: &[String],
        now_ms: u64,
    ) -> Result<Value, Error> {
        match self.room.claim(id, round_id, draw_index, tickets, now_ms)? {
            ClaimOutcome::Accepted => Ok(self.ack(request_id)),
            ClaimOutcome::FalseClaim { challenge } => {
                self.broadcast(&json!({"type":"claim_challenge","participant_id":id,
                    "round_id":round_id,"draw_index":draw_index,"challenge":challenge}));
                Ok(
                    json!({"type":"error","request_id":request_id,"code":"FALSE_CLAIM",
                    "message":"Tờ chưa đủ kinh.","challenge":challenge}),
                )
            }
        }
    }

    fn ack(&self, request_id: &str) -> Value {
        json!({"type":"ack","request_id":request_id,"revision":self.room.get_revision()})
    }
}
