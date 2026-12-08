//! Global toolbar: commands and scan context are available in every route.
use super::commands::{self, AppCommand};
use super::{
    components,
    impact::{HighReason, ImpactInput, ImpactLevel},
    preferences::Language,
};
use crate::app::{App, StatusLevel};
use crate::scanner::ScanProtocol;
use egui::{RichText, Ui};

/// Capture the inputs used by a successfully spawned scan, not later draft edits.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ScanContext {
    targets: String,
    ports: String,
    bind: String,
    exclusions: String,
    protocol: ScanProtocol,
    snmp_probe: bool,
    pub plan: Option<ImpactInput>,
    resolve_ptr: bool,
    read_neighbor_cache: bool,
    ptr_soft_deadline_ms: u64,
}

impl ScanContext {
    pub fn enrichment_enabled(&self) -> (bool, bool) {
        (self.resolve_ptr, self.read_neighbor_cache)
    }

    pub fn from_app(app: &mut App) -> Self {
        let plan = app.scan_impact();
        Self {
            targets: app.targets_input.clone(),
            ports: app.ports_input.clone(),
            bind: app.bind_addr_input.clone(),
            exclusions: app.exclusions_input.clone(),
            protocol: app.protocol,
            snmp_probe: app.snmp_probe,
            plan,
            resolve_ptr: app.resolve_ptr,
            read_neighbor_cache: app.read_neighbor_cache,
            ptr_soft_deadline_ms: app.ptr_soft_deadline_ms,
        }
    }
}

fn summary(value: &str, limit: usize) -> String {
    let mut chars = value.chars();
    let mut text: String = chars.by_ref().take(limit).collect();
    if chars.next().is_some() {
        text.push('…');
    }
    text
}

fn field(ui: &mut Ui, label: &str, value: &str, fallback: &str, limit: usize) {
    let value = if value.trim().is_empty() {
        fallback
    } else {
        value
    };
    ui.label(RichText::new(format!("{label}: {}", summary(value, limit))).small())
        .on_hover_text(value);
}

fn menu_action(ui: &mut Ui, app: &mut App, label: &str, action: AppCommand) {
    let enabled = commands::available(app, action);
    if ui.add_enabled(enabled, egui::Button::new(label)).clicked() {
        commands::execute(app, ui.ctx(), action);
        ui.close();
    }
}

fn controls(app: &mut App, ui: &mut Ui, lang: Language) {
    ui.horizontal_wrapped(|ui| {
        ui.label(RichText::new("IP_PORT").strong());
        ui.separator();
        let can_start = commands::available(app, AppCommand::StartScan);
        let start = components::primary_button(ui, lang.text("Start", "Пуск"));
        let hint = match app.refresh_input_preview() {
            Ok(_) => format!("{}+Enter", crate::ui::cmd_key_name()),
            Err(error) => error.to_owned(),
        };
        if ui
            .add_enabled(can_start, start)
            .on_hover_text(hint)
            .clicked()
        {
            commands::execute(app, ui.ctx(), AppCommand::StartScan);
        }

        let stopping = app.is_stopping();
        let can_stop = commands::available(app, AppCommand::StopScan);
        let stop = components::danger_button(
            ui,
            if stopping {
                lang.text("Stopping…", "Остановка…")
            } else {
                lang.text("Stop", "Стоп")
            },
            can_stop,
        );
        if ui
            .add_enabled(can_stop, stop)
            .on_hover_text("Esc")
            .clicked()
        {
            commands::execute(app, ui.ctx(), AppCommand::StopScan);
        }
        ui.separator();

        let cmd = crate::ui::cmd_key_name();
        ui.add_enabled_ui(!app.is_running(), |ui| {
            ui.menu_button(lang.text("Profile", "Профиль"), |ui| {
                menu_action(
                    ui,
                    app,
                    &format!("{} ({cmd}+O)", lang.text("Load", "Загрузить")),
                    AppCommand::LoadProfile,
                );
                menu_action(
                    ui,
                    app,
                    &format!("{} ({cmd}+S)", lang.text("Save", "Сохранить")),
                    AppCommand::SaveProfile,
                );
            });
        });
        let can_export = commands::available(app, AppCommand::ExportCsv);
        ui.add_enabled_ui(can_export, |ui| {
            ui.menu_button(lang.text("Export", "Экспорт"), |ui| {
                menu_action(ui, app, &format!("CSV ({cmd}+E)"), AppCommand::ExportCsv);
                menu_action(
                    ui,
                    app,
                    &format!("JSON ({cmd}+Shift+E)"),
                    AppCommand::ExportJson,
                );
                menu_action(ui, app, "HTML", AppCommand::ExportHtml);
            })
            .response
            .on_hover_text(lang.text(
                "Export all stored results, ignoring filters",
                "Экспорт всех сохранённых результатов, без учёта фильтров",
            ));
        });
        if app.is_exporting() {
            ui.spinner();
        }
    });
}

fn context(app: &App, ui: &mut Ui, lang: Language) {
    let running = app.is_running();
    // Mock scan handles used by headless tests have no real start snapshot.
    let (targets, ports, bind, exclusions, protocol) =
        if let Some(active) = app.active_scan_context.as_ref().filter(|_| running) {
            (
                &active.targets,
                &active.ports,
                &active.bind,
                &active.exclusions,
                active.protocol,
            )
        } else {
            (
                &app.targets_input,
                &app.ports_input,
                &app.bind_addr_input,
                &app.exclusions_input,
                app.protocol,
            )
        };
    ui.horizontal_wrapped(|ui| {
        ui.label(
            RichText::new(if running {
                lang.text("Active scan", "Активное сканирование")
            } else {
                lang.text("Next scan", "Следующее сканирование")
            })
            .strong()
            .small(),
        );
        field(
            ui,
            lang.text("Bind IP", "Локальный IP"),
            bind,
            lang.text("Automatic", "Авто"),
            28,
        );
        field(ui, lang.text("Targets", "Цели"), targets, "—", 42);
        field(ui, lang.text("Ports", "Порты"), ports, "—", 30);
        field(
            ui,
            lang.text("Exclusions", "Исключения"),
            exclusions,
            "—",
            18,
        );
        ui.label(
            RichText::new(match protocol {
                ScanProtocol::Tcp => "TCP",
                ScanProtocol::Udp => "UDP",
            })
            .small(),
        );
    });
    if running {
        let (label, level) = if app.is_stopping() {
            (lang.text("Stopping…", "Остановка…"), StatusLevel::Stopping)
        } else {
            (lang.text("Scanning", "Сканирование"), StatusLevel::Running)
        };
        ui.horizontal_wrapped(|ui| {
            ui.label(components::status_text(ui, label, level));
            ui.add(
                egui::ProgressBar::new(app.progress_fraction())
                    .desired_width(120.0)
                    .show_percentage(),
            );
            ui.label(RichText::new(app.progress_text()).small());
        });
    } else if app.total_probes > 0 {
        ui.label(
            RichText::new(format!(
                "{}: {}/{}",
                lang.text("Last scan probes", "Последнее сканирование: проверок"),
                app.done_probes,
                app.total_probes
            ))
            .small()
            .weak(),
        );
    }
}

fn level_label(level: ImpactLevel, lang: Language) -> (&'static str, components::Tone) {
    match level {
        ImpactLevel::Low => (lang.text("Low", "Низкий"), components::Tone::Success),
        ImpactLevel::Medium => (lang.text("Medium", "Средний"), components::Tone::Warning),
        ImpactLevel::High => (lang.text("High", "Высокий"), components::Tone::Danger),
    }
}

fn reason_label(reason: HighReason, lang: Language) -> &'static str {
    match reason {
        HighReason::Concurrency => lang.text("Concurrency exceeds 256", "Конкурентность выше 256"),
        HighReason::Snmp => lang.text(
            "UDP/161 uses an SNMP probe",
            "UDP/161 использует SNMP-пробу",
        ),
        HighReason::WideIpv4 => lang.text("Original IPv4 /16 target", "Исходная цель IPv4 /16"),
        HighReason::ProbeCount => lang.text(
            "More than 10,000 planned probes",
            "Более 10 000 плановых проверок",
        ),
    }
}

pub fn estimate_label(plan: ImpactInput, lang: Language) -> String {
    let seconds = plan.estimate_ms() as f64 / 1000.0;
    let (value, unit) = if seconds >= 3600.0 {
        (seconds / 3600.0, lang.text("h", "ч"))
    } else if seconds >= 60.0 {
        (seconds / 60.0, lang.text("min", "мин"))
    } else {
        (seconds, lang.text("s", "с"))
    };
    format!("~{value:.1} {unit}")
}

pub fn estimate_note(lang: Language) -> &'static str {
    lang.text(
        "Timeout-based worst-case estimate, not a hard bound. Excludes DNS, socket writes and scheduling overhead.",
        "Оценка худшего случая по тайм-аутам, не гарантия. Без DNS, записи в сокет и накладных расходов.",
    )
}

fn show_plan_details(ui: &mut Ui, lang: Language, plan: ImpactInput) {
    ui.label(format!(
        "{}: {} · {}: {} · {}: {}",
        lang.text("Excluded IPs", "Исключено IP"),
        plan.scope.excluded,
        lang.text("Hostnames", "Имена узлов"),
        plan.scope.hostnames,
        lang.text("Concurrency", "Конкурентность"),
        plan.concurrency
    ));
    ui.label(format!(
        "{}: {} {} · {}: {}",
        lang.text("Probe timeout", "Тайм-аут проверки"),
        plan.timeout_ms,
        lang.text("ms", "мс"),
        lang.text("TCP banner", "TCP-баннер"),
        if plan.protocol == ScanProtocol::Tcp && plan.banner_grabbing {
            format!("{} {}", plan.banner_timeout_ms, lang.text("ms", "мс"))
        } else {
            lang.text("Off", "Выкл.").to_owned()
        }
    ));
    ui.label(estimate_note(lang));
    if plan.scope.hostnames > 0 {
        ui.label(lang.text(
            "DNS resolution may change the final scope and impact.",
            "DNS-разрешение может изменить итоговый объём и воздействие.",
        ));
    }
    for reason in plan.high_reasons() {
        ui.label(reason_label(reason, lang));
    }
    ui.label(lang.text(
        "Impact level is not a guarantee of OT network safety.",
        "Уровень воздействия не гарантирует безопасность сети АСУ ТП.",
    ));
}

fn show_scope_summary(ui: &mut Ui, lang: Language, plan: Option<ImpactInput>) {
    let Some(plan) = plan else {
        egui::CollapsingHeader::new(lang.text(
            "Hosts — · Ports — · Probes — · Time — · Impact —",
            "Узлы — · Порты — · Проверки — · Время — · Воздействие —",
        ))
        .id_salt("toolbar_scope_summary")
        .show(ui, |ui| {
            ui.label(lang.text("No valid planned scope", "Нет корректной плановой области"));
        });
        return;
    };
    let (level, tone) = level_label(plan.level(), lang);
    let summary = format!(
        "{} {} · {} {} · {} {} · {}{}",
        plan.scope.targets,
        lang.text("hosts", "узл."),
        plan.scope.ports,
        lang.text("ports", "порт."),
        plan.scope.probes,
        lang.text("probes", "пров."),
        estimate_label(plan, lang),
        if plan.scope.hostnames > 0 {
            " · DNS?"
        } else {
            ""
        }
    );
    ui.horizontal_top(|ui| {
        // Semantic text is on the panel, not a hover-tinted button background.
        ui.label(
            components::semantic_text(
                ui,
                format!("{}: {level}", lang.text("Impact", "Воздействие")),
                tone,
            )
            .small(),
        );
        egui::CollapsingHeader::new(RichText::new(summary).small())
            .id_salt("toolbar_scope_summary")
            .show(ui, |ui| show_plan_details(ui, lang, plan));
    });
}

pub fn show_confirmation(app: &mut App, ctx: &egui::Context) {
    let Some(plan) = app
        .workspace
        .pending_start
        .as_ref()
        .and_then(|context| context.plan)
    else {
        return;
    };
    let lang = app.workspace.language;
    let modal = egui::Modal::new(egui::Id::unique("scan_impact_confirmation"));
    let response = modal.show(ctx, |ui| {
        ui.set_max_width(420.0);
        ui.heading(lang.text(
            "Confirm high-impact scan",
            "Подтвердить высокое воздействие",
        ));
        ui.label(format!(
            "{}: {} × {} = {}",
            lang.text("Planned probes", "План проверок"),
            plan.scope.targets,
            plan.scope.ports,
            plan.scope.probes
        ));
        show_plan_details(ui, lang, plan);
        ui.horizontal(|ui| {
            let cancel = ui.button(lang.text("Cancel", "Отмена")).clicked();
            let confirm =
                components::danger_button(ui, lang.text("Start scan", "Начать сканирование"), true);
            (cancel, ui.add(confirm).clicked())
        })
        .inner
    });
    if response.inner.0 || response.should_close() {
        app.workspace.pending_start = None;
    } else if response.inner.1 {
        commands::confirm_start(app);
    }
}

pub fn show(app: &mut App, ui: &mut Ui) {
    let lang = app.workspace.language;
    egui::Panel::top("workspace_header")
        .resizable(false)
        .show(ui, |ui| {
            ui.spacing_mut().item_spacing.y = super::tokens::current(ui).toolbar_gap;
            controls(app, ui, lang);
            let plan = if app.is_running() {
                app.active_scan_context
                    .as_ref()
                    .and_then(|context| context.plan)
            } else {
                app.scan_impact()
            };
            show_scope_summary(ui, lang, plan);
            ui.separator();
            context(app, ui, lang);
        });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn snapshot_is_independent_of_draft_inputs() {
        let mut app = App::default_state();
        let snapshot = ScanContext::from_app(&mut app);
        app.targets_input = "192.0.2.1".to_owned();
        app.ports_input = "502".to_owned();
        assert_ne!(snapshot, ScanContext::from_app(&mut app));
        assert_eq!(snapshot.targets, "127.0.0.1");
        assert_eq!(summary("абвгд", 3), "абв…");
    }
}
