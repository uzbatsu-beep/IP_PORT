//! Routes reuse existing application services rather than owning scanner state.
use egui::{RichText, Ui};

use super::commands::{self, AppCommand};
use super::{components, knowledge, navigation::Section, rtt_view, sidebar};
use crate::app::App;

pub fn show(section: Section, app: &mut App, ui: &mut Ui) {
    let language = app.settings.language;
    egui::ScrollArea::vertical().show(ui, |ui| {
        components::section_heading(ui, section.name(language));
        match section {
            Section::Diagnostics => {
                ui.label(app.progress_text());
                if let Some(stats) = app.current_rtt_stats() {
                    rtt_view::show_rtt_panel(app, &stats, ui);
                } else {
                    ui.label(language.text("No measured RTT", "Нет измерений RTT"));
                }
                ui.label(format!(
                    "PTR: {} / {}",
                    app.host_info_stats.ptr_resolved, app.host_info_stats.completed
                ));
                ui.label(format!("MAC: {}", app.host_info_stats.mac_found));
                if let Some(error) = &app.host_info_stats.last_ptr_error {
                    ui.label(RichText::new(error).color(super::theme::warning(ui)));
                }
            }
            Section::Knowledge => {
                egui::CollapsingHeader::new("IEEE OUI")
                    .default_open(true)
                    .show(ui, |ui| {
                        ui.add_enabled_ui(!app.is_running(), |ui| sidebar::show_oui(app, ui));
                    });
                ui.add_enabled_ui(!app.is_running(), |ui| sidebar::show_services(app, ui));
                ui.separator();
                knowledge::show(&mut app.workspace.knowledge_query, language, ui);
            }
            Section::Reports => {
                ui.label(language.text(
                    "Export all stored results (not the filter).",
                    "Экспорт всех сохранённых результатов без учёта фильтра.",
                ));
                ui.horizontal_wrapped(|ui| {
                    for (label, action) in [
                        ("CSV", AppCommand::ExportCsv),
                        ("JSON", AppCommand::ExportJson),
                        ("HTML", AppCommand::ExportHtml),
                    ] {
                        let enabled = commands::available(app, action);
                        if ui.add_enabled(enabled, egui::Button::new(label)).clicked() {
                            commands::execute(app, ui.ctx(), action);
                        }
                    }
                });
                if app.is_exporting() {
                    ui.spinner();
                }
                if let Some(path) = &app.last_export_path
                    && ui.link(path.display().to_string()).clicked()
                {
                    crate::export::reveal_in_file_manager(path);
                }
            }
            Section::Settings => {
                sidebar::show_appearance(app, ui);
                ui.label(language.text("Shell language", "Язык оболочки"));
                let previous = app.settings.language;
                ui.horizontal(|ui| {
                    ui.selectable_value(
                        &mut app.settings.language,
                        super::preferences::Language::English,
                        "EN",
                    );
                    ui.selectable_value(
                        &mut app.settings.language,
                        super::preferences::Language::Russian,
                        "RU",
                    );
                });
                if previous != app.settings.language {
                    app.save_settings(ui.ctx(), false);
                }
                let language = app.settings.language;
                if ui.button(language.text("Reset all settings", "Сброс всех настроек")).clicked() {
                    app.reset_settings(ui.ctx());
                }
                use super::preferences::SaveStatus;
                match &app.settings_persistence.status {
                    SaveStatus::Defaults => {
                        ui.label(language.text("Default settings (not saved yet)", "Настройки по умолчанию (ещё не сохранены)"));
                    }
                    SaveStatus::Saved => {
                        ui.label(language.text("Settings saved", "Настройки сохранены"));
                    }
                    SaveStatus::Saving => {
                        ui.horizontal(|ui| {
                            ui.spinner();
                            ui.label(language.text("Saving settings…", "Сохранение настроек…"));
                        });
                    }
                    SaveStatus::Failed(error) => {
                        ui.label(RichText::new(language.text("Settings not saved", "Настройки не сохранены")).color(super::theme::error(ui)));
                        ui.label(error);
                        if ui.button(language.text("Retry save", "Повторить сохранение")).clicked() {
                            app.save_settings(ui.ctx(), false);
                        }
                    }
                    SaveStatus::RecoveryRequired(error) => {
                        ui.label(RichText::new(language.text("Settings recovery required", "Требуется восстановление настроек")).color(super::theme::error(ui)));
                        ui.label(error);
                        ui.label(language.text(
                            "Original legacy files are kept; an invalid settings.json is backed up before replacement.",
                            "Старые файлы сохраняются; повреждённый settings.json копируется перед заменой.",
                        ));
                        if ui.button(language.text("Recover and save", "Восстановить и сохранить")).clicked() {
                            app.save_settings(ui.ctx(), true);
                        }
                    }
                }
                ui.label(language.text(
                    "Existing scanner messages are not fully translated yet.",
                    "Сообщения сканера пока переведены не полностью.",
                ));
            }
            Section::Discovery | Section::Devices => {}
        }
    });
}
