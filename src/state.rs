use crate::protocol::ServerEvent;
use dashmap::DashMap;
use std::sync::Arc;
use tokio::sync::broadcast;

const CHANNEL_BUFFER_SIZE: usize = 128;

#[derive(Clone, Default)]
pub struct AppState {
    channels: Arc<DashMap<String, broadcast::Sender<ServerEvent>>>,
}

impl AppState {
    pub fn new() -> Self {
        Self::default()
    }
    pub fn get_or_create_channel(&self, channel_id: &str) -> broadcast::Sender<ServerEvent> {
        self.channels
            .entry(channel_id.to_string())
            .or_insert_with(|| {
                let (tx, _rx) = broadcast::channel(CHANNEL_BUFFER_SIZE);
                tx
            })
            .clone()
    }
    pub fn list_channels(&self) -> Vec<String> {
        self.channels.iter().map(|entry| entry.key().clone()).collect()
    }
}