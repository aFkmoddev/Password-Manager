use eframe::egui;

#[derive(Clone)]
pub struct Toast {
    pub message: String,
    timer: f32,
}

impl Toast {
    pub fn new(msg: &str, duration_sec: f32) -> Self {
        Self {
            message: msg.to_string(),
            timer: duration_sec,
        }
    }

    pub fn show(&self, ctx: &egui::Context) {
        
        egui::Area::new("toast_area".to_string().into())
            .anchor(egui::Align2::RIGHT_BOTTOM, [-20.0, -20.0])
            .show(ctx, |ui| {
               
                egui::Frame::popup(ui.style()).show(ui, |ui| {
                    ui.label(&self.message);
                });
            });

      
        ctx.request_repaint_after(std::time::Duration::from_secs_f32(0.1));
    }

    pub fn alive(&self) -> bool {
        self.timer > 0.0
    }
}
