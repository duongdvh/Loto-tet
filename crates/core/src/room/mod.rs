mod members;

use std::collections::BTreeMap;

use crate::round::{Round, RoundPlayer, POT_CONTRIBUTION_POINTS};
use crate::{
    ClaimOutcome, ClaimWindow, Draw, GameError, GameRng, Phase, RoundConfig, RoundResult,
    TicketSelection, FALSE_CLAIM_CHALLENGE,
};

pub use members::{Award, AwardKind, Participant, Reaction, Role};

const HOST_TRANSFER_DELAY_MS: u64 = 60_000;
const SESSION_RETENTION_MS: u64 = 1_800_000;

struct Member {
    participant: Participant,
    tickets: Option<TicketSelection>,
    disconnected_at_ms: Option<u64>,
    last_reaction_at_ms: Option<u64>,
}

#[derive(Debug, PartialEq, Eq)]
pub struct NumberMarker<'a> {
    pub participant_id: &'a str,
    pub ticket_id: &'a str,
    pub number: u8,
}

pub struct PrivateState<'a> {
    pub ticket_selection: Option<&'a TicketSelection>,
    pub markers: Vec<NumberMarker<'a>>,
    pub claim_locked_until_draw_index: Option<u8>,
    pub challenge: Option<&'static str>,
}

pub struct Room {
    room_code: String,
    members: Vec<Member>,
    revision: u64,
    round_config: RoundConfig,
    pot_points: u64,
    round: Option<Round>,
    ticket_rng: GameRng,
    ticket_generation: u64,
    used_round_ids: std::collections::BTreeSet<String>,
    awards: Option<Vec<Award>>,
    host_transfer_at_ms: Option<u64>,
}

impl Room {
    pub fn new(
        room_code: &str,
        host_id: &str,
        name: &str,
        ticket_seed: u64,
    ) -> Result<Self, GameError> {
        let room_code = room_code.trim().to_ascii_uppercase();
        if room_code.len() != 6 || !room_code.bytes().all(|value| value.is_ascii_alphanumeric()) {
            return Err(GameError::InvalidInput);
        }
        let mut room = Self {
            room_code,
            members: Vec::new(),
            revision: 0,
            round_config: RoundConfig::default(),
            pot_points: 0,
            round: None,
            ticket_rng: GameRng(ticket_seed),
            ticket_generation: 0,
            used_round_ids: Default::default(),
            awards: None,
            host_transfer_at_ms: None,
        };
        room.add_member(host_id, name, Role::Host)?;
        Ok(room)
    }

    pub fn get_room_code(&self) -> &str {
        &self.room_code
    }

    pub fn get_revision(&self) -> u64 {
        self.revision
    }

    pub fn get_phase(&self) -> Phase {
        self.round.as_ref().map_or(Phase::Lobby, Round::get_phase)
    }

    pub fn get_round_config(&self) -> RoundConfig {
        self.round_config
    }

    pub fn get_round_id(&self) -> Option<&str> {
        self.round.as_ref().map(|round| round.id.as_str())
    }

    pub fn get_pot_points(&self) -> u64 {
        self.pot_points
    }

    pub fn get_awards(&self) -> Option<&[Award]> {
        self.awards.as_deref()
    }

    pub fn get_draws(&self) -> &[Draw] {
        self.round
            .as_ref()
            .map_or(&[], |round| round.draws.as_slice())
    }

    pub fn get_round_result(&self) -> Option<&RoundResult> {
        self.round.as_ref()?.result.as_ref()
    }

    pub fn get_claim_window(&self) -> Option<ClaimWindow> {
        self.round.as_ref()?.window
    }

    pub fn get_next_draw_at_ms(&self) -> Option<u64> {
        self.round.as_ref()?.next_draw_at_ms
    }

    pub fn get_host_transfer_at_ms(&self) -> Option<u64> {
        self.host_transfer_at_ms
    }

    pub fn is_paused_for_host(&self) -> bool {
        self.round
            .as_ref()
            .is_some_and(|round| round.remaining_draw_delay_ms.is_some())
    }

    pub fn get_revealed_golden_number(&self) -> Option<u8> {
        self.round.as_ref()?.get_revealed_golden_number()
    }

    pub fn get_active_player_ids(&self) -> impl Iterator<Item = &str> {
        self.round
            .iter()
            .flat_map(|round| round.players.keys().map(String::as_str))
    }

    pub fn get_private_state(&self, participant_id: &str) -> Option<PrivateState<'_>> {
        let member = self
            .members
            .iter()
            .find(|member| member.participant.participant_id == participant_id)?;
        if member.participant.role == Role::Viewer {
            return None;
        }
        let player = self
            .round
            .as_ref()
            .and_then(|round| round.players.get(participant_id));
        let lock = player.and_then(|player| player.claim_locked_until_draw_index);
        Some(PrivateState {
            ticket_selection: member.tickets.as_ref(),
            markers: player
                .into_iter()
                .flat_map(|player| {
                    player
                        .markers
                        .iter()
                        .map(|(ticket_id, number)| NumberMarker {
                            participant_id: &member.participant.participant_id,
                            ticket_id,
                            number: *number,
                        })
                })
                .collect(),
            claim_locked_until_draw_index: lock,
            challenge: lock.map(|_| FALSE_CLAIM_CHALLENGE),
        })
    }

    /// Xử lý tối đa một lượt quay đến hạn, rồi cập nhật quyền Host nếu cần.
    /// Các timestamp đầu vào phải dùng cùng đồng hồ đơn điệu và không đi lùi.
    pub fn advance(&mut self, now_ms: u64) {
        if self
            .round
            .as_mut()
            .is_some_and(|round| round.advance(now_ms, &mut self.pot_points))
        {
            if let Some(result) = self.round.as_ref().and_then(|round| round.result.as_ref()) {
                for winner in &result.winners {
                    if let Some(member) = self
                        .members
                        .iter_mut()
                        .find(|member| member.participant.participant_id == winner.participant_id)
                    {
                        let participant = &mut member.participant;
                        participant.score_points = participant
                            .score_points
                            .saturating_add(winner.awarded_points);
                        participant.wins = participant.wins.saturating_add(1);
                        participant.full_ticket_wins = participant
                            .full_ticket_wins
                            .saturating_add(u64::from(winner.has_full_ticket));
                    }
                }
            }
            self.bump_revision();
        }
        self.try_transfer_host(now_ms);
    }

    pub fn set_round_config(
        &mut self,
        host_id: &str,
        config: RoundConfig,
        now_ms: u64,
    ) -> Result<(), GameError> {
        self.advance(now_ms);
        self.require_host(host_id)?;
        self.require_phase(Phase::Lobby)?;
        if !config.is_valid() {
            return Err(GameError::InvalidInput);
        }
        if self.round_config != config {
            self.round_config = config;
            self.bump_revision();
        }
        Ok(())
    }

    pub fn set_waiting(
        &mut self,
        participant_id: &str,
        is_waiting: bool,
        now_ms: u64,
    ) -> Result<(), GameError> {
        self.advance(now_ms);
        self.require_phase(Phase::Lobby)?;
        let member = self.get_connected_member_mut(participant_id)?;
        if member.participant.role == Role::Viewer {
            return Err(GameError::Forbidden);
        }
        if member.participant.is_waiting != is_waiting {
            member.participant.is_waiting = is_waiting;
            self.bump_revision();
        }
        Ok(())
    }

    pub fn select_tickets(
        &mut self,
        participant_id: &str,
        ids: &[String],
        now_ms: u64,
    ) -> Result<(), GameError> {
        self.advance(now_ms);
        self.require_phase(Phase::Lobby)?;
        let member = self.get_connected_member_mut(participant_id)?;
        if member.participant.is_waiting {
            return Err(GameError::Forbidden);
        }
        let tickets = member.tickets.as_mut().ok_or(GameError::Forbidden)?;
        if tickets.select(ids)? {
            self.bump_revision();
        }
        Ok(())
    }

    pub fn start_round(
        &mut self,
        host_id: &str,
        round_id: &str,
        seed: u64,
        now_ms: u64,
    ) -> Result<(), GameError> {
        self.advance(now_ms);
        self.require_host(host_id)?;
        self.require_phase(Phase::Lobby)?;
        if round_id.is_empty() || self.used_round_ids.contains(round_id) {
            return Err(GameError::InvalidInput);
        }
        let mut players = BTreeMap::new();
        for member in self
            .members
            .iter()
            .filter(|member| member.participant.is_connected && !member.participant.is_waiting)
        {
            let Some(selection) = &member.tickets else {
                continue;
            };
            let tickets: Vec<_> = selection.selected_tickets().cloned().collect();
            if tickets.is_empty() {
                return Err(GameError::NotReady);
            }
            let mut round_player = RoundPlayer::default();
            round_player.tickets = tickets;
            players.insert(member.participant.participant_id.clone(), round_player);
        }
        if players.len() < 2 {
            return Err(GameError::NotReady);
        }
        self.used_round_ids.insert(round_id.to_owned());
        self.pot_points = self.pot_points.saturating_add(POT_CONTRIBUTION_POINTS);
        self.round = Some(Round::new(
            round_id.to_owned(),
            self.round_config,
            players,
            seed,
            now_ms,
        ));
        self.bump_revision();
        Ok(())
    }

    pub fn claim(
        &mut self,
        participant_id: &str,
        round_id: &str,
        draw_index: u8,
        ids: &[String],
        now_ms: u64,
    ) -> Result<ClaimOutcome, GameError> {
        self.advance(now_ms);
        if self.awards.is_some() {
            return Err(GameError::SessionEnded);
        }
        self.require_game_player(participant_id)?;
        let round = self.round.as_mut().ok_or(GameError::StaleDraw)?;
        let (outcome, changed) = round.claim(participant_id, round_id, draw_index, ids, now_ms)?;
        if changed {
            self.bump_revision();
        }
        Ok(outcome)
    }

    pub fn set_number_marker(
        &mut self,
        participant_id: &str,
        round_id: &str,
        marker: (&str, u8),
        is_marked: bool,
        now_ms: u64,
    ) -> Result<(), GameError> {
        self.advance(now_ms);
        if self.awards.is_some() {
            return Err(GameError::SessionEnded);
        }
        self.require_game_player(participant_id)?;
        if !matches!(self.get_phase(), Phase::Playing | Phase::Claiming) {
            return Err(GameError::InvalidPhase);
        }
        let round = self.round.as_mut().ok_or(GameError::InvalidPhase)?;
        if round.set_marker(participant_id, round_id, marker.0, marker.1, is_marked)? {
            self.bump_revision();
        }
        Ok(())
    }

    pub fn return_to_lobby(&mut self, host_id: &str, now_ms: u64) -> Result<(), GameError> {
        self.advance(now_ms);
        self.require_host(host_id)?;
        self.require_phase(Phase::Finished)?;
        self.round = None;
        for member in &mut self.members {
            if member.participant.role != Role::Viewer && member.has_reserved_slot(now_ms) {
                self.ticket_generation = self.ticket_generation.saturating_add(1);
                member.tickets = Some(TicketSelection::generate(
                    &self.ticket_generation.to_string(),
                    self.ticket_rng.next(),
                ));
            }
        }
        self.bump_revision();
        Ok(())
    }

    fn require_phase(&self, phase: Phase) -> Result<(), GameError> {
        if self.awards.is_some() {
            Err(GameError::SessionEnded)
        } else if self.get_phase() != phase {
            Err(GameError::InvalidPhase)
        } else {
            Ok(())
        }
    }

    fn require_game_player(&self, participant_id: &str) -> Result<(), GameError> {
        let index = self.get_member_index(participant_id)?;
        let participant = &self.members[index].participant;
        if !participant.is_connected || participant.role == Role::Viewer || participant.is_waiting {
            return Err(GameError::NotActivePlayer);
        }
        Ok(())
    }

    fn bump_revision(&mut self) {
        self.revision = self.revision.saturating_add(1);
    }
}
