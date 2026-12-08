//! UI-03.1: workspace shell, without changes to discovery or asset storage.
use egui::Ui;

use crate::app::{App, ResultsViewMode};
use crate::ui::navigation::Section;
pub use crate::ui::preferences::Language;
use crate::ui::{inspector, layout, navigation, preferences, results, sidebar, toolbar, views};

#[derive(Default)]
pub struct Workspace {
    pub section: Section,
    pub language: Language,
    pub expanded: bool,
    pub manual_bind: bool,
    pub knowledge_query: String,
    pub discovery: crate::ui::discovery::DiscoveryState,
    pub inspector_tab: inspector::Tab,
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

    super::status_bar::show(app, ui);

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
                let height = ui.available_height();
                inspector::show(app, ui, language, height);
            });
    }

    egui::CentralPanel::default().show(ui, |ui| {
        if placement == layout::InspectorPlacement::Inline {
            egui::CollapsingHeader::new(language.text("Host inspector", "Карточка узла"))
                .id_salt("inline_device_inspector")
                .default_open(false)
                .show(ui, |ui| {
                    let height = layout::inline_inspector_height(ui.available_height());
                    inspector::show(app, ui, language, height);
                });
        }
        match app.workspace.section {
            Section::Discovery | Section::Devices => results::show(app, ui),
            section => views::show(section, app, ui),
        }
    });
    toolbar::show_confirmation(app, ui.ctx());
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
        for density in [
            crate::ui::tokens::Density::Standard,
            crate::ui::tokens::Density::Compact,
        ] {
            app.appearance.density = density;
            crate::ui::theme::apply_appearance(&ctx, app.appearance);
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
                for density in [
                    crate::ui::tokens::Density::Standard,
                    crate::ui::tokens::Density::Compact,
                ] {
                    let ctx = egui::Context::default();
                    crate::ui::theme::apply_appearance(
                        &ctx,
                        crate::ui::theme::Appearance {
                            theme,
                            density,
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
        let ctx = egui::Context::default();
        let expected_scope = app.refresh_input_preview().unwrap();
        for density in [
            crate::ui::tokens::Density::Standard,
            crate::ui::tokens::Density::Compact,
            crate::ui::tokens::Density::Standard,
        ] {
            app.appearance.density = density;
            crate::ui::theme::apply_appearance(&ctx, app.appearance);
            for language in [Language::English, Language::Russian] {
                app.workspace.language = language;
                for section in Section::ALL {
                    select_section(&mut app, section);
                    for width in [880.0, 1180.0, 1920.0] {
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
                        assert_eq!(app.appearance.density, density);
                        assert_eq!(app.refresh_input_preview().unwrap(), expected_scope);
                    }
                }
            }
        }
    }
}
