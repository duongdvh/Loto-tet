use std::collections::{BTreeMap, BTreeSet};

use crate::{ticket::number_bit, GameError, GameRng, Ticket};

const CLAIM_WINDOW_MS: u64 = 5_000;
const BASE_POINTS: u64 = 100;
pub(crate) const POT_CONTRIBUTION_POINTS: u64 = 20;
pub const FALSE_CLAIM_CHALLENGE: &str = "Hãy chúc mọi người một câu Tết vui vẻ!";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Mode {
    Traditional,
    DoubleKinh,
    FullTicket,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Phase {
    Lobby,
    Playing,
    Claiming,
    Finished,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RoundConfig {
    pub mode: Mode,
    pub normal_draw_interval_ms: u64,
    pub is_speed_enabled: bool,
    pub is_golden_goat_enabled: bool,
}

impl Default for RoundConfig {
    fn default() -> Self {
        Self {
            mode: Mode::Traditional,
            normal_draw_interval_ms: 7_000,
            is_speed_enabled: false,
            is_golden_goat_enabled: false,
        }
    }
}

impl RoundConfig {
    pub(crate) fn is_valid(self) -> bool {
        (5_000..=10_000).contains(&self.normal_draw_interval_ms)
    }

    pub fn get_draw_interval_ms(self) -> u64 {
        if self.is_speed_enabled {
            3_000
        } else {
            self.normal_draw_interval_ms
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Draw {
    pub draw_index: u8,
    pub number: u8,
    pub drawn_at_ms: u64,
    pub is_golden: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ClaimWindow {
    pub draw_index: u8,
    pub closes_at_ms: u64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ClaimOutcome {
    Accepted,
    FalseClaim { challenge: &'static str },
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Winner {
    pub participant_id: String,
    pub ticket_ids: BTreeSet<String>,
    pub has_full_ticket: bool,
    pub base_points: u64,
    pub golden_bonus_points: u64,
    pub pot_points: u64,
    pub awarded_points: u64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FinishReason {
    Claimed,
    NumbersExhausted,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RoundResult {
    pub round_id: String,
    pub reason: FinishReason,
    pub draw_index: u8,
    pub winners: Vec<Winner>,
}

#[derive(Default)]
struct AcceptedClaim {
    ticket_ids: BTreeSet<String>,
    has_full_ticket: bool,
}

#[derive(Default)]
pub(crate) struct RoundPlayer {
    pub tickets: Vec<Ticket>,
    pub markers: BTreeSet<(String, u8)>,
    pub claim_locked_until_draw_index: Option<u8>,
    accepted: AcceptedClaim,
}

pub(crate) struct Round {
    pub id: String,
    pub draws: Vec<Draw>,
    pub players: BTreeMap<String, RoundPlayer>,
    pub window: Option<ClaimWindow>,
    pub next_draw_at_ms: Option<u64>,
    pub remaining_draw_delay_ms: Option<u64>,
    pub result: Option<RoundResult>,
    config: RoundConfig,
    draw_order: [u8; 90],
    drawn: u128,
    golden_number: Option<u8>,
}

impl Round {
    pub fn new(
        id: String,
        config: RoundConfig,
        players: BTreeMap<String, RoundPlayer>,
        seed: u64,
        now_ms: u64,
    ) -> Self {
        let mut rng = GameRng(seed);
        let mut draw_order = std::array::from_fn(|index| index as u8 + 1);
        rng.shuffle(&mut draw_order);
        let golden_number = config
            .is_golden_goat_enabled
            .then(|| 1 + rng.choose(90) as u8);
        Self {
            id,
            players,
            config,
            draw_order,
            golden_number,
            draws: Vec::new(),
            drawn: 0,
            window: None,
            result: None,
            remaining_draw_delay_ms: None,
            next_draw_at_ms: Some(now_ms.saturating_add(config.get_draw_interval_ms())),
        }
    }

    pub fn get_phase(&self) -> Phase {
        if self.result.is_some() {
            Phase::Finished
        } else if self.window.is_some() {
            Phase::Claiming
        } else {
            Phase::Playing
        }
    }

    pub fn get_revealed_golden_number(&self) -> Option<u8> {
        self.golden_number
            .filter(|&number| self.drawn & number_bit(number) != 0)
    }

    pub fn pause_draws(&mut self, now_ms: u64) {
        if let Some(deadline_ms) = self.next_draw_at_ms.take() {
            self.remaining_draw_delay_ms = Some(deadline_ms.saturating_sub(now_ms));
        }
    }

    pub fn resume_draws(&mut self, now_ms: u64) {
        if let Some(delay_ms) = self.remaining_draw_delay_ms.take() {
            self.next_draw_at_ms = Some(now_ms.saturating_add(delay_ms));
        }
    }

    pub fn advance(&mut self, now_ms: u64, pot_points: &mut u64) -> bool {
        if self
            .window
            .is_some_and(|window| now_ms >= window.closes_at_ms)
        {
            self.finish(FinishReason::Claimed, pot_points);
            return true;
        }
        if self
            .next_draw_at_ms
            .is_none_or(|deadline_ms| now_ms < deadline_ms)
        {
            return false;
        }
        let Some(&number) = self.draw_order.get(self.draws.len()) else {
            self.finish(FinishReason::NumbersExhausted, pot_points);
            return true;
        };

        let draw_index = self.draws.len() as u8 + 1;
        self.drawn |= number_bit(number);
        self.draws.push(Draw {
            draw_index,
            number,
            drawn_at_ms: now_ms,
            is_golden: Some(number) == self.golden_number,
        });
        for player in self.players.values_mut() {
            player.claim_locked_until_draw_index = None;
        }
        self.next_draw_at_ms = Some(now_ms.saturating_add(self.config.get_draw_interval_ms()));
        true
    }

    pub fn claim(
        &mut self,
        participant_id: &str,
        round_id: &str,
        draw_index: u8,
        ids: &[String],
        now_ms: u64,
    ) -> Result<(ClaimOutcome, bool), GameError> {
        let Some(draw) = self.draws.last().filter(|draw| {
            self.result.is_none() && self.id == round_id && draw.draw_index == draw_index
        }) else {
            return Err(GameError::StaleDraw);
        };
        let player = self
            .players
            .get_mut(participant_id)
            .ok_or(GameError::NotActivePlayer)?;
        if player.claim_locked_until_draw_index.is_some() {
            return Err(GameError::ClaimLocked);
        }
        let tickets = get_claim_tickets(&player.tickets, ids)?;
        let previous = self.drawn & !number_bit(draw.number);
        let eligible: Vec<_> = tickets
            .into_iter()
            .filter(|ticket| {
                ticket.qualifies(self.config.mode, self.drawn)
                    && !ticket.qualifies(self.config.mode, previous)
            })
            .collect();
        if eligible.is_empty() {
            player.claim_locked_until_draw_index = Some(draw_index + 1);
            return Ok((
                ClaimOutcome::FalseClaim {
                    challenge: FALSE_CLAIM_CHALLENGE,
                },
                true,
            ));
        }
        let previous_count = player.accepted.ticket_ids.len();
        for ticket in eligible {
            player.accepted.has_full_ticket |= ticket.qualifies(Mode::FullTicket, self.drawn);
            player.accepted.ticket_ids.insert(ticket.ticket_id.clone());
        }
        if self.window.is_none() {
            self.window = Some(ClaimWindow {
                draw_index,
                closes_at_ms: now_ms.saturating_add(CLAIM_WINDOW_MS),
            });
            self.next_draw_at_ms = None;
            self.remaining_draw_delay_ms = None;
        }
        Ok((
            ClaimOutcome::Accepted,
            previous_count != player.accepted.ticket_ids.len(),
        ))
    }

    pub fn set_marker(
        &mut self,
        participant_id: &str,
        round_id: &str,
        ticket_id: &str,
        number: u8,
        is_marked: bool,
    ) -> Result<bool, GameError> {
        if self.id != round_id || self.result.is_some() {
            return Err(GameError::StaleDraw);
        }
        let player = self
            .players
            .get_mut(participant_id)
            .ok_or(GameError::NotActivePlayer)?;
        if self.drawn & number_bit(number) == 0
            || !player
                .tickets
                .iter()
                .any(|ticket| ticket.ticket_id == ticket_id && ticket.has_number(number))
        {
            return Err(GameError::InvalidMarker);
        }
        let marker = (ticket_id.to_owned(), number);
        Ok(if is_marked {
            player.markers.insert(marker)
        } else {
            player.markers.remove(&marker)
        })
    }

    fn finish(&mut self, reason: FinishReason, pot_points: &mut u64) {
        let draw_index = self.draws.last().map_or(0, |draw| draw.draw_index);
        let is_golden = self.draws.last().is_some_and(|draw| draw.is_golden);
        let winners = score_winners(&self.players, self.config.mode, is_golden, pot_points);
        self.window = None;
        self.next_draw_at_ms = None;
        self.remaining_draw_delay_ms = None;
        self.result = Some(RoundResult {
            round_id: self.id.clone(),
            reason,
            draw_index,
            winners,
        });
    }
}

fn get_claim_tickets<'a>(
    tickets: &'a [Ticket],
    ids: &[String],
) -> Result<Vec<&'a Ticket>, GameError> {
    let unique: BTreeSet<_> = ids.iter().collect();
    if ids.is_empty() || unique.len() != ids.len() {
        return Err(GameError::InvalidTicketSelection);
    }
    ids.iter()
        .map(|id| {
            tickets
                .iter()
                .find(|ticket| &ticket.ticket_id == id)
                .ok_or(GameError::InvalidTicketSelection)
        })
        .collect()
}

fn score_winners(
    players: &BTreeMap<String, RoundPlayer>,
    mode: Mode,
    is_golden: bool,
    pot_points: &mut u64,
) -> Vec<Winner> {
    let claims: Vec<_> = players
        .iter()
        .filter(|(_, player)| !player.accepted.ticket_ids.is_empty())
        .collect();
    let count = claims.len() as u64;
    if count == 0 {
        return Vec::new();
    }
    let base_points = BASE_POINTS / count;
    *pot_points = pot_points.saturating_add(BASE_POINTS % count);
    let shared_pot_points = if mode == Mode::FullTicket {
        let share = *pot_points / count;
        *pot_points %= count;
        share
    } else {
        0
    };
    let golden_bonus_points = if is_golden { base_points } else { 0 };
    claims
        .into_iter()
        .map(|(participant_id, player)| Winner {
            participant_id: participant_id.clone(),
            ticket_ids: player.accepted.ticket_ids.clone(),
            has_full_ticket: player.accepted.has_full_ticket,
            base_points,
            golden_bonus_points,
            pot_points: shared_pot_points,
            awarded_points: base_points
                .saturating_add(golden_bonus_points)
                .saturating_add(shared_pot_points),
        })
        .collect()
}

#[cfg(test)]
mod tests;
