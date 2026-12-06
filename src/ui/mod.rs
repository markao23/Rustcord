pub mod app;
pub mod network;
pub mod theme;

pub fn run_client() -> eframe::Result<()> {
    let options = eframe::NativeOptions {
        viewport: eframe::egui::ViewportBuilder::default()
            .with_inner_size([1080.0, 680.0])
            .with_min_inner_size([720.0, 480.0])
            .with_title("Rustcord"),
        ..Default::default()
    };

    eframe::run_native(
        "Rustcord",
        options,
        Box::new(|cc| {
            theme::apply_theme(&cc.egui_ctx);
            Ok(Box::new(app::RustcordApp::new(cc.egui_ctx.clone())))
        }),
    )
}