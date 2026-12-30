use egui::{Align, RichText, Ui};
use egui_extras::{Column, TableBuilder};

use crate::app::{App, DeviceRow, HostSort, ResultFilters, ResultsViewMode, SortColumn};
use crate::scanner::{PortState, ScanProtocol};
use crate::ui::{
    components::{self, Tone},
    preferences::Language,
    tokens,
};

pub fn show(app: &mut App, ui: &mut Ui) {
    let lang = app.settings.language;
    ui.horizontal_wrapped(|ui| {
        components::section_heading(ui, lang.text("Results", "Результаты"));
        let previous = app.view_mode;
        ui.selectable_value(
            &mut app.view_mode,
            ResultsViewMode::GroupedByHost,
            lang.text("Devices", "Устройства"),
        );
        ui.selectable_value(
            &mut app.view_mode,
            ResultsViewMode::Flat,
            lang.text("Ports", "Порты"),
        );
        if previous != app.view_mode {
            app.scroll_to_selected = true;
        }
        if ui
            .add_enabled(
                !app.results().is_empty(),
                components::secondary_button(lang.text("Clear results", "Очистить результаты")),
            )
            .on_hover_text(lang.text(
                "Clears stored results, not the scan",
                "Удаляет накопленные результаты, не останавливая сканирование",
            ))
            .clicked()
        {
            app.clear_results();
        }
    });
    ui.horizontal_wrapped(|ui| {
        let response = ui.add(
            egui::TextEdit::singleline(&mut app.projection.settings.results_filter)
                .id(egui::Id::unique("results_filter"))
                .desired_width(220.0)
                .hint_text(lang.text(
                    "IP, hostname, MAC, port, service",
                    "IP, имя, MAC, порт, сервис",
                )),
        );
        if (response.has_focus() || response.lost_focus())
            && ui.input(|i| i.key_pressed(egui::Key::Escape))
        {
            app.projection.settings.results_filter.clear();
        }
        if ui
            .small_button(lang.text("Reset filters", "Сброс фильтров"))
            .clicked()
        {
            app.projection.settings.results_filter.clear();
            app.projection.settings.filters = ResultFilters::default();
        }
    });
    egui::CollapsingHeader::new(lang.text("Filters", "Фильтры"))
        .default_open(false)
        .show(ui, |ui| {
            filters(app, ui, lang);
        });
    app.ensure_results_view();
    ui.horizontal_wrapped(|ui| {
        ui.label(format!(
            "{}: {} · {}: {}/{}",
            lang.text("Matching hosts", "Узлы в выборке"),
            app.host_groups().len(),
            lang.text("Endpoints shown", "Порты в выборке"),
            app.visible_indices().len(),
            app.results().len()
        ));
        if app.view_mode == ResultsViewMode::GroupedByHost
            && ui
                .small_button(lang.text("Collapse all", "Свернуть все"))
                .clicked()
        {
            app.collapse_hosts();
        }
        if let Some(ip) = app.selected_host() {
            let warning = if let Some(index) = app.selected_endpoint_index() {
                (!app.visible_indices().contains(&index)).then_some(lang.text(
                    "Selected endpoint outside filter",
                    "Выбранный порт вне фильтра",
                ))
            } else {
                (!app.host_groups().iter().any(|group| group.ip == ip)).then_some(
                    lang.text("Selected host outside filter", "Выбранный узел вне фильтра"),
                )
            };
            if let Some(warning) = warning {
                ui.label(RichText::new(warning).weak().small());
            }
        }
    });
    ui.separator();
    // RTT distribution is available in Diagnostics; leave it collapsed here.
    if let Some(stats) = app.current_rtt_stats() {
        egui::CollapsingHeader::new(lang.text("Latency distribution", "Распределение RTT"))
            .default_open(false)
            .show(ui, |ui| {
                crate::ui::rtt_view::show_rtt_panel(app, &stats, ui)
            });
    }
    if app.visible_indices().is_empty() {
        let msg = if app.results().is_empty() {
            if app.is_stopping() {
                lang.text("Stopping…", "Остановка…")
            } else if app.is_running() {
                lang.text("Scanning…", "Сканирование…")
            } else {
                lang.text(
                    "Configure targets and press Start",
                    "Настройте цели и нажмите Пуск",
                )
            }
        } else {
            lang.text(
                "No matches. Reset filters to show results.",
                "Нет совпадений. Сбросьте фильтры.",
            )
        };
        components::empty_state(ui, msg);
        return;
    }
    // Reserve space for the selected-endpoint actions below the scrollable table.
    crate::ui::quick_actions::show_inspector_toolbar(app, ui);
    if app.view_mode == ResultsViewMode::GroupedByHost {
        app.ensure_device_rows();
        render_devices(app, ui, lang);
    } else {
        render_ports(app, ui, lang);
    }
}

fn filters(app: &mut App, ui: &mut Ui, lang: Language) {
    ui.horizontal_wrapped(|ui| {
        ui.label(lang.text("OUI owner", "Владелец OUI"));
        ui.add(
            egui::TextEdit::singleline(&mut app.projection.settings.filters.vendor)
                .desired_width(120.0),
        );
        ui.label(lang.text("Service", "Сервис"));
        ui.add(
            egui::TextEdit::singleline(&mut app.projection.settings.filters.service)
                .desired_width(100.0),
        );
    });
    ui.horizontal_wrapped(|ui| {
        let all = lang.text("All", "Все");
        egui::ComboBox::from_id_salt("filter_transport")
            .selected_text(
                app.projection
                    .settings
                    .filters
                    .transport
                    .map_or(all, ScanProtocol::as_str),
            )
            .show_ui(ui, |ui| {
                ui.selectable_value(&mut app.projection.settings.filters.transport, None, all);
                for protocol in [ScanProtocol::Tcp, ScanProtocol::Udp] {
                    ui.selectable_value(
                        &mut app.projection.settings.filters.transport,
                        Some(protocol),
                        protocol.as_str(),
                    );
                }
            });
        egui::ComboBox::from_id_salt("filter_state")
            .selected_text(
                app.projection
                    .settings
                    .filters
                    .state
                    .map_or(all, PortState::as_str),
            )
            .show_ui(ui, |ui| {
                ui.selectable_value(&mut app.projection.settings.filters.state, None, all);
                for state in [PortState::Open, PortState::OpenFiltered] {
                    ui.selectable_value(
                        &mut app.projection.settings.filters.state,
                        Some(state),
                        state.as_str(),
                    );
                }
            });
        egui::ComboBox::from_id_salt("filter_evidence")
            .selected_text(match app.projection.settings.filters.evidence {
                None => lang.text("Any evidence", "Любая достоверность"),
                Some(true) => lang.text("Service verified", "Сервис подтверждён"),
                Some(false) => lang.text("Unverified", "Не подтверждён"),
            })
            .show_ui(ui, |ui| {
                ui.selectable_value(
                    &mut app.projection.settings.filters.evidence,
                    None,
                    lang.text("Any evidence", "Любая достоверность"),
                );
                ui.selectable_value(
                    &mut app.projection.settings.filters.evidence,
                    Some(true),
                    lang.text("Service verified", "Сервис подтверждён"),
                );
                ui.selectable_value(
                    &mut app.projection.settings.filters.evidence,
                    Some(false),
                    lang.text("Unverified", "Не подтверждён"),
                );
            });
    });
    ui.label(
        RichText::new(lang.text(
            "Filters combine with AND; export still includes all stored endpoints.",
            "Фильтры объединяются по И; экспорт включает все накопленные порты.",
        ))
        .small()
        .weak(),
    );
}

fn header(ui: &mut Ui, text: &str) {
    ui.label(RichText::new(text).strong().small());
}
fn cell(ui: &mut Ui, text: &str) {
    ui.add(egui::Label::new(text).truncate())
        .on_hover_text(text);
}
fn status_presentation(state: Option<PortState>, lang: Language) -> (Tone, &'static str) {
    match state {
        Some(PortState::Open) => (
            Tone::Success,
            lang.text("Open port observed", "Открытый порт обнаружен"),
        ),
        Some(PortState::OpenFiltered) => (
            Tone::Warning,
            lang.text(
                "No UDP response; open not confirmed",
                "Нет ответа UDP; открытие не подтверждено",
            ),
        ),
        None => (
            Tone::Neutral,
            lang.text("No port observation", "Нет наблюдения порта"),
        ),
    }
}

fn status_cell(ui: &mut Ui, label: &str, state: Option<PortState>, lang: Language) {
    let (tone, hint) = status_presentation(state, lang);
    let text = components::semantic_text(ui, label, tone);
    let text = if state.is_none() { text.weak() } else { text };
    ui.add(
        egui::Label::new(text)
            .truncate()
            .show_tooltip_when_elided(false),
    )
    .on_hover_text(hint);
}

fn oui_hint(vendor: &str, lang: Language) -> String {
    format!("{}: {vendor}", lang.text("OUI owner", "Владелец OUI"))
}

fn oui_chip(ui: &mut Ui, vendor: &str, lang: Language) {
    let label = RichText::new(vendor)
        .small()
        .background_color(ui.visuals().faint_bg_color);
    ui.add(
        egui::Label::new(label)
            .truncate()
            .show_tooltip_when_elided(false),
    )
    .on_hover_text(oui_hint(vendor, lang));
}

fn endpoint_cells(
    row: &mut egui_extras::TableRow<'_, '_>,
    entry: &crate::app::ResultRow,
    lang: Language,
) {
    row.col(|ui| {
        cell(ui, &entry.port_text);
    });
    row.col(|ui| {
        cell(ui, entry.protocol_text);
    });
    row.col(|ui| {
        status_cell(ui, entry.state_text, Some(entry.raw.state), lang);
    });
    row.col(|ui| {
        cell(ui, &entry.raw.service);
    });
    row.col(|ui| {
        let verified = entry.raw.service_verified && entry.raw.state == PortState::Open;
        let label = if verified {
            lang.text("Verified", "Подтверждён")
        } else {
            lang.text("Unverified", "Не подтверждён")
        };
        ui.label(
            components::semantic_text(
                ui,
                label,
                if verified {
                    Tone::Success
                } else {
                    Tone::Neutral
                },
            )
            .small(),
        )
        .on_hover_text(entry.raw.banner.as_deref().unwrap_or(lang.text(
            "Service evidence, not device identity",
            "Признак сервиса, не идентификация устройства",
        )));
    });
    row.col(|ui| {
        cell(ui, &entry.latency_text);
    });
}

fn host_details(info: &crate::host_info::HostInfo, ptr_deadline: u64) -> String {
    use std::fmt::Write as _;

    let mut text = format!(
        "PTR: {}\nPTR status: {}\nCached MAC: {}\nOUI: {}\nOUI owner: {}",
        info.hostname.as_deref().unwrap_or("N/A"),
        info.ptr_status.summary(),
        info.mac.as_deref().unwrap_or("Not in local cache"),
        info.oui.as_deref().unwrap_or("N/A"),
        info.vendor.as_deref().unwrap_or("Unknown"),
    );
    if let Some(ms) = info.ptr_duration_ms {
        let _ = write!(text, "\nPTR duration: {ms} ms");
        if ms >= ptr_deadline {
            text.push_str("\nPTR exceeded warning threshold (no forced cancellation)");
        }
    }
    if let crate::host_info::PtrStatus::Failed(reason) = &info.ptr_status {
        let _ = write!(text, "\nPTR error: {reason}");
    }
    if let Some(reason) = &info.neighbor_error {
        let _ = write!(text, "\nNeighbor-cache error: {reason}");
    }
    if !info.neighbor_interfaces.is_empty() {
        let _ = write!(
            text,
            "\nNeighbor interfaces:\n{}",
            info.neighbor_interfaces.join("\n")
        );
    }
    if info.neighbor_ambiguous {
        text.push_str("\nAmbiguous neighbor records; MAC not attributed");
    }
    text
}

fn render_ports(app: &mut App, ui: &mut Ui, lang: Language) {
    let mut sort = app.projection.settings.sort_column;
    let mut ascending = app.projection.settings.sort_ascending;
    let len = app.visible_indices().len();
    let row_height = tokens::current(ui).row_height;
    egui::ScrollArea::horizontal()
        .id_salt("ports_horizontal")
        .show(ui, |ui| {
            ui.set_min_width(700.0);
            let mut table = TableBuilder::new(ui)
                .striped(true)
                .resizable(true)
                .sense(egui::Sense::click())
                .cell_layout(egui::Layout::left_to_right(Align::Center))
                .column(Column::initial(145.0).at_least(105.0))
                .column(Column::initial(55.0).at_least(45.0))
                .column(Column::initial(65.0).at_least(55.0))
                .column(Column::initial(105.0).at_least(80.0))
                .column(Column::remainder().at_least(100.0))
                .column(Column::initial(115.0).at_least(95.0))
                .column(Column::initial(80.0).at_least(65.0));
            if app.scroll_to_selected {
                app.scroll_to_selected = false;
                if let Some(pos) = app
                    .selected_endpoint_index()
                    .and_then(|idx| app.visible_indices().iter().position(|&i| i == idx))
                {
                    table = table.scroll_to_row(pos, Some(Align::Center));
                }
            }
            table
                .header(row_height, |mut row| {
                    for (name, key) in [
                        (lang.text("Address", "Адрес"), Some(SortColumn::Address)),
                        (lang.text("Port", "Порт"), Some(SortColumn::Port)),
                        (lang.text("Transport", "Транспорт"), None),
                        (lang.text("State", "Состояние"), None),
                        (lang.text("Service", "Сервис"), Some(SortColumn::Service)),
                        (lang.text("Evidence", "Достоверность"), None),
                        ("RTT", Some(SortColumn::Latency)),
                    ] {
                        row.col(|ui| {
                            if let Some(key) = key {
                                let suffix = if sort == key {
                                    if ascending { " ↑" } else { " ↓" }
                                } else {
                                    ""
                                };
                                if ui
                                    .selectable_label(sort == key, format!("{name}{suffix}"))
                                    .clicked()
                                {
                                    ascending = if sort == key { !ascending } else { true };
                                    sort = key;
                                }
                            } else {
                                header(ui, name);
                            }
                        });
                    }
                })
                .body(|body| {
                    body.rows(row_height, len, |mut row| {
                        let index = app.visible_indices()[row.index()];
                        let entry = app.row(index).clone();
                        row.set_selected(app.selected_endpoint_index() == Some(index));
                        row.col(|ui| {
                            let info = app.host_info().get(&entry.raw.ip);
                            let address = info.and_then(|i| i.hostname.as_deref()).map_or_else(
                                || entry.ip_text.clone(),
                                |name| format!("{} {name}", entry.ip_text),
                            );
                            let response = ui
                                .add(egui::Label::new(RichText::new(&address).strong()).truncate());
                            if let Some(info) = info {
                                response
                                    .on_hover_text(host_details(info, app.ptr_soft_deadline_ms));
                            } else {
                                response.on_hover_text(&address);
                            }
                        });
                        endpoint_cells(&mut row, &entry, lang);
                        if row.response().clicked() || row.response().secondary_clicked() {
                            app.select_endpoint(index);
                        }
                        row.response().context_menu(|ui| {
                            crate::ui::quick_actions::show_row_context_menu(app, &entry, ui)
                        });
                    });
                });
        });
    app.projection.settings.sort_column = sort;
    app.projection.settings.sort_ascending = ascending;
}

fn render_devices(app: &mut App, ui: &mut Ui, lang: Language) {
    let len = app.device_rows().len();
    let row_height = tokens::current(ui).row_height;
    let mut sort = app.projection.settings.host_sort;
    let mut ascending = app.projection.settings.host_sort_ascending;
    egui::ScrollArea::horizontal()
        .id_salt("devices_horizontal")
        .show(ui, |ui| {
            ui.set_min_width(850.0);
            let mut table = TableBuilder::new(ui)
                .striped(true)
                .resizable(true)
                .sense(egui::Sense::click())
                .cell_layout(egui::Layout::left_to_right(Align::Center))
                .column(Column::initial(175.0).at_least(130.0))
                .column(Column::initial(125.0).at_least(100.0))
                .column(Column::initial(125.0).at_least(100.0))
                .column(Column::initial(70.0).at_least(55.0))
                .column(Column::remainder().at_least(140.0))
                .column(Column::initial(85.0).at_least(65.0))
                .column(Column::initial(120.0).at_least(95.0));
            if app.scroll_to_selected {
                app.scroll_to_selected = false;
                if let Some(pos) = app.selected_device_position() {
                    table = table.scroll_to_row(pos, Some(Align::Center));
                }
            }
            table
                .header(row_height, |mut row| {
                    for (name, key) in [
                        (
                            lang.text("IP / Hostname", "IP / Имя узла"),
                            Some(HostSort::Address),
                        ),
                        ("MAC", None),
                        (
                            lang.text("OUI owner", "Владелец OUI"),
                            Some(HostSort::Vendor),
                        ),
                        (lang.text("Ports", "Порты"), Some(HostSort::Endpoints)),
                        (lang.text("Services", "Сервисы"), None),
                        ("Min RTT", Some(HostSort::Rtt)),
                        (lang.text("Evidence", "Достоверность"), None),
                    ] {
                        row.col(|ui| {
                            if let Some(key) = key {
                                let suffix = if sort == key {
                                    if ascending { " ↑" } else { " ↓" }
                                } else {
                                    ""
                                };
                                if ui
                                    .selectable_label(sort == key, format!("{name}{suffix}"))
                                    .clicked()
                                {
                                    ascending = if sort == key { !ascending } else { true };
                                    sort = key;
                                }
                            } else {
                                header(ui, name);
                            }
                        });
                    }
                })
                .body(|body| {
                    body.rows(row_height, len, |mut row| {
                        match app.device_rows()[row.index()] {
                            DeviceRow::Host(group_index) => {
                                let group = &app.host_groups()[group_index];
                                let ip = group.ip;
                                let ip_text = group.ip_text.clone();
                                let count = group.ports_count;
                                let services = group.services_summary.clone();
                                let rtt = if group.has_measured_rtt {
                                    format!("{:.2} ms", group.min_rtt.as_secs_f64() * 1000.0)
                                } else {
                                    "—".to_owned()
                                };
                                let info = app.host_info().get(&ip);
                                let name = info
                                    .and_then(|i| i.hostname.as_deref())
                                    .unwrap_or("—")
                                    .to_owned();
                                let mac = info
                                    .and_then(|i| i.mac.as_deref())
                                    .unwrap_or("—")
                                    .to_owned();
                                let vendor = info
                                    .and_then(|i| i.vendor.as_deref())
                                    .unwrap_or("—")
                                    .to_owned();
                                let ambiguous = info.is_some_and(|i| i.neighbor_ambiguous);
                                let selected = app.selected_host() == Some(ip);
                                row.set_selected(selected);
                                let mut toggle = false;
                                row.col(|ui| {
                                    ui.horizontal(|ui| {
                                        toggle = ui
                                            .small_button(if app.host_expanded(ip) {
                                                "▾"
                                            } else {
                                                "▸"
                                            })
                                            .clicked();
                                        let address = format!("{ip_text} {name}");
                                        let response =
                                            ui.add(egui::Label::new(&address).truncate());
                                        if let Some(info) = app.host_info().get(&ip) {
                                            response.on_hover_text(host_details(
                                                info,
                                                app.ptr_soft_deadline_ms,
                                            ));
                                        } else {
                                            response.on_hover_text(&address);
                                        }
                                    });
                                });
                                row.col(|ui| {
                                    cell(ui, &mac);
                                });
                                row.col(|ui| {
                                    if vendor == "—" {
                                        cell(ui, &vendor);
                                    } else {
                                        oui_chip(ui, &vendor, lang);
                                    }
                                });
                                row.col(|ui| {
                                    cell(ui, &count.to_string());
                                });
                                row.col(|ui| {
                                    cell(ui, &services);
                                });
                                row.col(|ui| {
                                    cell(ui, &rtt);
                                });
                                row.col(|ui| {
                                    let label = if ambiguous {
                                        lang.text("Ambiguous MAC", "MAC неоднозначен")
                                    } else if vendor != "—" {
                                        lang.text("OUI candidate", "OUI-кандидат")
                                    } else {
                                        lang.text("Unidentified", "Не определён")
                                    };
                                    ui.label(
                                        components::semantic_text(
                                            ui,
                                            label,
                                            if ambiguous {
                                                Tone::Warning
                                            } else {
                                                Tone::Neutral
                                            },
                                        )
                                        .small(),
                                    )
                                    .on_hover_text(lang.text(
                                        "Observed IP, not a verified physical device",
                                        "Наблюдаемый IP, физическое устройство не подтверждено",
                                    ));
                                });
                                if toggle {
                                    app.toggle_host(ip);
                                }
                                if toggle
                                    || row.response().clicked()
                                    || row.response().secondary_clicked()
                                {
                                    app.select_host(group_index);
                                }
                                row.response().context_menu(|ui| {
                                    if ui.button(lang.text("Copy IP", "Копировать IP")).clicked()
                                    {
                                        app.copy_text_with_toast(
                                            ui.ctx(),
                                            ip_text.clone(),
                                            format!("Copied {ip_text}"),
                                        );
                                        ui.close();
                                    }
                                    if ui
                                        .button(lang.text("Filter by IP", "Фильтр по IP"))
                                        .clicked()
                                    {
                                        app.projection.settings.results_filter = ip_text.clone();
                                        ui.close();
                                    }
                                    if ui
                                        .add_enabled(
                                            !app.is_running(),
                                            egui::Button::new(lang.text(
                                                "Set scan target",
                                                "Задать цель сканирования",
                                            )),
                                        )
                                        .clicked()
                                    {
                                        app.targets_input = ip_text.clone();
                                        app.ports_input = "1-1024".to_owned();
                                        ui.close();
                                    }
                                });
                            }
                            DeviceRow::Endpoint(index) => {
                                let entry = app.row(index).clone();
                                row.set_selected(app.selected_endpoint_index() == Some(index));
                                row.col(|ui| {
                                    cell(
                                        ui,
                                        &format!(
                                            "    ↳ {}/{}",
                                            entry.port_text, entry.protocol_text
                                        ),
                                    );
                                });
                                row.col(|ui| {
                                    status_cell(ui, entry.state_text, Some(entry.raw.state), lang);
                                });
                                row.col(|ui| {
                                    cell(ui, &entry.raw.service);
                                });
                                row.col(|ui| {
                                    cell(ui, "");
                                });
                                row.col(|ui| {
                                    cell(ui, entry.raw.banner.as_deref().unwrap_or("—"));
                                });
                                row.col(|ui| {
                                    cell(ui, &entry.latency_text);
                                });
                                row.col(|ui| {
                                    let verified = entry.raw.service_verified
                                        && entry.raw.state == PortState::Open;
                                    ui.label(
                                        components::semantic_text(
                                            ui,
                                            if verified {
                                                lang.text("Service verified", "Сервис подтверждён")
                                            } else {
                                                lang.text("Unverified", "Не подтверждён")
                                            },
                                            if verified {
                                                Tone::Success
                                            } else {
                                                Tone::Neutral
                                            },
                                        )
                                        .small(),
                                    );
                                });
                                if row.response().clicked() || row.response().secondary_clicked() {
                                    app.select_endpoint(index);
                                }
                                row.response().context_menu(|ui| {
                                    crate::ui::quick_actions::show_row_context_menu(app, &entry, ui)
                                });
                            }
                        }
                    });
                });
        });
    app.projection.settings.host_sort = sort;
    app.projection.settings.host_sort_ascending = ascending;
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::scanner::ScanResult;
    use crate::ui::theme::{self, Appearance, Palette, Theme};
    use std::net::{IpAddr, Ipv4Addr};
    use std::time::Duration;

    fn find_text<'a>(shape: &'a egui::Shape, label: &str) -> Option<&'a egui::epaint::TextShape> {
        match shape {
            egui::Shape::Text(text) if text.galley.job.text == label => Some(text),
            egui::Shape::Vec(shapes) => shapes.iter().find_map(|shape| find_text(shape, label)),
            _ => None,
        }
    }

    #[test]
    fn virtual_table_preserves_row_stride_across_density_changes() {
        use crate::ui::tokens::Density;

        let ctx = egui::Context::default();
        for density in [Density::Standard, Density::Compact, Density::Standard] {
            theme::apply_appearance(
                &ctx,
                Appearance {
                    density,
                    ..Default::default()
                },
            );
            let input = egui::RawInput {
                screen_rect: Some(egui::Rect::from_min_size(
                    egui::Pos2::ZERO,
                    egui::vec2(880.0, 560.0),
                )),
                ..Default::default()
            };
            let mut output = ctx.run_ui(input, |ui| {
                let metrics = tokens::current(ui);
                let mut tops = Vec::new();
                TableBuilder::new(ui)
                    .column(Column::remainder())
                    .body(|body| {
                        body.rows(metrics.row_height, 100_000, |mut row| {
                            row.col(|ui| {
                                tops.push(ui.max_rect().top());
                            });
                        });
                    });
                assert!((2..40).contains(&tops.len()));
                for pair in tops.windows(2) {
                    assert_eq!(
                        pair[1] - pair[0],
                        metrics.row_height + metrics.item_spacing.y
                    );
                }
            });
            output.textures_delta.clear();
        }
    }

    #[test]
    fn endpoint_status_colors_render_in_both_views_and_languages() {
        let ip = IpAddr::V4(Ipv4Addr::LOCALHOST);
        let mut app = App::default_state();
        app.push_result(ScanResult::new(ip, 80, "http", Duration::from_millis(2)));
        app.push_result(ScanResult::udp(
            ip,
            161,
            PortState::OpenFiltered,
            "snmp",
            Duration::ZERO,
            false,
        ));
        app.ensure_results_view();
        assert!(!app.host_expanded(ip));
        app.toggle_host(ip);
        app.ensure_device_rows();

        for lang in [Language::English, Language::Russian] {
            for theme in [Theme::Light, Theme::Dark] {
                for mode in [ResultsViewMode::Flat, ResultsViewMode::GroupedByHost] {
                    let ctx = egui::Context::default();
                    theme::apply_appearance(
                        &ctx,
                        Appearance {
                            theme,
                            palette: Palette::Blue,
                            ..Default::default()
                        },
                    );
                    let input = egui::RawInput {
                        screen_rect: Some(egui::Rect::from_min_size(
                            egui::Pos2::ZERO,
                            egui::vec2(1500.0, 700.0),
                        )),
                        ..Default::default()
                    };
                    let mut expected_colors = [egui::Color32::TRANSPARENT; 2];
                    let mut output = ctx.run_ui(input, |ui| {
                        expected_colors = [theme::success(ui), theme::warning(ui)];
                        match mode {
                            ResultsViewMode::Flat => render_ports(&mut app, ui, lang),
                            ResultsViewMode::GroupedByHost => render_devices(&mut app, ui, lang),
                        }
                    });
                    for (index, expected) in expected_colors.into_iter().enumerate() {
                        let label = app.row(index).state_text;
                        let rendered = output
                            .shapes
                            .iter()
                            .find_map(|shape| find_text(&shape.shape, label))
                            .expect("endpoint status must appear in both tables");
                        assert_eq!(rendered.galley.job.sections[0].format.color, expected);
                    }
                    assert_ne!(expected_colors[0], expected_colors[1]);
                    assert_eq!(app.results().len(), 2);
                    output.textures_delta.clear();
                }
            }
        }
    }

    #[test]
    fn status_hints_and_reserved_neutral_are_distinct_in_both_languages() {
        for (lang, open, filtered, absent) in [
            (
                Language::English,
                "Open port observed",
                "No UDP response; open not confirmed",
                "No port observation",
            ),
            (
                Language::Russian,
                "Открытый порт обнаружен",
                "Нет ответа UDP; открытие не подтверждено",
                "Нет наблюдения порта",
            ),
        ] {
            let (tone, hint) = status_presentation(Some(PortState::Open), lang);
            assert!(matches!(tone, Tone::Success));
            assert_eq!(hint, open);
            let (tone, hint) = status_presentation(Some(PortState::OpenFiltered), lang);
            assert!(matches!(tone, Tone::Warning));
            assert_eq!(hint, filtered);
            let (tone, hint) = status_presentation(None, lang);
            assert!(matches!(tone, Tone::Neutral));
            assert_eq!(hint, absent);
        }
    }

    #[test]
    fn long_oui_chip_is_elided_but_retains_the_localized_full_owner() {
        let vendor = "Example Industrial Network Equipment Manufacturing Corporation";
        for (lang, prefix) in [
            (Language::English, "OUI owner"),
            (Language::Russian, "Владелец OUI"),
        ] {
            assert_eq!(oui_hint(vendor, lang), format!("{prefix}: {vendor}"));
            for theme in [Theme::Light, Theme::Dark] {
                let ctx = egui::Context::default();
                theme::apply_appearance(
                    &ctx,
                    Appearance {
                        theme,
                        palette: Palette::Blue,
                        ..Default::default()
                    },
                );
                let input = egui::RawInput {
                    screen_rect: Some(egui::Rect::from_min_size(
                        egui::Pos2::ZERO,
                        egui::vec2(150.0, 200.0),
                    )),
                    ..Default::default()
                };
                let mut output = ctx.run_ui(input, |ui| oui_chip(ui, vendor, lang));
                let rendered = output
                    .shapes
                    .iter()
                    .find_map(|shape| find_text(&shape.shape, vendor))
                    .expect("OUI owner chip must be rendered");
                assert!(rendered.galley.elided);
                assert_eq!(rendered.galley.rows.len(), 1);
                output.textures_delta.clear();
            }
        }
    }
}
