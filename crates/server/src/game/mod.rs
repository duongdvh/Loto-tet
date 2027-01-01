mod actor;
mod connection;
mod mailbox;
mod protocol;
mod snapshot;

use std::{
    collections::BTreeMap,
    io::{self, Read},
    sync::{Arc, Mutex},
    time::{Duration, Instant, SystemTime, UNIX_EPOCH},
};

use loto_core::{GameError, Room};

use self::{actor::Actor, connection::Peer, mailbox::Mailbox, protocol::Error};
pub(crate) use connection::upgrade;

const SESSION_RETENTION_MS: u64 = 1_800_000;
const HEARTBEAT_INTERVAL: Duration = Duration::from_secs(15);

#[derive(Clone)]
pub(crate) struct Game {
    inner: Arc<Inner>,
}

struct Inner {
    rooms: Mutex<BTreeMap<String, Mailbox>>,
    random: Mutex<std::fs::File>,
    clock: Clock,
    heartbeat_interval: Duration,
    #[cfg(test)]
    seed: std::sync::atomic::AtomicU64,
}

pub(super) struct Clock {
    start: Instant,
    unix_ms: u64,
    #[cfg(test)]
    now_ms: std::sync::atomic::AtomicU64,
}

impl Clock {
    fn new() -> io::Result<Self> {
        let unix_ms = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map_err(io::Error::other)?
            .as_millis();
        Ok(Self {
            start: Instant::now(),
            unix_ms: unix_ms.try_into().map_err(io::Error::other)?,
            #[cfg(test)]
            now_ms: std::sync::atomic::AtomicU64::new(0),
        })
    }

    fn now_ms(&self) -> u64 {
        #[cfg(test)]
        if let Some(now_ms) = self
            .now_ms
            .load(std::sync::atomic::Ordering::SeqCst)
            .checked_sub(1)
        {
            return now_ms;
        }
        self.start
            .elapsed()
            .as_millis()
            .try_into()
            .unwrap_or(u64::MAX)
    }

    fn to_unix_ms(&self, time_ms: u64) -> u64 {
        self.unix_ms.saturating_add(time_ms)
    }

    fn delay(&self, deadline_ms: u64) -> Duration {
        let remaining_ms = deadline_ms.saturating_sub(self.now_ms());
        #[cfg(test)]
        if self.now_ms.load(std::sync::atomic::Ordering::SeqCst) != 0 {
            return Duration::from_millis(remaining_ms.min(2));
        }
        Duration::from_millis(remaining_ms)
    }
}

impl Game {
    pub(crate) fn new() -> io::Result<Self> {
        Ok(Self {
            inner: Arc::new(Inner {
                rooms: Mutex::default(),
                random: Mutex::new(std::fs::File::open("/dev/urandom")?),
                clock: Clock::new()?,
                heartbeat_interval: HEARTBEAT_INTERVAL,
                #[cfg(test)]
                seed: std::sync::atomic::AtomicU64::new(123),
            }),
        })
    }

    fn random_bytes<const SIZE: usize>(&self) -> Result<[u8; SIZE], Error> {
        let mut bytes = [0; SIZE];
        self.inner
            .random
            .lock()
            .map_err(|_| Error::INTERNAL)?
            .read_exact(&mut bytes)
            .map_err(|_| Error::INTERNAL)?;
        Ok(bytes)
    }

    fn get_seed(&self) -> Result<u64, Error> {
        #[cfg(test)]
        if self
            .inner
            .clock
            .now_ms
            .load(std::sync::atomic::Ordering::SeqCst)
            != 0
        {
            return Ok(self.inner.seed.load(std::sync::atomic::Ordering::SeqCst));
        }
        Ok(u64::from_le_bytes(self.random_bytes()?))
    }

    fn get_token(&self) -> Result<String, Error> {
        use std::fmt::Write;
        let mut token = String::with_capacity(32);
        for value in self.random_bytes::<16>()? {
            write!(token, "{value:02x}").map_err(|_| Error::INTERNAL)?;
        }
        Ok(token)
    }

    fn find_room(&self, room_code: &str) -> Result<Mailbox, Error> {
        let room_code = room_code.trim().to_ascii_uppercase();
        if room_code.len() != 6 || !room_code.bytes().all(|byte| byte.is_ascii_alphanumeric()) {
            return Err(GameError::InvalidInput.into());
        }
        self.inner
            .rooms
            .lock()
            .map_err(|_| Error::INTERNAL)?
            .get(&room_code)
            .cloned()
            .ok_or(Error::ROOM_NOT_FOUND)
    }

    fn create_room(&self, name: &str) -> Result<(Mailbox, String), Error> {
        const ALPHABET: &[u8] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZ0123456789";
        let mut rooms = self.inner.rooms.lock().map_err(|_| Error::INTERNAL)?;
        for _ in 0..32 {
            let bytes = self.random_bytes::<6>()?;
            if bytes.iter().any(|&value| value >= 252) {
                continue;
            }
            let code: String = bytes
                .into_iter()
                .map(|byte| ALPHABET[usize::from(byte) % ALPHABET.len()] as char)
                .collect();
            if rooms.contains_key(&code) {
                continue;
            }
            let host_id = self.get_token()?;
            let state = Room::new(&code, &host_id, name, self.get_seed()?)?;
            let (sender, receiver) = Mailbox::channel();
            rooms.insert(code, sender.clone());
            tokio::spawn(Actor::new(self.clone(), state, sender.clone()).run(receiver));
            return Ok((sender, host_id));
        }
        Err(Error::INTERNAL)
    }
}

#[cfg(test)]
mod tests;
