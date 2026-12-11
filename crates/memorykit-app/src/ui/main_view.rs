//! 主视图：内存概览 + 一键优化。

use eframe::egui;
use memorykit_core::i18n::{format_bytes, t, tf, Key};

use crate::app::{MemoryKitApp, Status};

impl MemoryKitApp {
    pub(crate) fn draw_main(&mut self, ui: &mut egui::Ui) {
        let lang = self.lang;
        let mut do_optimize = false;
        let mut do_options = false;
        let mut do_about = false;
        let mut do_exit = false;

        ui.horizontal(|ui| {
            ui.heading(t(lang, Key::AppTitle));
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                let mode = if self.engine.is_elevated() {
                    t(lang, Key::ModeAdmin)
                } else {
                    t(lang, Key::ModeStandard)
                };
                ui.label(egui::RichText::new(mode).small().weak());
            });
        });
        ui.label(egui::RichText::new(t(lang, Key::Tagline)).small().weak());
        ui.add_space(6.0);
        ui.separator();

        ui.label(egui::RichText::new(t(lang, Key::SectionMemory)).strong());
        egui::Grid::new("memory-grid")
            .num_columns(2)
            .spacing([18.0, 4.0])
            .show(ui, |ui| {
                ui.label(t(lang, Key::LabelTotal));
                ui.monospace(format_bytes(self.snapshot.total_bytes));
                ui.end_row();

                ui.label(t(lang, Key::LabelUsed));
                ui.monospace(format_bytes(self.snapshot.used_bytes()));
                ui.end_row();

                ui.label(t(lang, Key::LabelFree));
                ui.monospace(format_bytes(self.snapshot.available_bytes));
                ui.end_row();
            });

        ui.add_space(4.0);
        let percent = self.snapshot.used_percent_rounded();
        ui.add(
            egui::ProgressBar::new(percent as f32 / 100.0)
                .fill(usage_color(percent))
                .desired_height(16.0)
                .text(format!("{percent}%")),
        );

        if let Some((freed, count)) = self.last_recovered {
            let text = tf(
                lang,
                Key::NotifyOptimized,
                &[
                    ("freed", &format_bytes(freed)),
                    ("count", &count.to_string()),
                ],
            );
            ui.label(
                egui::RichText::new(text)
                    .strong()
                    .color(egui::Color32::from_rgb(52, 168, 108)),
            );
        }

        ui.add_space(8.0);
        ui.horizontal(|ui| {
            let label = if self.config.flush_lists {
                t(lang, Key::BtnOptimizeFlush)
            } else {
                t(lang, Key::BtnOptimize)
            };
            let enabled = !self.optimizer.is_busy();
            let button = egui::Button::new(egui::RichText::new(label).strong())
                .min_size(egui::vec2(160.0, 32.0));
            if ui.add_enabled(enabled, button).clicked() {
                do_optimize = true;
            }
            if ui.button(t(lang, Key::BtnOptions)).clicked() {
                do_options = true;
            }
            if ui.button(t(lang, Key::BtnAbout)).clicked() {
                do_about = true;
            }
            if ui.button(t(lang, Key::BtnExit)).clicked() {
                do_exit = true;
            }
        });

        ui.add_space(6.0);
        ui.separator();

        let status_text = match &self.status {
            Status::NeverRun => t(lang, Key::StatusNeverRun).to_string(),
            Status::Working => t(lang, Key::StatusWorking).to_string(),
            Status::Done => t(lang, Key::StatusDone).to_string(),
            Status::Failed(reason) => format!("{}: {reason}", t(lang, Key::StatusFailed)),
        };
        ui.label(egui::RichText::new(status_text).small());

        if let Some(notice) = &self.notice {
            ui.label(
                egui::RichText::new(notice)
                    .small()
                    .color(egui::Color32::from_rgb(200, 140, 40)),
            );
        }

        if !self.engine.is_elevated() {
            ui.label(
                egui::RichText::new(t(lang, Key::ModeStandardHint))
                    .small()
                    .weak(),
            );
        }

        if do_optimize {
            self.start_optimize();
        }
        if do_options {
            self.open_options();
        }
        if do_about {
            self.show_about = true;
        }
        if do_exit {
            self.quit = true;
        }
    }

    /// 关于窗口。
    pub(crate) fn draw_about(&mut self, ctx: &egui::Context) {
        if !self.show_about {
            return;
        }
        let lang = self.lang;
        let mut open = true;
        egui::Window::new(t(lang, Key::AboutTitle))
            .open(&mut open)
            .resizable(false)
            .collapsible(false)
            .show(ctx, |ui| {
                ui.label(t(lang, Key::AboutBody));
                ui.add_space(4.0);
                ui.label(
                    egui::RichText::new(format!("v{}", memorykit_core::VERSION))
                        .small()
                        .weak(),
                );
                ui.label(
                    egui::RichText::new("MIT License")
                        .small()
                        .weak(),
                );
                ui.horizontal(|ui| {
                    ui.label(format!(
                        "{}: {}",
                        t(lang, Key::SectionMemory),
                        self.config_path.display()
                    ));
                });
                ui.add_space(4.0);
            });
        if !open {
            self.show_about = false;
        }
    }
}

fn usage_color(percent: u8) -> egui::Color32 {
    if percent >= 90 {
        egui::Color32::from_rgb(200, 68, 68)
    } else if percent >= 70 {
        egui::Color32::from_rgb(214, 158, 46)
    } else {
        egui::Color32::from_rgb(52, 168, 108)
    }
}
