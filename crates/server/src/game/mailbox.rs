use std::sync::{Arc, Mutex};

use tokio::sync::mpsc;

use super::{actor::Event, protocol::Error, Clock};

pub(super) struct StampedEvent {
    pub at_ms: u64,
    pub event: Event,
}

#[derive(Clone)]
pub(super) struct Mailbox {
    sender: mpsc::Sender<StampedEvent>,
    order: Arc<Mutex<()>>,
}

pub(super) struct Inbox {
    receiver: mpsc::Receiver<StampedEvent>,
    order: Arc<Mutex<()>>,
}

impl Mailbox {
    pub fn channel() -> (Self, Inbox) {
        let (sender, receiver) = mpsc::channel(64);
        let order = Arc::new(Mutex::new(()));
        (
            Self {
                sender,
                order: order.clone(),
            },
            Inbox { receiver, order },
        )
    }

    pub fn same_channel(&self, other: &Self) -> bool {
        self.sender.same_channel(&other.sender)
    }

    pub async fn send(&self, event: Event, clock: &Clock) -> Result<(), Error> {
        let permit = self
            .sender
            .reserve()
            .await
            .map_err(|_| Error::ROOM_NOT_FOUND)?;
        self.enqueue(permit, event, clock)
    }

    pub fn try_send(&self, event: Event, clock: &Clock) -> Result<(), Error> {
        let permit = self.sender.try_reserve().map_err(|error| match error {
            mpsc::error::TrySendError::Full(_) => loto_core::GameError::RateLimited.into(),
            mpsc::error::TrySendError::Closed(_) => Error::ROOM_NOT_FOUND,
        })?;
        self.enqueue(permit, event, clock)
    }

    fn enqueue(
        &self,
        permit: mpsc::Permit<'_, StampedEvent>,
        event: Event,
        clock: &Clock,
    ) -> Result<(), Error> {
        let _order = self.order.lock().map_err(|_| Error::INTERNAL)?;
        permit.send(StampedEvent {
            at_ms: clock.now_ms(),
            event,
        });
        Ok(())
    }
}

impl Inbox {
    pub async fn recv(&mut self) -> Option<StampedEvent> {
        self.receiver.recv().await
    }

    // Timer và người gửi dùng cùng khóa khi chốt mốc. Lệnh đã vào hàng đợi
    // luôn được xét trước khi đồng hồ tiến tới hạn của ván.
    pub fn receive_or_tick(&mut self, clock: &Clock) -> Option<(u64, Option<Event>)> {
        let _order = self.order.lock().ok()?;
        Some(match self.receiver.try_recv() {
            Ok(stamped) => (stamped.at_ms, Some(stamped.event)),
            Err(_) => (clock.now_ms(), None),
        })
    }
}

#[cfg(test)]
mod tests {
    use std::sync::atomic::Ordering;

    use super::*;
    use crate::game::actor::Opening;

    #[tokio::test]
    async fn timer_preserves_when_queued_events_arrived() {
        let clock = Clock::new().unwrap();
        let (sender, mut inbox) = Mailbox::channel();
        clock.now_ms.store(5_000, Ordering::SeqCst);
        let (messages, _outbound) = mpsc::channel(1);
        let (cancel, _closed) = tokio::sync::watch::channel(false);
        let (reply, _result) = tokio::sync::oneshot::channel();
        assert!(sender
            .try_send(
                Event::Open {
                    opening: Opening::Resume {
                        session_token: String::new()
                    },
                    request_id: "1".into(),
                    peer: crate::game::Peer::new(messages, cancel),
                    reply,
                },
                &clock
            )
            .is_ok());
        clock.now_ms.store(5_001, Ordering::SeqCst);
        let (arrival, event) = inbox.receive_or_tick(&clock).unwrap();
        assert_eq!(arrival, 4_999);
        assert!(event.is_some());
        let (tick, event) = inbox.receive_or_tick(&clock).unwrap();
        assert_eq!(tick, 5_000);
        assert!(event.is_none());
    }
}
