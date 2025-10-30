use eframe::egui;
use crate::ui::{login::LoginPage, dashboard::DashboardPage, styles};

pub struct PasswordApp {
    logged_in: bool,
    master_key: Option<[u8; 32]>,
    login_page: LoginPage,
    dashboard: DashboardPage,
}

impl PasswordApp {
    pub fn new(cc: &eframe::CreationContext<'_>) -> Self {
        styles::set_modern_dark(&cc.egui_ctx); 
        Self {
            logged_in: false,
            master_key: None,
            login_page: LoginPage::default(),
            dashboard: DashboardPage::default(),
        }
    }
}

impl eframe::App for PasswordApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        if !self.logged_in {
            if let Some(key) = self.login_page.show(ctx) {
                self.master_key = Some(key);
                self.logged_in = true;
            }
        } else if let Some(key) = self.master_key {
            self.dashboard.show(ctx, key);
        }
    }
}
