//! Discovery modes select configuration only; all validation stays in ScopePreview.
use egui::{RichText, Ui};

use super::preferences::Language;
use crate::app::{App, ScopePreview};
use crate::knowledge_service::{self, Selection};
use crate::scanner::{ScanProtocol, presets};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Mode {
    #[default]
    General,
    Industrial,
    Custom,
}

/// Tuning presets are independent of target, port and transport selection.
pub const SAFE_OT_CONCURRENCY: usize = 32;
pub const SAFE_OT_TIMEOUT_MS: u64 = 1500;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Policy {
    #[default]
    SafeOt,
    Standard,
    FastIt,
    Manual,
}

impl Policy {
    pub const ALL: [Self; 4] = [Self::SafeOt, Self::Standard, Self::FastIt, Self::Manual];

    pub fn label(self, lang: Language) -> &'static str {
        match self {
            Self::SafeOt => "Safe OT",
            Self::Standard => "Standard",
            Self::FastIt => "Fast IT",
            Self::Manual => lang.text("Manual", "Ручная"),
        }
    }

    fn settings(self) -> Option<(usize, u64)> {
        match self {
            Self::SafeOt => Some((SAFE_OT_CONCURRENCY, SAFE_OT_TIMEOUT_MS)),
            Self::Standard => Some((256, 800)),
            Self::FastIt => Some((512, 400)),
            Self::Manual => None,
        }
    }
}

pub fn current_policy(app: &App) -> Policy {
    let selected = app.workspace.discovery.policy;
    match selected.settings() {
        Some((concurrency, timeout))
            if app.concurrency == concurrency
                && app.timeout_ms == timeout
                && !app.banner_grabbing
                && !app.snmp_probe =>
        {
            selected
        }
        _ => Policy::Manual,
    }
}

pub fn apply_policy(app: &mut App, policy: Policy) {
    if app.is_running() || app.workspace.pending_start.is_some() {
        return;
    }
    if let Some((concurrency, timeout)) = policy.settings() {
        app.concurrency = concurrency;
        app.timeout_ms = timeout;
        app.banner_grabbing = false;
        app.snmp_probe = false;
    }
    app.workspace.discovery.policy = policy;
}

pub fn show_policy(app: &mut App, ui: &mut Ui, lang: Language) {
    let selected = current_policy(app);
    app.workspace.discovery.policy = selected;
    ui.horizontal_wrapped(|ui| {
        for policy in Policy::ALL {
            if ui
                .selectable_label(selected == policy, policy.label(lang))
                .clicked()
            {
                apply_policy(app, policy);
            }
        }
    });
    let explanation = match current_policy(app) {
        Policy::SafeOt => lang.text(
            "Reduced intensity; not a guarantee of OT safety.",
            "Сниженная интенсивность; не гарантия безопасности АСУ ТП.",
        ),
        Policy::Standard => lang.text("Balanced settings.", "Сбалансированные настройки."),
        Policy::FastIt => lang.text(
            "High intensity; confirmation is required.",
            "Высокая интенсивность; требуется подтверждение.",
        ),
        Policy::Manual => lang.text("Custom tuning.", "Ручная настройка."),
    };
    ui.label(RichText::new(explanation).small().weak());
    ui.label(format!(
        "{}: {} · {}: {} ms",
        lang.text("Concurrency", "Параллелизм"),
        app.concurrency,
        lang.text("Timeout", "Тайм-аут"),
        app.timeout_ms
    ));
    ui.label(format!(
        "{}: {} · SNMP: {}",
        lang.text("Banners", "Баннеры"),
        if app.banner_grabbing {
            lang.text("On", "Вкл.")
        } else {
            lang.text("Off", "Выкл.")
        },
        if app.snmp_probe {
            lang.text("On", "Вкл.")
        } else {
            lang.text("Off", "Выкл.")
        },
    ));
}

#[derive(Default)]
pub struct DiscoveryState {
    pub mode: Mode,
    pub policy: Policy,
    by_protocol: bool,
    vendor: String,
    family: String,
    protocol_group: String,
}

impl DiscoveryState {
    pub fn custom() -> Self {
        Self {
            mode: Mode::Custom,
            policy: Policy::Manual,
            ..Self::default()
        }
    }
}

pub fn show_mode(app: &mut App, ui: &mut Ui, lang: Language) {
    ui.horizontal_wrapped(|ui| {
        for (mode, name) in [
            (Mode::General, lang.text("General", "Общий")),
            (Mode::Industrial, lang.text("Industrial", "Промышленный")),
            (Mode::Custom, lang.text("Custom", "Ручной")),
        ] {
            ui.selectable_value(&mut app.workspace.discovery.mode, mode, name);
        }
    });
    ui.label(
        RichText::new(lang.text(
            "Switching modes does not change scan inputs.",
            "Смена режима не изменяет параметры сканирования.",
        ))
        .small()
        .weak(),
    );
}

pub fn show_presets(app: &mut App, ui: &mut Ui, lang: Language) {
    match app.workspace.discovery.mode {
        Mode::General => {
            ui.horizontal_wrapped(|ui| {
                let append =
                    ui.input(|i| i.modifiers.command || i.modifiers.ctrl || i.modifiers.shift);
                for preset in presets::presets_for_protocol(app.protocol) {
                    let active = presets::ports_input_matches(&app.ports_input, preset.ports);
                    let name = match preset.name {
                        "Common" => lang.text("Common", "Основные"),
                        "Top 100" => lang.text("Top 100", "Топ-100"),
                        "Web" => lang.text("Web", "Веб"),
                        name => name,
                    };
                    if ui
                        .add(egui::Button::new(name).selected(active))
                        .on_hover_text(format!(
                            "{}\n{}\nCtrl/Shift: append",
                            preset.description, preset.ports
                        ))
                        .clicked()
                    {
                        app.ports_input =
                            presets::apply_preset(&app.ports_input, preset.ports, append);
                    }
                }
            });
        }
        Mode::Industrial => industrial(app, ui, lang),
        Mode::Custom => {
            ui.label(
                RichText::new(lang.text("Manual port list", "Ручной список портов"))
                    .small()
                    .weak(),
            );
        }
    }
}

fn industrial(app: &mut App, ui: &mut Ui, lang: Language) {
    let Ok(data) = knowledge_service::catalog() else {
        ui.label(lang.text("Catalog unavailable", "Каталог недоступен"));
        return;
    };
    let state = &mut app.workspace.discovery;
    ui.horizontal_wrapped(|ui| {
        ui.selectable_value(
            &mut state.by_protocol,
            false,
            lang.text("Vendor", "Производитель"),
        );
        ui.selectable_value(
            &mut state.by_protocol,
            true,
            lang.text("Protocol", "Протокол"),
        );
    });
    let selection = if state.by_protocol {
        if state.protocol_group.is_empty() {
            state.protocol_group = knowledge_service::PROTOCOL_GROUPS[0].0.to_owned();
        }
        egui::ComboBox::from_id_salt("industrial_protocol")
            .selected_text(&state.protocol_group)
            .width(ui.available_width())
            .show_ui(ui, |ui| {
                for &(name, _) in knowledge_service::PROTOCOL_GROUPS {
                    ui.selectable_value(&mut state.protocol_group, name.to_owned(), name);
                }
            });
        Selection::Protocol(&state.protocol_group)
    } else {
        if state.vendor.is_empty() {
            state.vendor = "Weintek".to_owned();
        }
        let previous = state.vendor.clone();
        egui::ComboBox::from_id_salt("industrial_vendor")
            .selected_text(&state.vendor)
            .width(ui.available_width())
            .show_ui(ui, |ui| {
                for name in knowledge_service::vendors(data) {
                    ui.selectable_value(&mut state.vendor, name.to_owned(), name);
                }
            });
        if previous != state.vendor {
            state.family.clear();
        }
        let all = lang.text("All catalog families", "Все семейства каталога");
        egui::ComboBox::from_id_salt("industrial_family")
            .selected_text(if state.family.is_empty() {
                all
            } else {
                &state.family
            })
            .width(ui.available_width())
            .show_ui(ui, |ui| {
                ui.selectable_value(&mut state.family, String::new(), all);
                for name in knowledge_service::families(data, &state.vendor) {
                    ui.selectable_value(&mut state.family, name.to_owned(), name);
                }
            });
        Selection::Vendor {
            vendor: &state.vendor,
            family: (!state.family.is_empty()).then_some(state.family.as_str()),
        }
    };
    let result = knowledge_service::candidates(selection, app.protocol);
    let candidates = match result {
        Ok(value) => value,
        Err(error) => {
            ui.label(RichText::new(error).color(super::theme::error(ui)));
            return;
        }
    };
    if candidates.ports.is_empty() {
        ui.label(lang.text(
            "No reviewed candidates for this selection/transport.",
            "Нет проверенных портов-кандидатов для выбранного семейства/транспорта.",
        ));
        return;
    }
    let ports = candidates.port_text();
    ui.label(format!(
        "{}: {ports}",
        lang.text("Port candidates", "Порты-кандидаты")
    ));
    ui.label(
        RichText::new(lang.text(
            "Optional services; an open port does not confirm the protocol or model.",
            "Сервисы могут быть отключены; открытый порт не подтверждает протокол или модель.",
        ))
        .small()
        .weak(),
    );
    if app.protocol == ScanProtocol::Udp {
        ui.label(RichText::new(lang.text(
            "Generic UDP probe is not protocol discovery. Silence is inconclusive.",
            "Универсальный UDP-запрос не идентифицирует протокол. Отсутствие ответа ничего не доказывает.",
        )).color(super::theme::warning(ui)).small());
    }
    egui::CollapsingHeader::new(lang.text("Evidence / sources", "Источники и ограничения")).show(
        ui,
        |ui| {
            for entry in candidates.entries {
                ui.push_id(&entry.id, |ui| {
                    ui.label(format!(
                        "{} · {} · {}",
                        entry.family, entry.purpose, entry.ports
                    ));
                    ui.label(RichText::new(&entry.notes).small().weak());
                    ui.hyperlink_to(lang.text("Source", "Источник"), &entry.source);
                });
            }
        },
    );
    ui.horizontal_wrapped(|ui| {
        if ui
            .button(lang.text("Replace ports", "Заменить порты"))
            .clicked()
        {
            app.ports_input = ports.clone();
        }
        let can_append = crate::scanner::targets::parse_ports(&app.ports_input).is_ok()
            || app.ports_input.trim().is_empty();
        if ui
            .add_enabled(
                can_append,
                egui::Button::new(lang.text("Append", "Добавить")),
            )
            .clicked()
        {
            app.ports_input = presets::apply_preset(&app.ports_input, &ports, true);
        }
    });
}

pub fn show_scope(
    app: &mut App,
    preview: &Result<ScopePreview, String>,
    ui: &mut Ui,
    lang: Language,
) {
    super::components::section_heading(ui, lang.text("Scan scope", "Область сканирования"));
    if app.is_running() {
        ui.label(lang.text(
            "Active scan — actual counters below",
            "Активное сканирование — фактические счётчики ниже",
        ));
        return;
    }
    match preview {
        Ok(scope) => {
            egui::Grid::new("discovery_scope")
                .num_columns(2)
                .show(ui, |ui| {
                    for (name, count) in [
                        (lang.text("Targets", "Цели"), scope.targets),
                        (lang.text("Hostnames", "Имена узлов"), scope.hostnames),
                        (lang.text("Excluded IPs", "Исключённые IP"), scope.excluded),
                        (lang.text("Ports", "Порты"), scope.ports),
                        (lang.text("Planned probes", "План проверок"), scope.probes),
                    ] {
                        super::components::metric_row(ui, name, count, false);
                    }
                });
            if let Some(plan) = app.scan_impact() {
                ui.label(format!(
                    "{}: {}",
                    lang.text("Timeout estimate", "Оценка по тайм-аутам"),
                    super::toolbar::estimate_label(plan, lang)
                ));
                ui.label(RichText::new(super::toolbar::estimate_note(lang)).small());
            }
            if scope.hostnames > 0 {
                ui.label(lang.text(
                    "DNS resolution may change the final scope.",
                    "DNS-разрешение может изменить итоговый объём.",
                ));
            }
        }
        Err(error) => {
            ui.label(RichText::new(error).color(super::theme::error(ui)));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn policy_presets_preserve_scope_and_manual_edits() {
        let mut app = App::default_state();
        assert_eq!(current_policy(&app), Policy::SafeOt);
        assert_eq!((app.concurrency, app.timeout_ms), (32, 1500));
        assert!(!app.banner_grabbing && !app.snmp_probe);
        app.targets_input = "192.0.2.1-192.0.2.3".to_owned();
        app.exclusions_input = "192.0.2.2".to_owned();
        app.ports_input = "161,502".to_owned();
        app.bind_addr_input = "127.0.0.1".to_owned();
        app.protocol = ScanProtocol::Udp;
        app.workspace.discovery.mode = Mode::Industrial;
        let scope = app.refresh_input_preview().unwrap();
        for (policy, concurrency, timeout) in [
            (Policy::SafeOt, 32, 1500),
            (Policy::Standard, 256, 800),
            (Policy::FastIt, 512, 400),
        ] {
            app.banner_grabbing = true;
            app.snmp_probe = true;
            apply_policy(&mut app, policy);
            assert_eq!(current_policy(&app), policy);
            assert_eq!((app.concurrency, app.timeout_ms), (concurrency, timeout));
            assert!(!app.banner_grabbing && !app.snmp_probe);
            assert_eq!(app.refresh_input_preview().unwrap(), scope);
            assert_eq!(app.targets_input, "192.0.2.1-192.0.2.3");
            assert_eq!(app.exclusions_input, "192.0.2.2");
            assert_eq!(app.ports_input, "161,502");
            assert_eq!(app.bind_addr_input, "127.0.0.1");
            assert_eq!(app.protocol, ScanProtocol::Udp);
            assert_eq!(app.workspace.discovery.mode, Mode::Industrial);
            assert!(!app.is_running());
        }
        app.snmp_probe = true;
        assert_eq!(current_policy(&app), Policy::Manual);
        apply_policy(&mut app, Policy::Manual);
        assert_eq!((app.concurrency, app.timeout_ms), (512, 400));
        assert!(app.snmp_probe);
    }

    #[test]
    fn scope_preview_remains_single_source_of_truth() {
        let mut app = App::default_state();
        app.targets_input = "192.0.2.1-192.0.2.3".to_owned();
        app.exclusions_input = "192.0.2.2".to_owned();
        app.ports_input = "102,502".to_owned();
        let scope = app.refresh_input_preview().unwrap();
        assert_eq!(scope.targets, 2);
        assert_eq!(scope.excluded, 1);
        assert_eq!(scope.probes, 4);
        app.concurrency = 3;
        app.timeout_ms = 500;
        assert_eq!(app.scan_impact().unwrap().estimate_ms(), 1000);
        assert!(app.can_start_scan());
        app.workspace.discovery.mode = Mode::Industrial;
        assert_eq!(app.refresh_input_preview().unwrap(), scope);
        app.exclusions_input = "192.0.2.1-192.0.2.3".to_owned();
        assert!(app.refresh_input_preview().is_err());
        assert!(!app.can_start_scan());
    }

    #[test]
    fn render_all_discovery_modes_without_mutating_inputs() {
        let mut app = App::default_state();
        let original = app.ports_input.clone();
        for mode in [Mode::General, Mode::Industrial, Mode::Custom] {
            app.workspace.discovery.mode = mode;
            let ctx = egui::Context::default();
            let mut output = ctx.run_ui(egui::RawInput::default(), |ui| {
                show_mode(&mut app, ui, Language::Russian);
                show_presets(&mut app, ui, Language::Russian);
            });
            output.textures_delta.clear();
            assert_eq!(app.ports_input, original);
        }
    }
}
