use eframe::egui;

#[derive(Default)]
pub struct LoginPage {
    input: String,
}

impl LoginPage {
    pub fn show(&mut self, ctx: &egui::Context) -> Option<[u8; 32]> {
        let mut result = None;

        egui::CentralPanel::default().show(ctx, |ui| {
            ui.vertical_centered(|ui| {
                ui.heading("🔐 Password Manager");
                ui.label("Enter your 32-character Master Key:");
                ui.add_space(10.0);
                ui.text_edit_singleline(&mut self.input);
                ui.add_space(10.0);
                if ui.button("Continue").clicked() && self.input.len() == 32 {
                    result = Some(self.input.clone().into_bytes().try_into().unwrap());
                }
            });
        });

        result
    }
}
