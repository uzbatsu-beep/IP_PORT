//! UI-03.1: workspace shell, without changes to discovery or asset storage.
use egui::{RichText, Ui};

use crate::app::{App, ResultsViewMode, StatusLevel};
use crate::ui::navigation::Section;
pub use crate::ui::preferences::Language;
use crate::ui::{components, layout, navigation, preferences, results, sidebar, toolbar, views};

#[derive(Default)]
pub struct Workspace {
    pub section: Section,
    pub language: Language,
    pub expanded: bool,
    pub manual_bind: bool,
    pub knowledge_query: String,
    pub discovery: crate::ui::discovery::DiscoveryState,
    pub pending_start: Option<toolbar::ScanContext>,
    preference_path: Option<std::path::PathBuf>,
    pub preference_error: Option<String>,
}

impl Workspace {
    pub fn restore_preferences(&mut self) {
        self.preference_path = preferences::path();
        if let Some(path) = &self.preference_path {
            match preferences::load(path) {
                Ok(language) => self.language = language,
                Err(error) => self.preference_error = Some(error.to_string()),
            }
        } else {
            self.preference_error = Some("Settings directory unavailable".to_owned());
        }
    }

    pub fn save_language(&mut self) {
        self.preference_error = match &self.preference_path {
            Some(path) => preferences::save(path, self.language)
                .err()
                .map(|error| error.to_string()),
            None => Some("Settings directory unavailable".to_owned()),
        };
    }
}

pub fn initial_view() -> ResultsViewMode {
    ResultsViewMode::GroupedByHost
}

fn select_section(app: &mut App, section: Section) {
    app.workspace.section = section;
}

pub fn show(app: &mut App, ui: &mut Ui) {
    let language = app.workspace.language;

    toolbar::show(app, ui);

    egui::Panel::bottom("workspace_status")
        .resizable(false)
        .show(ui, |ui| {
            ui.horizontal_wrapped(|ui| {
                let level = if app.is_stopping() {
                    StatusLevel::Stopping
                } else if app.is_running() {
                    StatusLevel::Running
                } else {
                    app.status_level
                };
                let state = match level {
                    StatusLevel::Idle => language.text("Ready", "Готово"),
                    StatusLevel::Running => language.text("Scanning", "Сканирование"),
                    StatusLevel::Stopping => language.text("Stopping", "Остановка"),
                    StatusLevel::Success => language.text("Completed", "Завершено"),
                    StatusLevel::Error => language.text("Error", "Ошибка"),
                };
                ui.label(components::status_text(ui, state, level));
                ui.separator();
                ui.label(format!(
                    "{} {}/{}",
                    language.text("Probes:", "Проверки:"),
                    app.done_probes,
                    app.total_probes
                ));
                ui.separator();
                ui.label(format!(
                    "{} {}",
                    language.text("Stored:", "Сохранено:"),
                    app.results().len()
                ));
                if !app.status.is_empty() {
                    ui.label(RichText::new(&app.status).small().weak());
                }
            });
        });

    if let Some(section) = navigation::show(app, ui) {
        if section == Section::Settings {
            super::commands::execute(app, ui.ctx(), super::commands::AppCommand::OpenSettings);
        } else {
            select_section(app, section);
        }
    }

    if app.workspace.section == Section::Discovery {
        let widths = layout::discovery_widths(ui.available_width(), app.view_mode);
        egui::Panel::left("controls")
            .resizable(true)
            .default_size(widths.default)
            .size_range(widths.min..=widths.max)
            .show(ui, |ui| {
                egui::ScrollArea::vertical().show(ui, |ui| {
                    sidebar::show(app, ui);
                });
            });
    }

    let placement = layout::inspector_placement(
        ui.available_width(),
        app.workspace.section.has_results(),
        app.selected_host().is_some(),
        app.view_mode,
    );
    if placement == layout::InspectorPlacement::Right {
        egui::Panel::right("workspace_inspector")
            .resizable(false)
            .default_size(layout::INSPECTOR_WIDTH)
            .size_range(layout::INSPECTOR_WIDTH..=layout::INSPECTOR_WIDTH)
            .show(ui, |ui| {
                egui::ScrollArea::vertical().show(ui, |ui| {
                    inspector(app, ui, language);
                });
            });
    }

    egui::CentralPanel::default().show(ui, |ui| {
        if placement == layout::InspectorPlacement::Inline {
            egui::CollapsingHeader::new(language.text("Device inspector", "Карточка устройства"))
                .id_salt("inline_device_inspector")
                .default_open(false)
                .show(ui, |ui| {
                    let height = layout::inline_inspector_height(ui.available_height());
                    egui::ScrollArea::vertical()
                        .id_salt("inline_inspector_scroll")
                        .max_height(height)
                        .show(ui, |ui| inspector(app, ui, language));
                });
        }
        match app.workspace.section {
            Section::Discovery | Section::Devices => results::show(app, ui),
            section => views::show(section, app, ui),
        }
    });
    toolbar::show_confirmation(app, ui.ctx());
}

fn inspector(app: &App, ui: &mut Ui, language: Language) {
    components::section_heading(ui, language.text("Device inspector", "Карточка устройства"));
    let Some(ip) = app.selected_host() else {
        ui.label(
            RichText::new(language.text(
                "Select a result to inspect its observed host.",
                "Выберите результат для просмотра наблюдаемого узла.",
            ))
            .weak(),
        );
        return;
    };
    let info = app.host_info().get(&ip);
    let unavailable = language.text("Not observed", "Нет наблюдения");
    ui.label(RichText::new(ip.to_string()).monospace().strong());
    ui.label(
        RichText::new(language.text(
            "Observed IP host; physical identity unverified.",
            "Наблюдаемый IP-узел; физическое устройство не подтверждено.",
        ))
        .small()
        .weak(),
    );
    components::section_divider(ui);
    for (label, value) in [
        (
            language.text("Hostname (PTR)", "Имя узла (PTR)"),
            info.and_then(|i| i.hostname.as_deref())
                .unwrap_or(unavailable),
        ),
        (
            language.text("MAC (neighbor cache)", "MAC (кэш соседей)"),
            info.and_then(|i| i.mac.as_deref()).unwrap_or(unavailable),
        ),
        (
            language.text("OUI vendor", "Владелец OUI"),
            info.and_then(|i| i.vendor.as_deref())
                .unwrap_or(unavailable),
        ),
    ] {
        ui.label(RichText::new(label).weak().small());
        ui.label(value);
    }
    if info.is_some_and(|i| i.neighbor_ambiguous) {
        ui.label(components::semantic_text(
            ui,
            language.text("Ambiguous neighbor records", "Неоднозначные записи соседей"),
            components::Tone::Warning,
        ));
    }
    components::section_divider(ui);
    let Some(index) = app.selected_endpoint_index() else {
        ui.label(language.text(
            "Select an endpoint to inspect its service.",
            "Выберите порт для просмотра сервиса.",
        ));
        return;
    };
    let row = app.row(index);
    ui.label(RichText::new(language.text("Selected endpoint", "Выбранный порт")).strong());
    ui.label(format!("{}/{}", row.port_text, row.protocol_text));
    ui.label(row.state_text);
    ui.label(&row.raw.service);
    ui.label(&row.latency_text);
    ui.label(
        RichText::new(language.text(
            "A port or OUI does not establish a device model.",
            "Порт или OUI не подтверждают модель устройства.",
        ))
        .small()
        .weak(),
    );
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::net::{IpAddr, Ipv4Addr};
    use std::time::Duration;

    #[test]
    fn startup_and_navigation_preserve_scan_configuration() {
        let mut app = App::default_state();
        assert_eq!(initial_view(), ResultsViewMode::GroupedByHost);
        let targets = app.targets_input.clone();
        app.push_result(crate::scanner::ScanResult::new(
            IpAddr::V4(Ipv4Addr::LOCALHOST),
            80,
            crate::scanner::probe::service_name(80),
            Duration::from_millis(1),
        ));
        app.select_endpoint(0);
        app.view_mode = ResultsViewMode::Flat;
        select_section(&mut app, Section::Devices);
        assert_eq!(app.view_mode, ResultsViewMode::Flat);
        select_section(&mut app, Section::Settings);
        select_section(&mut app, Section::Discovery);
        assert_eq!(app.targets_input, targets);
        assert_eq!(app.results().len(), 1);
        assert_eq!(app.selected_endpoint_index(), Some(0));
    }

    #[test]
    fn adaptive_layout_preserves_scan_draft_and_selection() {
        let mut app = App::default_state();
        app.targets_input = "192.0.2.1-254".to_owned();
        app.ports_input = "80,502".to_owned();
        let expected_scope = app.refresh_input_preview().unwrap();
        app.push_result(crate::scanner::ScanResult::new(
            IpAddr::V4(Ipv4Addr::LOCALHOST),
            80,
            crate::scanner::probe::service_name(80),
            Duration::from_millis(1),
        ));
        app.select_endpoint(0);
        let ctx = egui::Context::default();
        crate::ui::theme::apply(&ctx);
        for expanded in [false, true] {
            app.workspace.expanded = expanded;
            for mode in [ResultsViewMode::GroupedByHost, ResultsViewMode::Flat] {
                app.view_mode = mode;
                for section in [Section::Discovery, Section::Devices, Section::Settings] {
                    select_section(&mut app, section);
                    for width in [880.0, 1180.0, 1440.0, 1920.0] {
                        let input = egui::RawInput {
                            screen_rect: Some(egui::Rect::from_min_size(
                                egui::Pos2::ZERO,
                                egui::vec2(width, 560.0),
                            )),
                            ..Default::default()
                        };
                        let mut output = ctx.run_ui(input, |ui| app.update_ui(ui));
                        output.textures_delta.clear();
                        assert!(!output.shapes.is_empty());
                        assert_eq!(app.selected_endpoint_index(), Some(0));
                        assert_eq!(app.results().len(), 1);
                        assert_eq!(app.refresh_input_preview().unwrap(), expected_scope);
                    }
                }
            }
        }
    }

    #[test]
    fn high_impact_modal_renders_at_minimum_size_in_both_languages_and_themes() {
        let mut app = App::default_state();
        app.concurrency = 257;
        for language in [Language::English, Language::Russian] {
            app.workspace.language = language;
            for theme in [
                crate::ui::theme::Theme::Light,
                crate::ui::theme::Theme::Dark,
            ] {
                let ctx = egui::Context::default();
                crate::ui::theme::apply_appearance(
                    &ctx,
                    crate::ui::theme::Appearance {
                        theme,
                        ..Default::default()
                    },
                );
                app.workspace.pending_start = Some(toolbar::ScanContext::from_app(&mut app));
                let input = egui::RawInput {
                    screen_rect: Some(egui::Rect::from_min_size(
                        egui::Pos2::ZERO,
                        egui::vec2(880.0, 560.0),
                    )),
                    ..Default::default()
                };
                let mut output = ctx.run_ui(input, |ui| app.update_ui(ui));
                output.textures_delta.clear();
                assert!(!output.shapes.is_empty());
                assert!(app.workspace.pending_start.is_some());
                assert!(!app.is_running());
            }
        }
    }

    #[test]
    fn workspace_shell_renders_at_supported_widths_and_languages() {
        let mut app = App::default_state();
        app.push_result(crate::scanner::ScanResult::new(
            IpAddr::V4(Ipv4Addr::LOCALHOST),
            80,
            crate::scanner::probe::service_name(80),
            Duration::from_millis(1),
        ));
        app.select_endpoint(0);
        for language in [Language::English, Language::Russian] {
            app.workspace.language = language;
            for section in Section::ALL {
                select_section(&mut app, section);
                for width in [880.0, 1180.0, 1920.0] {
                    let ctx = egui::Context::default();
                    crate::ui::theme::apply(&ctx);
                    let input = egui::RawInput {
                        screen_rect: Some(egui::Rect::from_min_size(
                            egui::Pos2::ZERO,
                            egui::vec2(width, 760.0),
                        )),
                        ..Default::default()
                    };
                    let mut output = ctx.run_ui(input, |ui| app.update_ui(ui));
                    output.textures_delta.clear();
                    assert!(!output.shapes.is_empty());
                    assert_eq!(app.selected_endpoint_index(), Some(0));
                    assert_eq!(app.results().len(), 1);
                }
            }
        }
    }
}
