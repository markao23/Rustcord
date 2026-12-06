use eframe::egui::{self, Color32, CornerRadius, Stroke, Theme};

// Camadas de fundo
pub const BG_RAIL: Color32 = Color32::from_rgb(13, 14, 18);
pub const BG_SIDEBAR: Color32 = Color32::from_rgb(20, 22, 27);
pub const BG_CHAT: Color32 = Color32::from_rgb(26, 28, 34);
pub const BG_ELEVATED: Color32 = Color32::from_rgb(35, 38, 46);
pub const BG_HOVER: Color32 = Color32::from_rgb(44, 48, 58);
pub const BG_OWN_MSG: Color32 = Color32::from_rgb(31, 34, 42);

// Bordas e divisórias
pub const BORDER: Color32 = Color32::from_rgb(48, 52, 63);

// Identidade Rustcord (Cobre + Status)
pub const ACCENT: Color32 = Color32::from_rgb(224, 108, 67);
pub const ACCENT_SOFT: Color32 = Color32::from_rgb(66, 39, 32);
pub const ONLINE: Color32 = Color32::from_rgb(74, 222, 128);
pub const DANGER: Color32 = Color32::from_rgb(248, 113, 113);

// Tipografia
pub const TEXT_PRIMARY: Color32 = Color32::from_rgb(236, 239, 244);
pub const TEXT_MUTED: Color32 = Color32::from_rgb(142, 149, 165);

pub const RADIUS_SM: u8 = 8;
pub const RADIUS_PILL: u8 = 14;

pub fn apply_theme(ctx: &egui::Context) {
    ctx.set_theme(Theme::Dark);

    let mut style = (*ctx.style_of(Theme::Dark)).clone();
    style.spacing.item_spacing = egui::vec2(8.0, 6.0);
    style.spacing.button_padding = egui::vec2(10.0, 6.0);

    let mut visuals = egui::Visuals::dark();
    visuals.panel_fill = BG_CHAT;
    visuals.window_fill = BG_SIDEBAR;
    visuals.extreme_bg_color = BG_ELEVATED;

    visuals.widgets.noninteractive.bg_fill = BG_SIDEBAR;
    visuals.widgets.noninteractive.fg_stroke = Stroke::new(1.0, TEXT_PRIMARY);
    visuals.widgets.noninteractive.bg_stroke = Stroke::new(1.0, BORDER);

    visuals.widgets.inactive.bg_fill = BG_ELEVATED;
    visuals.widgets.inactive.fg_stroke = Stroke::new(1.0, TEXT_PRIMARY);
    visuals.widgets.inactive.corner_radius = CornerRadius::same(RADIUS_SM);
    visuals.widgets.inactive.bg_stroke = Stroke::NONE;

    visuals.widgets.hovered.bg_fill = BG_HOVER;
    visuals.widgets.hovered.fg_stroke = Stroke::new(1.0, Color32::WHITE);
    visuals.widgets.hovered.corner_radius = CornerRadius::same(RADIUS_SM);
    visuals.widgets.hovered.bg_stroke = Stroke::new(1.0, BORDER);

    visuals.widgets.active.bg_fill = ACCENT;
    visuals.widgets.active.fg_stroke = Stroke::new(1.0, Color32::WHITE);
    visuals.widgets.active.corner_radius = CornerRadius::same(RADIUS_SM);

    visuals.selection.bg_fill = ACCENT_SOFT;
    visuals.selection.stroke = Stroke::new(1.0, ACCENT);

    style.visuals = visuals;
    ctx.set_style_of(Theme::Dark, style);
}

/// Gera sempre a mesma cor de avatar para o mesmo nome de usuário
pub fn avatar_color(username: &str) -> Color32 {
    const PALETTE: [Color32; 6] = [
        Color32::from_rgb(224, 108, 67),  // Cobre
        Color32::from_rgb(56, 189, 248),  // Azul claro
        Color32::from_rgb(52, 211, 153),  // Esmeralda
        Color32::from_rgb(251, 191, 36),  // Âmbar
        Color32::from_rgb(244, 114, 182), // Rosa
        Color32::from_rgb(167, 139, 250), // Lavanda
    ];

    let hash = username
        .bytes()
        .fold(0usize, |acc, b| acc.wrapping_mul(31).wrapping_add(b as usize));
    PALETTE[hash % PALETTE.len()]
}