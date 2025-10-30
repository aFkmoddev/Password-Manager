use eframe::egui::{self, Rounding, Stroke, Visuals, Color32};

pub fn set_modern_dark(ctx: &egui::Context) {
    let mut visuals = Visuals::dark();

    // window 
    visuals.window_rounding = Rounding::same(12.0);
    visuals.menu_rounding = Rounding::same(10.0); // panel_rounding حذف شد

    // colors
    visuals.window_fill = Color32::from_rgb(18, 20, 24);        // background
    visuals.widgets.inactive.bg_fill = Color32::from_rgb(28, 30, 34);
    visuals.widgets.hovered.bg_fill = Color32::from_rgb(44, 46, 51);
    visuals.widgets.active.bg_fill = Color32::from_rgb(60, 63, 68);

    // widget 
    visuals.widgets.inactive.rounding = Rounding::same(8.0);
    visuals.widgets.hovered.rounding = Rounding::same(10.0);
    visuals.widgets.active.rounding = Rounding::same(8.0);

    // selection 
    visuals.selection.bg_fill = Color32::from_rgb(58, 120, 255);
    visuals.selection.stroke = Stroke::new(1.0, Color32::from_rgb(30, 80, 220));

    ctx.set_visuals(visuals);

   
    let mut style = (*ctx.style()).clone();
    style.spacing.item_spacing = egui::vec2(10.0, 8.0);
    style.spacing.button_padding = egui::vec2(12.0, 8.0);
    style.text_styles.get_mut(&egui::TextStyle::Heading).map(|s| s.size = 20.0);
    ctx.set_style(style);
}
