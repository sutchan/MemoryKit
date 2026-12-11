//! 选项窗口：所有配置项的编辑入口。

use eframe::egui;
use memorykit_core::config::{ICON_PACK_COUNT, INTERVAL_MAX_SECS, INTERVAL_MIN_SECS};
use memorykit_core::i18n::{t, Key, Lang};

use crate::app::MemoryKitApp;

impl MemoryKitApp {
    pub(crate) fn draw_options(&mut self, ctx: &egui::Context) {
        if !self.show_options {
            return;
        }
        let lang = self.lang;
        let mut open = true;
        let mut apply = false;
        let mut cancel = false;

        egui::Window::new(t(lang, Key::BtnOptions))
            .open(&mut open)
            .resizable(false)
            .collapsible(false)
            .show(ctx, |ui| {
                ui.checkbox(
                    &mut self.draft.start_with_windows,
                    t(lang, Key::OptStartWithWindows),
                );
                ui.checkbox(&mut self.draft.hide_on_start, t(lang, Key::OptHideOnStart));
                ui.checkbox(
                    &mut self.draft.minimize_to_tray,
                    t(lang, Key::OptMinimizeToTray),
                );
                ui.checkbox(&mut self.draft.always_on_top, t(lang, Key::OptAlwaysOnTop));

                ui.separator();
                ui.label(egui::RichText::new(t(lang, Key::OptSectionAuto)).strong());
                ui.checkbox(
                    &mut self.draft.auto_optimize_enabled,
                    t(lang, Key::OptAutoEnable),
                );
                let auto_enabled = self.draft.auto_optimize_enabled;
                ui.add_enabled_ui(auto_enabled, |ui| {
                    ui.add(
                        egui::Slider::new(&mut self.draft.threshold_percent, 10..=99)
                            .text(t(lang, Key::OptThreshold))
                            .suffix("%"),
                    );
                    ui.horizontal(|ui| {
                        ui.label(t(lang, Key::OptInterval));
                        ui.add(
                            egui::DragValue::new(&mut self.draft.interval_secs)
                                .range(INTERVAL_MIN_SECS..=INTERVAL_MAX_SECS)
                                .suffix(" s"),
                        );
                    });
                    ui.label(
                        egui::RichText::new(t(lang, Key::OptIntervalHint))
                            .small()
                            .weak(),
                    );
                });

                ui.separator();
                ui.label(egui::RichText::new(t(lang, Key::OptSectionTarget)).strong());
                ui.label(t(lang, Key::OptExclusions));
                ui.add(
                    egui::TextEdit::multiline(&mut self.exclusions_text)
                        .desired_rows(2)
                        .desired_width(f32::INFINITY)
                        .hint_text("explorer.exe | dwm.exe"),
                );
                ui.label(
                    egui::RichText::new(t(lang, Key::OptExclusionsHint))
                        .small()
                        .weak(),
                );
                ui.checkbox(
                    &mut self.draft.include_services,
                    t(lang, Key::OptIncludeServices),
                );
                ui.checkbox(&mut self.draft.flush_lists, t(lang, Key::OptFlushLists));

                ui.separator();
                ui.horizontal(|ui| {
                    ui.label(t(lang, Key::OptLanguage));
                    let current = if self.draft.language.eq_ignore_ascii_case("auto") {
                        None
                    } else {
                        Lang::from_tag(&self.draft.language)
                    };
                    let selected_text = match current {
                        None => t(lang, Key::OptLanguageAuto).to_string(),
                        Some(value) => value.display_name().to_string(),
                    };
                    egui::ComboBox::from_id_salt("language")
                        .selected_text(selected_text)
                        .show_ui(ui, |ui| {
                            if ui
                                .selectable_label(current.is_none(), t(lang, Key::OptLanguageAuto))
                                .clicked()
                            {
                                self.draft.language = "auto".to_string();
                            }
                            for language in Lang::ALL {
                                if ui
                                    .selectable_label(
                                        current == Some(language),
                                        language.display_name(),
                                    )
                                    .clicked()
                                {
                                    self.draft.language = language.tag().to_string();
                                }
                            }
                        });
                });

                ui.horizontal(|ui| {
                    ui.label(t(lang, Key::OptTrayIconPack));
                    let current_pack = self.draft.tray_icon_pack;
                    egui::ComboBox::from_id_salt("icon-pack")
                        .selected_text(format!("#{}", current_pack + 1))
                        .show_ui(ui, |ui| {
                            for index in 0..ICON_PACK_COUNT {
                                if ui
                                    .selectable_label(
                                        current_pack == index,
                                        format!("#{}", index + 1),
                                    )
                                    .clicked()
                                {
                                    self.draft.tray_icon_pack = index;
                                }
                            }
                        });
                    ui.label(
                        egui::RichText::new(t(lang, Key::OptIconPackCustom))
                            .small()
                            .weak(),
                    );
                });

                ui.separator();
                ui.horizontal(|ui| {
                    if ui.button(t(lang, Key::BtnApply)).clicked() {
                        apply = true;
                    }
                    if ui.button(t(lang, Key::BtnCancel)).clicked() {
                        cancel = true;
                    }
                });
            });

        if apply {
            self.apply_options();
        }
        if cancel || !open {
            self.show_options = false;
        }
    }
}
