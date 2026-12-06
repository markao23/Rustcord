use crate::protocol::{ClientEvent, ServerEvent};
use eframe::egui;
use futures_util::{SinkExt, StreamExt};
use std::sync::mpsc as std_mpsc;
use tokio::sync::mpsc as tokio_mpsc;
use tokio_tungstenite::{connect_async, tungstenite::Message};

pub enum UiCommand {
    Connect {
        server_url: String,
        channel: String,
        username: String,
    },
    SendMessage(String),
}

pub enum NetEvent {
    Connected(String),
    Disconnected(String),
    Server(ServerEvent),
}

pub struct NetworkBridge {
    cmd_tx: tokio_mpsc::UnboundedSender<UiCommand>,
    event_rx: std_mpsc::Receiver<NetEvent>,
}

impl NetworkBridge {
    pub fn spawn(egui_ctx: egui::Context) -> Self {
        let (cmd_tx, mut cmd_rx) = tokio_mpsc::unbounded_channel::<UiCommand>();
        let (event_tx, event_rx) = std_mpsc::channel::<NetEvent>();

        std::thread::spawn(move || {
            let rt = tokio::runtime::Builder::new_current_thread()
                .enable_all()
                .build()
                .expect("falha ao iniciar runtime Tokio do cliente");

            rt.block_on(async move {
                let mut active_task: Option<tokio::task::JoinHandle<()>> = None;
                let mut active_out_tx: Option<tokio_mpsc::UnboundedSender<String>> = None;

                while let Some(cmd) = cmd_rx.recv().await {
                    match cmd {
                        UiCommand::Connect {
                            server_url,
                            channel,
                            username,
                        } => {
                            if let Some(handle) = active_task.take() {
                                handle.abort();
                            }

                            let (out_tx, mut out_rx) = tokio_mpsc::unbounded_channel::<String>();
                            active_out_tx = Some(out_tx);

                            let ev_tx = event_tx.clone();
                            let ctx = egui_ctx.clone();

                            active_task = Some(tokio::spawn(async move {
                                let base = server_url.trim_end_matches('/');
                                let clean_user = username.trim().replace(' ', "_");
                                let url = format!("{base}/ws/{channel}?username={clean_user}");

                                let stream = match connect_async(&url).await {
                                    Ok((ws, _)) => ws,
                                    Err(err) => {
                                        let _ = ev_tx.send(NetEvent::Disconnected(format!(
                                            "Erro ao conectar: {err}"
                                        )));
                                        ctx.request_repaint();
                                        return;
                                    }
                                };

                                let _ = ev_tx.send(NetEvent::Connected(channel.clone()));
                                ctx.request_repaint();

                                let (mut write, mut read) = stream.split();

                                loop {
                                    tokio::select! {
                                        Some(content) = out_rx.recv() => {
                                            let payload = serde_json::to_string(
                                                &ClientEvent::SendMessage { content },
                                            );
                                            if let Ok(json) = payload {
                                                if write.send(Message::Text(json.into())).await.is_err() {
                                                    break;
                                                }
                                            }
                                        }
                                        incoming = read.next() => {
                                            match incoming {
                                                Some(Ok(Message::Text(text))) => {
                                                    if let Ok(event) = serde_json::from_str::<ServerEvent>(text.as_str()) {
                                                        let _ = ev_tx.send(NetEvent::Server(event));
                                                        ctx.request_repaint();
                                                    }
                                                }
                                                Some(Ok(Message::Close(_))) | Some(Err(_)) | None => break,
                                                _ => {}
                                            }
                                        }
                                    }
                                }

                                let _ = ev_tx.send(NetEvent::Disconnected(
                                    "Desconectado do servidor".into(),
                                ));
                                ctx.request_repaint();
                            }));
                        }
                        UiCommand::SendMessage(text) => {
                            if let Some(tx) = &active_out_tx {
                                let _ = tx.send(text);
                            }
                        }
                    }
                }
            });
        });

        Self { cmd_tx, event_rx }
    }

    pub fn connect(&self, server_url: &str, channel: &str, username: &str) {
        let _ = self.cmd_tx.send(UiCommand::Connect {
            server_url: server_url.to_string(),
            channel: channel.to_string(),
            username: username.to_string(),
        });
    }

    pub fn send_message(&self, content: String) {
        let _ = self.cmd_tx.send(UiCommand::SendMessage(content));
    }

    pub fn drain_events(&self) -> Vec<NetEvent> {
        let mut events = Vec::new();
        while let Ok(ev) = self.event_rx.try_recv() {
            events.push(ev);
        }
        events
    }
}