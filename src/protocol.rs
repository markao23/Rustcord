use serde::{Deserialize, Serialize};
use uuid::Uuid;

/// Eventos enviados do cliente para o servidor
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum ClientEvent {
    SendMessage { content: String },
    Typing,
}

/// Eventos enviados do servidor para todos os conectados no canal
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum ServerEvent {
    UserJoined {
        username: String,
        channel_id: String,
    },
    UserLeft {
        username: String,
        channel_id: String,
    },
    Message {
        id: Uuid,
        channel_id: String,
        author: String,
        content: String,
    },
    UserTyping {
        username: String,
        channel_id: String,
    },
}