use dashmap::DashMap;
use tokio::sync::broadcast;

use crate::{
    error::AppError,
    model::{event::RoomEvent, room::RoomCode},
};

pub struct BroadcastService {
    channels: DashMap<String, broadcast::Sender<RoomEvent>>,
}

impl BroadcastService {
    pub fn new() -> Self {
        Self {
            channels: DashMap::default(),
        }
    }

    pub fn create_channel(
        &self,
        room_code: RoomCode,
        max_room_capacity: usize,
    ) -> Result<(), AppError> {
        let (tx, _) = broadcast::channel(max_room_capacity);
        self.channels.insert(room_code.to_string(), tx);
        Ok(())
    }

    pub fn subscribe_channel(
        &self,
        room_code: RoomCode,
    ) -> Result<(EventPublisher, EventListener), AppError> {
        let tx = self
            .channels
            .get(&room_code.to_string())
            .ok_or(AppError::RoomNotFound)?;
        Ok((
            EventPublisher { tx: tx.clone() },
            EventListener { rx: tx.subscribe() },
        ))
    }

    pub fn is_channel_exist(&self, room_code: RoomCode) -> bool {
        self.channels.contains_key(&room_code.to_string())
    }

    pub fn remove_channel(&self, room_code: &RoomCode) {
        self.channels.remove(&room_code.to_string());
    }
}

pub struct EventPublisher {
    tx: broadcast::Sender<RoomEvent>,
}

impl EventPublisher {
    pub fn publish(&self, event: RoomEvent) -> Result<(), AppError> {
        // send() fails only if there are no active receivers — safe to ignore
        let _ = self.tx.send(event);
        Ok(())
    }
}

pub struct EventListener {
    rx: broadcast::Receiver<RoomEvent>,
}

impl EventListener {
    pub async fn recv(&mut self) -> Result<RoomEvent, AppError> {
        loop {
            match self.rx.recv().await {
                Ok(event) => return Ok(event),
                Err(broadcast::error::RecvError::Lagged(n)) => {
                    eprintln!("Broadcast listener lagged, skipped {n} messages");
                    // continue to get the next message
                }
                Err(broadcast::error::RecvError::Closed) => {
                    return Err(AppError::Internal("Broadcast channel closed".into()));
                }
            }
        }
    }
}
