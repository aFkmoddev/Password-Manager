mod app;
mod crypto;
mod model;
mod storage;
mod ui;

use eframe::{egui, NativeOptions};

fn main() -> eframe::Result<()> {
    let native_options = NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([1000.0, 700.0]),
        ..Default::default()
    };

    eframe::run_native(
        "Password Manager",
        native_options,
        Box::new(|cc| Box::new(app::PasswordApp::new(cc))),
    )
}
