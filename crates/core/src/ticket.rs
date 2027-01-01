use std::collections::BTreeSet;

use crate::{GameError, GameRng, Mode};

const COLUMN_RANGES: [(u8, u8); 9] = [
    (1, 9),
    (10, 19),
    (20, 29),
    (30, 39),
    (40, 49),
    (50, 59),
    (60, 69),
    (70, 79),
    (80, 90),
];

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Ticket {
    pub ticket_id: String,
    pub cells: [[Option<u8>; 9]; 9],
}

impl Ticket {
    pub fn generate(ticket_id: String, seed: u64) -> Self {
        let mut rng = GameRng(seed);
        let mut cells = [[None; 9]; 9];
        let mut available: [_; 9] = COLUMN_RANGES.map(|(min, max)| {
            let mut numbers: Vec<_> = (min..=max).collect();
            rng.shuffle(&mut numbers);
            numbers
        });

        let mut columns = [0, 1, 2, 3, 4, 5, 6, 7, 8];
        for row in &mut cells {
            rng.shuffle(&mut columns);
            for &column in &columns[..5] {
                row[column] = available[column].pop();
            }
        }
        Self { ticket_id, cells }
    }

    pub(crate) fn has_number(&self, number: u8) -> bool {
        self.cells
            .iter()
            .flatten()
            .any(|cell| *cell == Some(number))
    }

    pub(crate) fn qualifies(&self, mode: Mode, drawn: u128) -> bool {
        let complete_rows = self
            .cells
            .iter()
            .filter(|row| {
                row.iter()
                    .flatten()
                    .all(|number| drawn & number_bit(*number) != 0)
            })
            .count();
        complete_rows
            >= match mode {
                Mode::Traditional => 1,
                Mode::DoubleKinh => 2,
                Mode::FullTicket => 9,
            }
    }
}

pub(crate) fn number_bit(number: u8) -> u128 {
    1_u128.checked_shl(u32::from(number)).unwrap_or(0)
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TicketSelection {
    offers: [Ticket; 6],
    selected_ticket_ids: BTreeSet<String>,
}

impl TicketSelection {
    pub(crate) fn generate(prefix: &str, seed: u64) -> Self {
        let mut rng = GameRng(seed);
        Self {
            offers: std::array::from_fn(|index| {
                Ticket::generate(format!("{prefix}-{index}"), rng.next())
            }),
            selected_ticket_ids: BTreeSet::new(),
        }
    }

    pub fn offers(&self) -> &[Ticket; 6] {
        &self.offers
    }

    pub fn selected_ticket_ids(&self) -> &BTreeSet<String> {
        &self.selected_ticket_ids
    }

    pub(crate) fn select(&mut self, ids: &[String]) -> Result<bool, GameError> {
        let selected: BTreeSet<_> = ids.iter().cloned().collect();
        if !(1..=3).contains(&ids.len())
            || selected.len() != ids.len()
            || !selected
                .iter()
                .all(|id| self.offers.iter().any(|ticket| &ticket.ticket_id == id))
        {
            return Err(GameError::InvalidTicketSelection);
        }
        let changed = self.selected_ticket_ids != selected;
        self.selected_ticket_ids = selected;
        Ok(changed)
    }

    pub(crate) fn selected_tickets(&self) -> impl Iterator<Item = &Ticket> {
        self.offers
            .iter()
            .filter(|ticket| self.selected_ticket_ids.contains(&ticket.ticket_id))
    }
}
