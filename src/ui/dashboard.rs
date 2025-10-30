use crate::crypto;
use crate::model::Credential;
use crate::storage;
use crate::ui::toast::Toast;
use eframe::egui;
use egui_extras::{Column, TableBuilder};

#[derive(Default, Clone)]
pub struct DashboardPage {
    creds: Vec<Credential>,
    site: String,
    username: String,
    password: String,
    toast: Option<Toast>,
    to_delete_index: Option<usize>,
    search_query: String,
}

impl DashboardPage {
    pub fn show(&mut self, ctx: &egui::Context, key: [u8; 32]) {
        if self.creds.is_empty() {
            if let Ok(enc) = std::fs::read_to_string("passwords.json.enc") {
                if !enc.is_empty() {
                    if let Ok(json) = std::panic::catch_unwind(|| crypto::decrypt(&enc, &key)) {
                        if let Ok(list) = serde_json::from_str::<Vec<Credential>>(&json) {
                            self.creds = list;
                        }
                    }
                }
            }
        }

        egui::CentralPanel::default().show(ctx, |ui| {
            ui.heading("Passwords");
            ui.add_space(6.0);

            // top bar
            ui.horizontal(|ui| {
                ui.add(
                    egui::TextEdit::singleline(&mut self.search_query)
                        .hint_text("Search site or username..."),
                );
                if ui.button("Clear").clicked() {
                    self.search_query.clear();
                }
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if ui.button("➕ New").clicked() {}
                });
            });

            ui.add_space(8.0);

            // Add new credential
            egui::CollapsingHeader::new("Add new credential")
                .default_open(false)
                .show(ui, |ui| {
                    ui.horizontal(|ui| {
                        ui.vertical(|ui| {
                            ui.label("Site");
                            ui.add(egui::TextEdit::singleline(&mut self.site));
                        });
                        ui.vertical(|ui| {
                            ui.label("Username");
                            ui.add(egui::TextEdit::singleline(&mut self.username));
                        });
                        ui.vertical(|ui| {
                            ui.label("Password");
                            ui.add(
                                egui::TextEdit::singleline(&mut self.password).password(false),
                            );
                        });
                    });

                    ui.horizontal(|ui| {
                        if ui.button("Save").clicked() {
                            if self.site.trim().is_empty() {
                                self.toast = Some(Toast::new("Site cannot be empty", 2.0));
                            } else {
                                let cred = Credential {
                                    site: self.site.trim().to_string(),
                                    username: self.username.trim().to_string(),
                                    password: self.password.trim().to_string(),
                                };
                                self.creds.push(cred);
                                if let Ok(json) = serde_json::to_string_pretty(&self.creds) {
                                    let enc = crypto::encrypt(&json, &key);
                                    storage::save(&enc);
                                    self.toast = Some(Toast::new("Saved", 2.0));
                                    self.site.clear();
                                    self.username.clear();
                                    self.password.clear();
                                }
                            }
                        }

                        if ui.button("Generate").clicked() {
                            self.password = crypto::generate_password(16);
                        }

                        if !self.password.is_empty() {
                            if ui.button("Copy Generated").clicked() {
                                ui.output_mut(|o| o.copied_text = self.password.clone());
                                self.toast = Some(Toast::new("Generated password copied", 2.0));
                            }
                        }
                    });
                });

            ui.add_space(8.0);

            // Filtered results
            let results: Vec<(usize, Credential)> = self
                .creds
                .iter()
                .enumerate()
                .filter(|(_, c)| {
                    if self.search_query.trim().is_empty() {
                        true
                    } else {
                        let q = self.search_query.to_lowercase();
                        c.site.to_lowercase().contains(&q)
                            || c.username.to_lowercase().contains(&q)
                    }
                })
                .map(|(i, c)| (i, c.clone()))
                .collect();

            // table
            TableBuilder::new(ui)
                .striped(true)
                .column(Column::initial(180.0))
                .column(Column::initial(160.0))
                .column(Column::initial(220.0))
                .column(Column::exact(140.0))
                .header(30.0, |mut header| {
                    header.col(|ui| { ui.label(egui::RichText::new("Site").strong()); });
                    header.col(|ui| { ui.label(egui::RichText::new("Username").strong()); });
                    header.col(|ui| { ui.label(egui::RichText::new("Password").strong()); });
                    header.col(|ui| { ui.label(egui::RichText::new("Actions").strong()); });
                })
                .body(|mut body| {
                    for (idx, c) in results {
                        body.row(36.0, |mut row| {
                            row.col(|ui| { ui.label(&c.site); });
                            row.col(|ui| { ui.label(&c.username); });
                            row.col(|ui| { ui.add(egui::Label::new(&c.password).wrap(false)); });
                            row.col(|ui| {
                                ui.horizontal(|ui| {
                                    if ui.button("Copy").clicked() {
                                        ui.output_mut(|o| o.copied_text = c.password.clone());
                                        self.toast = Some(Toast::new("Copied to clipboard", 2.0));
                                    }
                                    if ui.button("Delete").clicked() {
                                        self.to_delete_index = Some(idx);
                                    }
                                });
                            });
                        });
                    }
                });

            // deletion
            if let Some(i) = self.to_delete_index.take() {
                if i < self.creds.len() {
                    self.creds.remove(i);
                    if let Ok(json) = serde_json::to_string_pretty(&self.creds) {
                        let enc = crypto::encrypt(&json, &key);
                        storage::save(&enc);
                    }
                    self.toast = Some(Toast::new("Deleted", 2.0));
                }
            }

            // show toast
            if let Some(t) = &self.toast {
                t.show(ctx);
                if !t.alive() {
                    self.toast = None;
                }
            }
        });
    }
}
