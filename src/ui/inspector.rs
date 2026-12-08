//! Read-only inspector of retained observations; selection remains session-scoped.
use std::net::IpAddr;

use egui::{RichText, Ui};

use crate::app::{App, ResultRow};
use crate::host_info::{HostInfo, PtrStatus};
use crate::results::store::HostObservations;
use crate::scanner::{PortState, ScanProtocol};

use super::components::{self, Tone};
use super::preferences::Language;

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq, Hash)]
pub enum Tab {
    #[default]
    Overview,
    Ports,
    Evidence,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum EvidenceState {
    Observed,
    Reference,
    NotFound,
    NotObserved,
    Disabled,
    Pending,
    Overdue,
    Error,
    Ambiguous,
}

impl EvidenceState {
    fn presentation(self, lang: Language) -> (&'static str, Tone) {
        match self {
            Self::Observed => (lang.text("Observed", "Получено"), Tone::Success),
            Self::Reference => (lang.text("Reference", "Справочник"), Tone::Neutral),
            Self::NotFound => (lang.text("Not found", "Не найдено"), Tone::Neutral),
            Self::NotObserved => (lang.text("Not observed", "Нет наблюдения"), Tone::Neutral),
            Self::Disabled => (lang.text("Disabled", "Отключено"), Tone::Neutral),
            Self::Pending => (lang.text("Pending", "Ожидание"), Tone::Accent),
            Self::Overdue => (
                lang.text("Overdue (soft)", "Долго (мягкий порог)"),
                Tone::Warning,
            ),
            Self::Error => (lang.text("Error", "Ошибка"), Tone::Danger),
            Self::Ambiguous => (lang.text("Ambiguous", "Неоднозначно"), Tone::Warning),
        }
    }
}

fn ptr_state(
    info: Option<&HostInfo>,
    enabled: Option<bool>,
    pending: bool,
    overdue: bool,
) -> EvidenceState {
    if let Some(info) = info {
        return match info.ptr_status {
            PtrStatus::Resolved => EvidenceState::Observed,
            PtrStatus::NoName => EvidenceState::NotFound,
            PtrStatus::Failed(_) => EvidenceState::Error,
            PtrStatus::Disabled => EvidenceState::Disabled,
        };
    }
    if enabled == Some(false) {
        EvidenceState::Disabled
    } else if overdue && enabled == Some(true) {
        EvidenceState::Overdue
    } else if pending && enabled == Some(true) {
        EvidenceState::Pending
    } else {
        EvidenceState::NotObserved
    }
}

fn neighbor_state(info: Option<&HostInfo>, enabled: Option<bool>, pending: bool) -> EvidenceState {
    if let Some(info) = info {
        if info.neighbor_ambiguous {
            return EvidenceState::Ambiguous;
        }
        if info.neighbor_error.is_some() {
            return EvidenceState::Error;
        }
        if info.mac.is_some() {
            return EvidenceState::Observed;
        }
    }
    if enabled == Some(false) {
        EvidenceState::Disabled
    } else if pending && enabled == Some(true) {
        EvidenceState::Pending
    } else if info.is_some() && enabled == Some(true) {
        EvidenceState::NotFound
    } else {
        EvidenceState::NotObserved
    }
}

fn oui_state(info: Option<&HostInfo>) -> EvidenceState {
    if let Some(info) = info {
        if info.neighbor_ambiguous {
            return EvidenceState::Ambiguous;
        }
        if info.vendor.is_some() {
            return EvidenceState::Reference;
        }
        if info.mac.is_some() {
            return EvidenceState::NotFound;
        }
    }
    EvidenceState::NotObserved
}

fn state_label(ui: &mut Ui, state: EvidenceState, lang: Language) {
    let (label, tone) = state.presentation(lang);
    ui.label(components::semantic_text(ui, label, tone).small());
}

fn service_evidence(row: &ResultRow, lang: Language) -> &'static str {
    if row.raw.state == PortState::OpenFiltered {
        lang.text(
            "No UDP response; port-based name",
            "Нет ответа UDP; имя по порту",
        )
    } else if row.raw.protocol == ScanProtocol::Udp {
        // Datagram reception establishes a response, not validated SNMP or
        // another application protocol, even when the scanner flag is set.
        lang.text(
            "UDP response; protocol not validated",
            "Ответ UDP; протокол не подтверждён",
        )
    } else if row.raw.service_verified {
        lang.text(
            "Service evidence from scanner",
            "Признак сервиса от сканера",
        )
    } else {
        lang.text("Port dictionary", "Справочник портов")
    }
}

enum Action {
    Select(usize),
    Copy(String),
}

fn value_field(
    ui: &mut Ui,
    title: &str,
    value: Option<&str>,
    copy: bool,
    lang: Language,
    action: &mut Option<Action>,
) {
    ui.horizontal_wrapped(|ui| {
        ui.label(RichText::new(title).small().weak());
        if copy
            && let Some(value) = value
            && ui.small_button(lang.text("Copy", "Коп.")).clicked()
        {
            *action = Some(Action::Copy(value.to_owned()));
        }
    });
    ui.label(value.unwrap_or(lang.text("Not observed", "Нет наблюдения")));
}

fn overview(
    app: &App,
    ip: IpAddr,
    host: &HostObservations,
    ui: &mut Ui,
    lang: Language,
    action: &mut Option<Action>,
) {
    let info = app.host_info().get(&ip);
    let ip_text = ip.to_string();
    value_field(
        ui,
        if ip.is_ipv4() { "IPv4" } else { "IPv6" },
        Some(&ip_text),
        true,
        lang,
        action,
    );
    value_field(
        ui,
        lang.text("Hostname (PTR)", "Имя узла (PTR)"),
        info.and_then(|i| i.hostname.as_deref()),
        true,
        lang,
        action,
    );
    value_field(
        ui,
        lang.text("MAC (neighbor cache)", "MAC (кэш соседей)"),
        info.and_then(|i| i.mac.as_deref()),
        true,
        lang,
        action,
    );
    value_field(
        ui,
        lang.text("OUI owner", "Владелец OUI"),
        info.and_then(|i| i.vendor.as_deref()),
        false,
        lang,
        action,
    );
    if let Some(info) = info {
        if info.neighbor_ambiguous {
            state_label(ui, EvidenceState::Ambiguous, lang);
        }
        for record in &info.neighbor_interfaces {
            ui.label(RichText::new(record).small());
        }
    }
    ui.separator();
    ui.label(RichText::new(lang.text("Retained observations", "Сохранённые наблюдения")).strong());
    ui.label(components::semantic_text(
        ui,
        format!("Open: {}", host.open),
        Tone::Success,
    ));
    ui.label(components::semantic_text(
        ui,
        format!("Open|Filtered: {}", host.open_filtered),
        Tone::Warning,
    ));
    ui.label(format!(
        "{}: {}",
        lang.text("Min. RTT", "Мин. RTT"),
        host.min_rtt.map_or_else(
            || "—".to_owned(),
            |rtt| format!("{:.2} ms", rtt.as_secs_f64() * 1000.0)
        )
    ));
    if app.results().dropped() > 0 {
        ui.label(
            RichText::new(lang.text(
                "Storage limit reached; summary covers retained observations only.",
                "Достигнут лимит хранения; сводка только по сохранённым наблюдениям.",
            ))
            .small()
            .weak(),
        );
    }
    ui.label(
        RichText::new(lang.text(
            "IP, MAC and OUI do not prove a physical device model.",
            "IP, MAC и OUI не подтверждают модель физического устройства.",
        ))
        .small()
        .weak(),
    );
}

fn endpoint_details(row: &ResultRow, ui: &mut Ui, lang: Language, action: &mut Option<Action>) {
    ui.label(
        RichText::new(format!(
            "{}/{} · {}",
            row.port_text, row.protocol_text, row.state_text
        ))
        .strong(),
    );
    value_field(
        ui,
        lang.text("Service", "Сервис"),
        Some(&row.raw.service),
        true,
        lang,
        action,
    );
    ui.label(service_evidence(row, lang));
    ui.label(format!("RTT: {}", row.latency_text));
    value_field(
        ui,
        lang.text("Banner", "Баннер"),
        row.raw.banner.as_deref(),
        false,
        lang,
        action,
    );
}

fn evidence(
    app: &App,
    ip: IpAddr,
    host: &HostObservations,
    ui: &mut Ui,
    lang: Language,
    action: &mut Option<Action>,
) {
    let info = app.host_info().get(&ip);
    let flags = app
        .active_scan_context
        .as_ref()
        .map(|context| context.enrichment_enabled());
    let (pending, overdue) = app.host_enrichment_pending(ip);
    ui.label(RichText::new(lang.text("Endpoint observations", "Наблюдения портов")).strong());
    if host.open > 0 {
        ui.label(lang.text(
            "Open: TCP connect or UDP reply",
            "Open: TCP-соединение или ответ UDP",
        ));
    }
    if host.open_filtered > 0 {
        ui.label(lang.text(
            "Open|Filtered: no UDP reply, no measured RTT",
            "Open|Filtered: нет ответа UDP, RTT не измерен",
        ));
    }
    ui.separator();
    ui.label(RichText::new("DNS PTR").strong());
    state_label(
        ui,
        ptr_state(info, flags.map(|f| f.0), pending, overdue),
        lang,
    );
    if let Some(info) = info {
        if let Some(duration) = info.ptr_duration_ms {
            ui.label(format!("{} ms", duration));
        }
        if let PtrStatus::Failed(error) = &info.ptr_status {
            ui.label(error);
        }
    }
    ui.label(
        RichText::new(lang.text(
            "Name returned by OS resolver, not device identity.",
            "Имя от системного resolver, не идентичность устройства.",
        ))
        .small()
        .weak(),
    );
    ui.separator();
    ui.label(RichText::new("ARP/NDP Cache").strong());
    state_label(ui, neighbor_state(info, flags.map(|f| f.1), pending), lang);
    if let Some(info) = info {
        if let Some(error) = &info.neighbor_error {
            ui.label(error);
        }
        for record in &info.neighbor_interfaces {
            ui.label(record);
        }
    }
    ui.label(
        RichText::new(lang.text(
            "OS cache record, not a fresh link-layer probe.",
            "Запись кэша ОС, не свежая L2-проба.",
        ))
        .small()
        .weak(),
    );
    ui.separator();
    ui.label(RichText::new("IEEE OUI").strong());
    state_label(ui, oui_state(info), lang);
    if let Some(info) = info {
        if let Some(oui) = &info.oui {
            ui.label(oui);
        }
        if let Some(vendor) = &info.vendor {
            ui.label(vendor);
        }
    }
    ui.label(
        RichText::new(lang.text(
            "Registry owner, not the manufacturer of a finished device.",
            "Владелец диапазона, не производитель готового устройства.",
        ))
        .small()
        .weak(),
    );
    ui.separator();
    ui.label(RichText::new(lang.text("Selected observation", "Выбранное наблюдение")).strong());
    if let Some(index) = app.selected_endpoint_index() {
        endpoint_details(app.row(index), ui, lang, action);
    } else {
        ui.label(lang.text(
            "Select a port for service evidence and banner.",
            "Выберите порт для просмотра признаков сервиса и баннера.",
        ));
    }
}

fn ports(
    app: &App,
    host: &HostObservations,
    ui: &mut Ui,
    lang: Language,
    height: f32,
    id: (IpAddr, Tab),
    action: &mut Option<Action>,
) {
    let selected = app.selected_endpoint_index();
    let row_height = super::tokens::current(ui).row_height;
    let initial_height = ui.available_height();
    if let Some(index) = selected {
        egui::CollapsingHeader::new(
            lang.text("Selected observation details", "Данные выбранного порта"),
        )
        .id_salt(("inspector_port_details", id.0))
        .default_open(false)
        .show(ui, |ui| {
            egui::ScrollArea::vertical()
                .id_salt(("inspector_details_scroll", id.0))
                .max_height((height * 0.45).min(140.0))
                .show(ui, |ui| {
                    endpoint_details(app.row(index), ui, lang, action);
                });
        });
    }
    let height = (height - (initial_height - ui.available_height()).max(0.0)).max(0.0);
    egui::ScrollArea::vertical()
        .id_salt(id)
        .max_height(height)
        .show_rows(
            ui,
            row_height,
            host.indices.len(),
            |ui, range| {
                for pos in range {
                    let index = host.indices[pos];
                    let row = app.row(index);
                    ui.horizontal(|ui| {
                        let response = ui.selectable_label(
                            selected == Some(index),
                            format!("{}/{}", row.port_text, row.protocol_text),
                        );
                        if response.clicked() {
                            *action = Some(Action::Select(index));
                        }
                        let tooltip = format!(
                            "{} · {} · {}\n{}\n{}: {}",
                            row.state_text,
                            row.raw.service,
                            row.latency_text,
                            service_evidence(row, lang),
                            lang.text("Banner", "Баннер"),
                            row.raw.banner.as_deref().unwrap_or("—")
                        );
                        response.on_hover_text(tooltip.as_str()).context_menu(|ui| {
                            if ui
                                .button(lang.text("Copy service", "Копировать сервис"))
                                .clicked()
                            {
                                *action = Some(Action::Copy(row.raw.service.clone()));
                                ui.close();
                            }
                        });
                        let tone = if row.raw.state == PortState::Open {
                            Tone::Success
                        } else {
                            Tone::Warning
                        };
                        ui.add(
                            egui::Label::new(components::semantic_text(
                                ui,
                                format!(
                                    "{} · {} · {}",
                                    row.state_text, row.raw.service, row.latency_text
                                ),
                                tone,
                            ))
                            .truncate(),
                        )
                        .on_hover_text(tooltip);
                    });
                }
            },
        );
}

pub fn show(app: &mut App, ui: &mut Ui, lang: Language, max_height: f32) {
    let Some(ip) = app.selected_host() else {
        return;
    };
    let initial_height = ui.available_height();
    ui.label(
        RichText::new(format!(
            "{} · {}",
            lang.text("Host inspector", "Карточка узла"),
            ip
        ))
        .strong(),
    );
    ui.horizontal_wrapped(|ui| {
        for (tab, label) in [
            (Tab::Overview, lang.text("Overview", "Обзор")),
            (Tab::Ports, lang.text("Ports", "Порты")),
            (Tab::Evidence, lang.text("Evidence", "Источники")),
        ] {
            ui.selectable_value(&mut app.workspace.inspector_tab, tab, label);
        }
    });
    let tab = app.workspace.inspector_tab;
    let used = (initial_height - ui.available_height()).max(0.0);
    let height = (max_height - used).max(0.0);
    let Some(host) = app.results().host_observations(ip) else {
        return;
    };
    let mut action = None;
    if tab == Tab::Ports {
        ports(app, host, ui, lang, height, (ip, tab), &mut action);
    } else {
        egui::ScrollArea::vertical()
            .id_salt((ip, tab))
            .max_height(height)
            .show(ui, |ui| match tab {
                Tab::Overview => overview(app, ip, host, ui, lang, &mut action),
                Tab::Evidence => evidence(app, ip, host, ui, lang, &mut action),
                Tab::Ports => unreachable!(),
            });
    }
    match action {
        Some(Action::Select(index)) => app.select_endpoint(index),
        Some(Action::Copy(value)) => app.copy_text_with_toast(
            ui.ctx(),
            value,
            lang.text("Copied", "Скопировано").to_owned(),
        ),
        None => {}
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn explicit_evidence_never_infers_absence_from_missing_data() {
        assert_eq!(
            ptr_state(None, Some(false), false, false),
            EvidenceState::Disabled
        );
        assert_eq!(
            ptr_state(None, Some(true), true, false),
            EvidenceState::Pending
        );
        assert_eq!(
            ptr_state(None, Some(true), true, true),
            EvidenceState::Overdue
        );
        assert_eq!(
            ptr_state(None, Some(true), false, false),
            EvidenceState::NotObserved
        );
        assert_eq!(
            neighbor_state(None, Some(true), false),
            EvidenceState::NotObserved
        );
        let info = HostInfo {
            ptr_status: PtrStatus::NoName,
            neighbor_ambiguous: true,
            ..Default::default()
        };
        assert_eq!(
            ptr_state(Some(&info), Some(true), false, false),
            EvidenceState::NotFound
        );
        assert_eq!(
            neighbor_state(Some(&info), Some(true), false),
            EvidenceState::Ambiguous
        );
        assert_eq!(oui_state(Some(&info)), EvidenceState::Ambiguous);
        let info = HostInfo {
            ptr_status: PtrStatus::Failed("timeout".to_owned()),
            neighbor_error: Some("cache error".to_owned()),
            ..Default::default()
        };
        assert_eq!(
            ptr_state(Some(&info), Some(true), false, false),
            EvidenceState::Error
        );
        assert_eq!(
            neighbor_state(Some(&info), Some(true), false),
            EvidenceState::Error
        );
    }

    #[test]
    fn inspector_tabs_render_and_preserve_session_selection() {
        let mut app = App::default_state();
        let ip = "192.0.2.5".parse().unwrap();
        app.push_result(crate::scanner::ScanResult::new(
            ip,
            80,
            "http",
            std::time::Duration::from_millis(2),
        ));
        app.push_result(crate::scanner::ScanResult::new(
            ip,
            502,
            "modbus",
            std::time::Duration::from_millis(3),
        ));
        app.select_endpoint(0);
        app.projection.settings.results_filter = "no-match".to_owned();
        app.ensure_results_view();
        assert!(app.visible_indices().is_empty());
        for tab in [Tab::Overview, Tab::Ports, Tab::Evidence] {
            for lang in [Language::English, Language::Russian] {
                for theme in [
                    super::super::theme::Theme::Light,
                    super::super::theme::Theme::Dark,
                ] {
                    for density in [super::super::tokens::Density::Standard, super::super::tokens::Density::Compact] {
                    app.workspace.inspector_tab = tab;
                    let ctx = egui::Context::default();
                    super::super::theme::apply_appearance(
                        &ctx,
                        super::super::theme::Appearance {
                            theme,
                            density,
                            ..Default::default()
                        },
                    );
                    let input = egui::RawInput {
                        screen_rect: Some(egui::Rect::from_min_size(
                            egui::Pos2::ZERO,
                            egui::vec2(280.0, 560.0),
                        )),
                        ..Default::default()
                    };
                    let mut out = ctx.run_ui(input, |ui| show(&mut app, ui, lang, 160.0));
                    out.textures_delta.clear();
                    assert!(!out.shapes.is_empty());
                    assert_eq!(app.selected_endpoint_index(), Some(0));
                    assert_eq!(app.results().host_observations(ip).unwrap().indices, [0, 1]);
                    }
                }
            }
        }
        app.push_result(crate::scanner::ScanResult::new(
            ip,
            443,
            "https",
            std::time::Duration::from_millis(1),
        ));
        assert_eq!(
            app.results().host_observations(ip).unwrap().indices,
            [0, 1, 2]
        );
        assert_eq!(app.selected_endpoint_index(), Some(0));
        app.clear_results();
        assert_eq!(app.selected_host(), None);
        assert_eq!(app.workspace.inspector_tab, Tab::Overview);
        assert!(app.results().host_observations(ip).is_none());
    }
}
