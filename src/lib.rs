pub mod protocol;
pub mod state;
pub mod ui;

use axum::{
    extract::{
        ws::{Message, WebSocket, WebSocketUpgrade},
        Path, Query, State,
    },
    response::IntoResponse,
    routing::get,
    Json, Router,
};
use futures_util::{SinkExt, StreamExt};
use protocol::{ClientEvent, ServerEvent};
use serde::Deserialize;
use state::AppState;
use tokio::sync::broadcast::error::RecvError;
use tracing::{info, warn};
use uuid::Uuid;

#[derive(Deserialize)]
pub struct ConnectParams {
    username: String,
}

pub fn build_router(state: AppState) -> Router {
    Router::new()
        .route("/health", get(|| async { "ok" }))
        .route("/api/channels", get(list_channels))
        .route("/ws/{channel_id}", get(ws_handler))
        .with_state(state)
}

async fn list_channels(State(state): State<AppState>) -> Json<Vec<String>> {
    Json(state.list_channels())
}

async fn ws_handler(
    ws: WebSocketUpgrade,
    Path(channel_id): Path<String>,
    Query(params): Query<ConnectParams>,
    State(state): State<AppState>,
) -> impl IntoResponse {
    ws.on_upgrade(move |socket| handle_socket(socket, channel_id, params.username, state))
}

async fn handle_socket(
    socket: WebSocket,
    channel_id: String,
    username: String,
    state: AppState,
) {
    let tx = state.get_or_create_channel(&channel_id);
    let mut rx = tx.subscribe();

    let (mut ws_sender, mut ws_receiver) = socket.split();

    info!(%username, %channel_id, "usuário conectado");
    let _ = tx.send(ServerEvent::UserJoined {
        username: username.clone(),
        channel_id: channel_id.clone(),
    });

    // Task 1: escuta o broadcast da sala e envia para o cliente
    let mut send_task = tokio::spawn(async move {
        loop {
            match rx.recv().await {
                Ok(event) => {
                    if let Ok(json) = serde_json::to_string(&event) {
                        if ws_sender.send(Message::Text(json.into())).await.is_err() {
                            break;
                        }
                    }
                }
                Err(RecvError::Lagged(skipped)) => {
                    warn!(skipped, "cliente lento perdeu mensagens do buffer");
                    continue;
                }
                Err(RecvError::Closed) => break,
            }
        }
    });

    // Task 2: recebe eventos do cliente e publica na sala
    let tx_clone = tx.clone();
    let user_clone = username.clone();
    let chan_clone = channel_id.clone();

    let mut recv_task = tokio::spawn(async move {
        while let Some(Ok(msg)) = ws_receiver.next().await {
            match msg {
                Message::Text(text) => match serde_json::from_str::<ClientEvent>(&text) {
                    Ok(ClientEvent::SendMessage { content }) => {
                        let content = content.trim().to_string();
                        if content.is_empty() {
                            continue;
                        }
                        let _ = tx_clone.send(ServerEvent::Message {
                            id: Uuid::new_v4(),
                            channel_id: chan_clone.clone(),
                            author: user_clone.clone(),
                            content,
                        });
                    }
                    Ok(ClientEvent::Typing) => {
                        let _ = tx_clone.send(ServerEvent::UserTyping {
                            username: user_clone.clone(),
                            channel_id: chan_clone.clone(),
                        });
                    }
                    Err(err) => {
                        warn!(user = %user_clone, %err, "evento JSON inválido ignorado");
                    }
                },
                Message::Close(_) => break,
                _ => {}
            }
        }
    });

    // Encerra a task irmã assim que o cliente desconectar
    tokio::select! {
        _ = &mut send_task => recv_task.abort(),
        _ = &mut recv_task => send_task.abort(),
    }

    info!(%username, %channel_id, "usuário desconectado");
    let _ = tx.send(ServerEvent::UserLeft {
        username,
        channel_id,
    });
}