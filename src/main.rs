#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod app;
mod export;
mod host_info;
mod knowledge_service;
mod oui_registry;
mod oui_store;
mod profile;
#[cfg(windows)]
mod qa;
mod results;
mod scanner;
mod ui;

fn main() -> eframe::Result<()> {
    #[cfg(windows)]
    if std::env::args().any(|arg| arg == "--backend-qa") {
        return qa::run();
    }

    let startup = ui::preferences::Startup::load();
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([1180.0, 760.0])
            .with_min_inner_size([880.0, 560.0])
            .with_title("IP / PORT Scanner"),
        ..Default::default()
    };

    eframe::run_native(
        "IP / PORT Scanner",
        options,
        Box::new(move |cc| Ok(Box::new(app::App::new(cc, startup)))),
    )
}
