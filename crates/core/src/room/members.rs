use super::{
    GameError, Member, Room, TicketSelection, HOST_TRANSFER_DELAY_MS, SESSION_RETENTION_MS,
};
use crate::Phase;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Role {
    Host,
    Player,
    Viewer,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Reaction {
    Clap,
    Laugh,
    Wow,
    Heart,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Participant {
    pub participant_id: String,
    pub name: String,
    pub role: Role,
    pub is_connected: bool,
    pub is_waiting: bool,
    pub score_points: u64,
    pub wins: u64,
    pub full_ticket_wins: u64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AwardKind {
    TopScore,
    MostWins,
    MostFullTickets,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Award {
    pub kind: AwardKind,
    pub label: &'static str,
    pub participant_ids: Vec<String>,
    pub value: u64,
}

impl Room {
    pub fn get_participants(&self) -> impl Iterator<Item = &Participant> {
        self.members.iter().map(|member| &member.participant)
    }

    pub fn join(
        &mut self,
        participant_id: &str,
        name: &str,
        role: Role,
        now_ms: u64,
    ) -> Result<(), GameError> {
        self.advance(now_ms);
        if role == Role::Host {
            return Err(GameError::Forbidden);
        }
        if role == Role::Player && self.awards.is_some() {
            return Err(GameError::SessionEnded);
        }
        let is_viewer = role == Role::Viewer;
        let slots = self
            .members
            .iter()
            .filter(|member| {
                (member.participant.role == Role::Viewer) == is_viewer
                    && member.has_reserved_slot(now_ms)
            })
            .count();
        if slots >= if is_viewer { 3 } else { 50 } {
            return Err(GameError::RoomFull);
        }
        self.add_member(participant_id, name, role)?;
        self.try_transfer_host(now_ms);
        Ok(())
    }

    pub(super) fn add_member(
        &mut self,
        participant_id: &str,
        name: &str,
        role: Role,
    ) -> Result<(), GameError> {
        let name = name.trim();
        if participant_id.is_empty()
            || !(1..=24).contains(&name.chars().count())
            || name.chars().any(char::is_control)
        {
            return Err(GameError::InvalidInput);
        }
        if self.get_member_index(participant_id).is_ok() {
            return Err(GameError::AlreadyInRoom);
        }
        let phase = self.get_phase();
        let tickets = (role != Role::Viewer && phase == Phase::Lobby).then(|| {
            self.ticket_generation = self.ticket_generation.saturating_add(1);
            TicketSelection::generate(&self.ticket_generation.to_string(), self.ticket_rng.next())
        });
        self.members.push(Member {
            participant: Participant {
                participant_id: participant_id.to_owned(),
                name: name.to_owned(),
                role,
                is_connected: true,
                is_waiting: role == Role::Player && phase != Phase::Lobby,
                score_points: 0,
                wins: 0,
                full_ticket_wins: 0,
            },
            tickets,
            disconnected_at_ms: None,
            last_reaction_at_ms: None,
        });
        self.bump_revision();
        Ok(())
    }

    /// Gọi sau khi máy chủ xác thực token và xác định socket có quyền.
    pub fn reconnect(&mut self, participant_id: &str, now_ms: u64) -> Result<(), GameError> {
        self.advance(now_ms);
        let index = self.get_member_index(participant_id)?;
        let member = &mut self.members[index];
        if !member.has_reserved_slot(now_ms) {
            return Err(GameError::InvalidSessionToken);
        }
        if member.participant.is_connected {
            return Ok(());
        }
        member.participant.is_connected = true;
        member.disconnected_at_ms = None;
        if member.participant.role == Role::Host {
            self.host_transfer_at_ms = None;
            if let Some(round) = &mut self.round {
                round.resume_draws(now_ms);
            }
        }
        self.bump_revision();
        self.try_transfer_host(now_ms);
        Ok(())
    }

    pub fn disconnect(&mut self, participant_id: &str, now_ms: u64) -> Result<(), GameError> {
        self.advance(now_ms);
        let index = self.get_member_index(participant_id)?;
        let member = &mut self.members[index];
        if !member.participant.is_connected {
            return Ok(());
        }
        member.participant.is_connected = false;
        member.disconnected_at_ms = Some(now_ms);
        if member.participant.role == Role::Host && self.awards.is_none() {
            self.host_transfer_at_ms = Some(now_ms.saturating_add(HOST_TRANSFER_DELAY_MS));
            if let Some(round) = &mut self.round {
                round.pause_draws(now_ms);
            }
        }
        self.bump_revision();
        Ok(())
    }

    pub fn can_drop(&self, now_ms: u64) -> bool {
        self.members
            .iter()
            .all(|member| !member.has_reserved_slot(now_ms))
    }

    pub fn transfer_host(
        &mut self,
        host_id: &str,
        participant_id: &str,
        now_ms: u64,
    ) -> Result<(), GameError> {
        self.advance(now_ms);
        self.require_host(host_id)?;
        let target = self
            .get_member_index(participant_id)
            .map_err(|_| GameError::InvalidHostTarget)?;
        let participant = &self.members[target].participant;
        if participant.role != Role::Player || !participant.is_connected {
            return Err(GameError::InvalidHostTarget);
        }
        self.assign_host(target, now_ms);
        Ok(())
    }

    pub fn send_reaction(
        &mut self,
        participant_id: &str,
        reaction: Reaction,
        now_ms: u64,
    ) -> Result<Reaction, GameError> {
        self.advance(now_ms);
        if self.awards.is_some() {
            return Err(GameError::SessionEnded);
        }
        let member = self.get_connected_member_mut(participant_id)?;
        if member.participant.role == Role::Viewer {
            return Err(GameError::Forbidden);
        }
        if member
            .last_reaction_at_ms
            .is_some_and(|last_ms| now_ms.saturating_sub(last_ms) < 2_000)
        {
            return Err(GameError::RateLimited);
        }
        member.last_reaction_at_ms = Some(now_ms);
        Ok(reaction)
    }

    pub fn end_session(&mut self, host_id: &str, now_ms: u64) -> Result<(), GameError> {
        self.advance(now_ms);
        self.require_host(host_id)?;
        self.require_phase(Phase::Finished)?;
        let awards = [
            (
                AwardKind::TopScore,
                "Vua điểm",
                Participant::get_score_points as fn(&Participant) -> u64,
            ),
            (AwardKind::MostWins, "Vua kinh", Participant::get_wins),
            (
                AwardKind::MostFullTickets,
                "Vua Full tờ",
                Participant::get_full_ticket_wins,
            ),
        ]
        .into_iter()
        .filter_map(|(kind, label, value_of)| {
            let value = self
                .get_participants()
                .map(value_of)
                .max()
                .filter(|&value| value > 0)?;
            let participant_ids = self
                .get_participants()
                .filter(|participant| value_of(participant) == value)
                .map(|participant| participant.participant_id.clone())
                .collect();
            Some(Award {
                kind,
                label,
                participant_ids,
                value,
            })
        })
        .collect();
        self.awards = Some(awards);
        self.host_transfer_at_ms = None;
        self.bump_revision();
        Ok(())
    }

    pub(super) fn try_transfer_host(&mut self, now_ms: u64) {
        if self
            .host_transfer_at_ms
            .is_some_and(|deadline_ms| now_ms >= deadline_ms)
        {
            if let Some(index) = self.members.iter().position(|member| {
                member.participant.role == Role::Player && member.participant.is_connected
            }) {
                self.assign_host(index, now_ms);
            }
        }
    }

    fn assign_host(&mut self, target: usize, now_ms: u64) {
        if let Some(old) = self
            .members
            .iter_mut()
            .find(|member| member.participant.role == Role::Host)
        {
            old.participant.role = Role::Player;
        }
        self.members[target].participant.role = Role::Host;
        self.host_transfer_at_ms = None;
        if let Some(round) = &mut self.round {
            round.resume_draws(now_ms);
        }
        self.bump_revision();
    }

    pub(super) fn get_member_index(&self, participant_id: &str) -> Result<usize, GameError> {
        self.members
            .iter()
            .position(|member| member.participant.participant_id == participant_id)
            .ok_or(GameError::NotInRoom)
    }

    pub(super) fn get_connected_member_mut(
        &mut self,
        participant_id: &str,
    ) -> Result<&mut Member, GameError> {
        let index = self.get_member_index(participant_id)?;
        let member = &mut self.members[index];
        if !member.participant.is_connected {
            return Err(GameError::NotInRoom);
        }
        Ok(member)
    }

    pub(super) fn require_host(&self, participant_id: &str) -> Result<(), GameError> {
        if self.awards.is_some() {
            return Err(GameError::SessionEnded);
        }
        let index = self.get_member_index(participant_id)?;
        let participant = &self.members[index].participant;
        if participant.role != Role::Host || !participant.is_connected {
            return Err(GameError::Forbidden);
        }
        Ok(())
    }
}

impl Member {
    pub(super) fn has_reserved_slot(&self, now_ms: u64) -> bool {
        self.disconnected_at_ms.is_none_or(|disconnected_at_ms| {
            now_ms.saturating_sub(disconnected_at_ms) < SESSION_RETENTION_MS
        })
    }
}

impl Participant {
    fn get_score_points(&self) -> u64 {
        self.score_points
    }
    fn get_wins(&self) -> u64 {
        self.wins
    }
    fn get_full_ticket_wins(&self) -> u64 {
        self.full_ticket_wins
    }
}
