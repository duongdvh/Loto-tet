#![forbid(unsafe_code)]

//! Luật lô tô thuần. Máy chủ cung cấp seed, ID và thời gian đơn điệu.

mod room;
mod round;
mod ticket;

pub use room::*;
pub use round::*;
pub use ticket::{Ticket, TicketSelection};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GameError {
    InvalidInput,
    InvalidPhase,
    SessionEnded,
    Forbidden,
    NotReady,
    RoomFull,
    NotInRoom,
    AlreadyInRoom,
    InvalidSessionToken,
    InvalidTicketSelection,
    InvalidMarker,
    NotActivePlayer,
    StaleDraw,
    ClaimLocked,
    InvalidHostTarget,
    RateLimited,
}

// SplitMix64 cho mô phỏng tái lập. Máy chủ cấp seed riêng và không gửi seed cho client.
struct GameRng(u64);

impl GameRng {
    fn next(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9e3779b97f4a7c15);
        let mut value = self.0;
        value = (value ^ (value >> 30)).wrapping_mul(0xbf58476d1ce4e5b9);
        value = (value ^ (value >> 27)).wrapping_mul(0x94d049bb133111eb);
        value ^ (value >> 31)
    }

    fn choose(&mut self, limit: usize) -> usize {
        let limit = limit as u64;
        let threshold = limit.wrapping_neg() % limit;
        loop {
            let value = self.next();
            if value >= threshold {
                return (value % limit) as usize;
            }
        }
    }

    fn shuffle<T>(&mut self, values: &mut [T]) {
        for index in (1..values.len()).rev() {
            values.swap(index, self.choose(index + 1));
        }
    }
}

#[cfg(test)]
mod tests;
