mod app;
mod calc;
mod climat;
mod export;
mod prefs;
mod model;
mod pages;
mod view;

use eframe::egui;

fn main() -> eframe::Result<()> {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([1280.0, 800.0])
            .with_title("Volets"),
        ..Default::default()
    };
    eframe::run_native(
        "Volets",
        options,
        Box::new(|_cc| Ok(Box::new(app::App::default()))),
    )
}
