use crate::protocol::ServerEvent;
use crate::ui::network::{NetEvent, NetworkBridge};
use crate::ui::theme;
use eframe::egui::{
    self, Align2, Color32, CornerRadius, FontId, Frame, Margin, RichText, Stroke, Vec2,
};
use std::collections::HashMap;

enum ChatEntry {
    Message { author: String, content: String },
    System(String),
}

pub struct RustcordApp {
    net: NetworkBridge,
    server_url: String,
    username: String,
    logged_in: bool,
    connected: bool,
    status_note: String,
    channels: Vec<String>,
    active_channel: String,
    new_channel_input: String,
    history: HashMap<String, Vec<ChatEntry>>,
    draft: String,
}

impl RustcordApp {
    pub fn new(ctx: egui::Context) -> Self {
        Self {
            net: NetworkBridge::spawn(ctx),
            server_url: "ws://127.0.0.1:3000".into(),
            username: "dev_rust".into(),
            logged_in: false,
            connected: false,
            status_note: "Offline".into(),
            channels: vec![
                "geral".into(),
                "rust-dev".into(),
                "arquitetura".into(),
                "off-topic".into(),
            ],
            active_channel: "geral".into(),
            new_channel_input: String::new(),
            history: HashMap::new(),
            draft: String::new(),
        }
    }

    fn connect_to_channel(&mut self, channel: String) {
        self.active_channel = channel.clone();
        self.connected = false;
        self.status_note = format!("Conectando a #{channel}...");
        self.net.connect(&self.server_url, &channel, &self.username);
    }

    fn process_network(&mut self) {
        for event in self.net.drain_events() {
            match event {
                NetEvent::Connected(ch) => {
                    self.connected = true;
                    self.status_note = format!("Online em #{ch}");
                }
                NetEvent::Disconnected(reason) => {
                    self.connected = false;
                    self.status_note = reason;
                }
                NetEvent::Server(server_ev) => match server_ev {
                    ServerEvent::Message {
                        channel_id,
                        author,
                        content,
                        ..
                    } => {
                        self.history
                            .entry(channel_id)
                            .or_default()
                            .push(ChatEntry::Message { author, content });
                    }
                    ServerEvent::UserJoined {
                        username,
                        channel_id,
                    } => {
                        self.history
                            .entry(channel_id)
                            .or_default()
                            .push(ChatEntry::System(format!("{username} entrou no canal")));
                    }
                    ServerEvent::UserLeft {
                        username,
                        channel_id,
                    } => {
                        self.history
                            .entry(channel_id)
                            .or_default()
                            .push(ChatEntry::System(format!("{username} saiu do canal")));
                    }
                    ServerEvent::UserTyping { .. } => {}
                },
            }
        }
    }

    fn send_draft(&mut self) {
        let text = self.draft.trim().to_string();
        if text.is_empty() || !self.connected {
            return;
        }
        self.net.send_message(text);
        self.draft.clear();
    }

    fn draw_login(&mut self, ui: &mut egui::Ui) {
       egui::CentralPanel::default()
            .frame(Frame::new().fill(theme::BG_RAIL))
            .show(ui, |ui| {
                let card_width = 340.0;
                let card_outer_width = card_width + 56.0;
                let card_heigth = 310.0;
                let avail = ui.available_size();
                let top_space = ((avail.y - card_heigth) * 0.5).max(16.0);
                let left_spaces = ((avail.x - card_outer_width) * 0.5).max(16.0);

                ui.add_space(top_space);
                ui.horizontal(|ui| {
                    ui.add_space(left_spaces);
                    Frame::new()
                        .fill(theme::BG_SIDEBAR)
                        .corner_radius(CornerRadius::same(16))
                        .stroke(Stroke::new(1.0, theme::BORDER))
                        .inner_margin(Margin::same(28))
                        .show(ui, |ui| {
                            ui.set_width(card_width);
                            ui.vertical(|ui| {
                                ui.label(
                                    RichText::new("RUSTCORD")
                                        .size(22.0)
                                        .strong()
                                        .color(theme::ACCENT),  
                                );
                                ui.label(
                                    RichText::new("Chat real escrito em rust puro")
                                        .size(13.0)
                                        .color(theme::TEXT_MUTED)   
                                );
                                ui.add_space(18.0);

                                ui.label(
                                    RichText::new("SEU APELIDO")
                                            .size(11.0)
                                            .color(theme::TEXT_MUTED)
                                );
                                ui.add(
                                    egui::TextEdit::singleline(&mut self.username)
                                                .desired_width(f32::INFINITY)
                                                .margin(Margin::symmetric(10, 8))
                                );
                                ui.add_space(18.0);

                                ui.label(
                                    RichText::new("SERVIDOR WEBSOCKET")
                                            .size(11.0)
                                            .color(theme::TEXT_MUTED)
                                );
                                ui.add(
                                    egui::TextEdit::singleline(&mut self.server_url)
                                                .desired_width(f32::INFINITY)
                                                .margin(Margin::symmetric(10, 8)),   
                                );
                                ui.add_space(18.0);

                                let enter_pressed = ui.input(|i| i.key_pressed(egui::Key::Enter));
                                let btn = egui::Button::new(
                                    RichText::new("Entrar no Rustcord")
                                            .strong()
                                            .color(Color32::WHITE),
                                )
                                .fill(theme::ACCENT)
                                .corner_radius(CornerRadius::same(10))
                                .min_size(Vec2::new(ui.available_width(), 38.0));
                                
                                if (ui.add(btn).clicked() || enter_pressed)
                                    && !self.username.trim().is_empty()
                                {
                                    self.logged_in = true;
                                    let initial_channel = self.active_channel.clone();
                                    self.connect_to_channel(initial_channel);
                                }
                            });
                        });
                });
            });
    }

    fn draw_workspace_rail(&self, ui: &mut egui::Ui) {
        egui::Panel::left("workspace_rail")
            .resizable(false)
            .exact_size(68.0)
            .frame(
                Frame::new()
                    .fill(theme::BG_RAIL)
                    .inner_margin(Margin::symmetric(12, 14)),
            )
            .show(ui, |ui| {
                ui.vertical_centered(|ui| {
                    let (rect, _) =
                        ui.allocate_exact_size(Vec2::splat(44.0), egui::Sense::hover());
                    ui.painter()
                        .rect_filled(rect, CornerRadius::same(12), theme::ACCENT);
                    ui.painter().text(
                        rect.center(),
                        Align2::CENTER_CENTER,
                        "RC",
                        FontId::proportional(16.0),
                        Color32::WHITE,
                    );

                    ui.add_space(10.0);
                    let (sep, _) =
                        ui.allocate_exact_size(Vec2::new(28.0, 2.0), egui::Sense::hover());
                    ui.painter()
                        .rect_filled(sep, CornerRadius::same(1), theme::BORDER);
                });
            });
    }

    fn draw_channel_sidebar(&mut self, ui: &mut egui::Ui) {
        let mut next_channel: Option<String> = None;

        egui::Panel::left("channel_sidebar")
            .resizable(false)
            .exact_size(230.0)
            .frame(
                Frame::new()
                    .fill(theme::BG_SIDEBAR)
                    .stroke(Stroke::new(1.0, theme::BORDER))
                    .inner_margin(Margin::symmetric(12, 14)),
            )
            .show(ui, |ui| {
                ui.label(
                    RichText::new("Rustcord HQ")
                        .size(16.0)
                        .strong()
                        .color(theme::TEXT_PRIMARY),
                );
                ui.add_space(14.0);

                ui.label(
                    RichText::new("CANAIS DE TEXTO")
                        .size(11.0)
                        .strong()
                        .color(theme::TEXT_MUTED),
                );
                ui.add_space(6.0);

                for ch in &self.channels {
                    let is_active = *ch == self.active_channel;
                    let bg = if is_active {
                        theme::ACCENT_SOFT
                    } else {
                        Color32::TRANSPARENT
                    };

                    let btn = egui::Button::new(
                        RichText::new(format!("#  {ch}"))
                            .size(14.0)
                            .color(if is_active {
                                theme::TEXT_PRIMARY
                            } else {
                                theme::TEXT_MUTED
                            }),
                    )
                    .fill(bg)
                    .stroke(if is_active {
                        Stroke::new(1.0, theme::ACCENT)
                    } else {
                        Stroke::NONE
                    })
                    .corner_radius(CornerRadius::same(theme::RADIUS_SM))
                    .min_size(Vec2::new(ui.available_width(), 34.0));

                    if ui.add(btn).clicked() && !is_active {
                        next_channel = Some(ch.clone());
                    }
                }

                ui.add_space(10.0);
                let add_resp = ui.add(
                    egui::TextEdit::singleline(&mut self.new_channel_input)
                        .desired_width(f32::INFINITY)
                        .hint_text("+ criar canal e Enter"),
                );
                if add_resp.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter)) {
                    let slug = self
                        .new_channel_input
                        .trim()
                        .to_lowercase()
                        .replace(' ', "-");
                    if !slug.is_empty() {
                        if !self.channels.contains(&slug) {
                            self.channels.push(slug.clone());
                        }
                        next_channel = Some(slug);
                        self.new_channel_input.clear();
                    }
                }

                // Cartão de perfil do usuário no rodapé
                ui.with_layout(egui::Layout::bottom_up(egui::Align::LEFT), |ui| {
                    Frame::new()
                        .fill(theme::BG_ELEVATED)
                        .corner_radius(CornerRadius::same(10))
                        .inner_margin(Margin::same(10))
                        .show(ui, |ui| {
                            ui.set_width(ui.available_width());
                            ui.horizontal(|ui| {
                                draw_avatar(ui, &self.username, 32.0);
                                ui.vertical(|ui| {
                                    ui.label(
                                        RichText::new(&self.username)
                                            .strong()
                                            .size(13.0)
                                            .color(theme::TEXT_PRIMARY),
                                    );
                                    let dot_color = if self.connected {
                                        theme::ONLINE
                                    } else {
                                        theme::DANGER
                                    };
                                    ui.horizontal(|ui| {
                                        let (dot, _) = ui.allocate_exact_size(
                                            Vec2::splat(8.0),
                                            egui::Sense::hover(),
                                        );
                                        ui.painter().circle_filled(dot.center(), 4.0, dot_color);
                                        ui.label(
                                            RichText::new(&self.status_note)
                                                .size(11.0)
                                                .color(theme::TEXT_MUTED),
                                        );
                                    });
                                });
                            });
                        });
                });
            });

        if let Some(ch) = next_channel {
            self.connect_to_channel(ch);
        }
    }

    fn draw_chat_area(&mut self, ui: &mut egui::Ui) {
        // Cabeçalho do canal
        egui::Panel::top("chat_header")
            .exact_size(54.0)
            .frame(
                Frame::new()
                    .fill(theme::BG_CHAT)
                    .stroke(Stroke::new(1.0, theme::BORDER))
                    .inner_margin(Margin::symmetric(20, 12)),
            )
            .show(ui, |ui| {
                ui.horizontal_centered(|ui| {
                    ui.label(RichText::new("#").size(20.0).strong().color(theme::ACCENT));
                    ui.label(
                        RichText::new(&self.active_channel)
                            .size(16.0)
                            .strong()
                            .color(theme::TEXT_PRIMARY),
                    );
                    ui.add_space(12.0);
                    ui.label(
                        RichText::new("Sala em tempo real via WebSocket")
                            .size(12.0)
                            .color(theme::TEXT_MUTED),
                    );
                });
            });

        // Barra de digitação em pílula flutuante
        egui::Panel::bottom("composer")
            .frame(
                Frame::new()
                    .fill(theme::BG_CHAT)
                    .inner_margin(Margin::symmetric(20, 14)),
            )
            .show(ui, |ui| {
                Frame::new()
                    .fill(theme::BG_ELEVATED)
                    .corner_radius(CornerRadius::same(theme::RADIUS_PILL))
                    .stroke(Stroke::new(1.0, theme::BORDER))
                    .inner_margin(Margin::symmetric(14, 8))
                    .show(ui, |ui| {
                        ui.horizontal(|ui| {
                            let response = ui.add_sized(
                                Vec2::new(ui.available_width() - 84.0, 26.0),
                                egui::TextEdit::singleline(&mut self.draft)
                                    .frame(Frame::new())
                                    .hint_text(format!(
                                        "Enviar mensagem em #{}...",
                                        self.active_channel
                                    )),
                            );

                            let enter = response.lost_focus()
                                && ui.input(|i| i.key_pressed(egui::Key::Enter));

                            let send_btn = egui::Button::new(
                                RichText::new("Enviar").strong().color(Color32::WHITE),
                            )
                            .fill(theme::ACCENT)
                            .corner_radius(CornerRadius::same(10))
                            .min_size(Vec2::new(72.0, 28.0));

                            if ui.add(send_btn).clicked() || enter {
                                self.send_draft();
                                response.request_focus();
                            }
                        });
                    });
            });

        // Feed de mensagens com agrupamento automático por autor
        egui::CentralPanel::default()
            .frame(
                Frame::new()
                    .fill(theme::BG_CHAT)
                    .inner_margin(Margin::symmetric(20, 14)),
            )
            .show(ui, |ui| {
                egui::ScrollArea::vertical()
                    .auto_shrink([false, false])
                    .stick_to_bottom(true)
                    .show(ui, |ui| {
                        let Some(entries) = self.history.get(&self.active_channel) else {
                            draw_empty_state(ui, &self.active_channel);
                            return;
                        };

                        if entries.is_empty() {
                            draw_empty_state(ui, &self.active_channel);
                            return;
                        }

                        let mut last_author: Option<&str> = None;

                        for entry in entries {
                            match entry {
                                ChatEntry::System(text) => {
                                    last_author = None;
                                    ui.add_space(6.0);
                                    ui.label(
                                        RichText::new(format!("•  {text}"))
                                            .size(12.0)
                                            .italics()
                                            .color(theme::TEXT_MUTED),
                                    );
                                    ui.add_space(6.0);
                                }
                                ChatEntry::Message { author, content } => {
                                    let is_me = author == &self.username;
                                    let grouped = last_author == Some(author.as_str());
                                    last_author = Some(author.as_str());

                                    if !grouped {
                                        ui.add_space(10.0);
                                    }

                                    let fill = if is_me {
                                        theme::BG_OWN_MSG
                                    } else {
                                        Color32::TRANSPARENT
                                    };

                                    Frame::new()
                                        .fill(fill)
                                        .corner_radius(CornerRadius::same(8))
                                        .inner_margin(Margin::symmetric(8, 4))
                                        .show(ui, |ui| {
                                            ui.set_width(ui.available_width());
                                            ui.horizontal_top(|ui| {
                                                if grouped {
                                                    ui.add_space(44.0);
                                                } else {
                                                    draw_avatar(ui, author, 36.0);
                                                    ui.add_space(8.0);
                                                }

                                                ui.vertical(|ui| {
                                                    if !grouped {
                                                        ui.label(
                                                            RichText::new(author)
                                                                .strong()
                                                                .size(14.0)
                                                                .color(if is_me {
                                                                    theme::ACCENT
                                                                } else {
                                                                    theme::avatar_color(author)
                                                                }),
                                                        );
                                                    }
                                                    ui.add(
                                                        egui::Label::new(
                                                            RichText::new(content)
                                                                .size(14.0)
                                                                .color(theme::TEXT_PRIMARY),
                                                        )
                                                        .wrap(),
                                                    );
                                                });
                                            });
                                        });
                                }
                            }
                        }
                    });
            });
    }
}

fn draw_empty_state(ui: &mut egui::Ui, channel: &str) {
    ui.add_space(24.0);
    ui.label(
        RichText::new(format!("Bem-vindo a #{channel}"))
            .size(20.0)
            .strong()
            .color(theme::TEXT_PRIMARY),
    );
    ui.label(
        RichText::new("Este é o início da conversa neste canal.").color(theme::TEXT_MUTED),
    );
}

fn draw_avatar(ui: &mut egui::Ui, username: &str, size: f32) {
    let initial = username
        .chars()
        .next()
        .unwrap_or('?')
        .to_uppercase()
        .to_string();

    let (rect, _) = ui.allocate_exact_size(Vec2::splat(size), egui::Sense::hover());
    ui.painter()
        .circle_filled(rect.center(), size / 2.0, theme::avatar_color(username));
    ui.painter().text(
        rect.center(),
        Align2::CENTER_CENTER,
        initial,
        FontId::proportional(size * 0.44),
        Color32::WHITE,
    );
}

impl eframe::App for RustcordApp {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        self.process_network();

        if !self.logged_in {
            self.draw_login(ui);
            return;
        }

        self.draw_workspace_rail(ui);
        self.draw_channel_sidebar(ui);
        self.draw_chat_area(ui);
    }
}