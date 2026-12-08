use egui::{RichText, Ui};

use crate::app::{App, StatusLevel};
use crate::ui::{components, discovery, theme, tokens};

pub fn show_appearance(app: &mut App, ui: &mut Ui) {
    let lang = app.workspace.language;
    egui::CollapsingHeader::new(lang.text("Appearance", "Внешний вид"))
        .default_open(true)
        .show(ui, |ui| {
            let mut selected_theme = app.appearance.theme;
            ui.horizontal(|ui| {
                ui.selectable_value(
                    &mut selected_theme,
                    theme::Theme::Light,
                    lang.text("Light", "Светлая"),
                );
                ui.selectable_value(
                    &mut selected_theme,
                    theme::Theme::Dark,
                    lang.text("Dark", "Тёмная"),
                );
            });
            if selected_theme != app.appearance.theme {
                super::commands::execute(app, ui.ctx(), super::commands::AppCommand::ToggleTheme);
            }
            let previous = app.appearance;
            egui::ComboBox::from_id_salt("appearance_palette")
                .selected_text(app.appearance.palette.label())
                .show_ui(ui, |ui| {
                    for palette in theme::Palette::ALL {
                        ui.selectable_value(&mut app.appearance.palette, palette, palette.label());
                    }
                });
            ui.label(lang.text("Density", "Плотность интерфейса"));
            ui.horizontal_wrapped(|ui| {
                ui.selectable_value(
                    &mut app.appearance.density,
                    tokens::Density::Standard,
                    lang.text("Standard", "Стандартная"),
                );
                ui.selectable_value(
                    &mut app.appearance.density,
                    tokens::Density::Compact,
                    lang.text("Compact", "Компактная"),
                );
            });
            let reset = ui
                .button(lang.text("Reset appearance", "Сброс оформления"))
                .clicked();
            if reset {
                app.appearance = theme::Appearance::default();
            }
            if previous != app.appearance || reset {
                app.save_appearance(ui.ctx());
            }
            if let Some(error) = &app.appearance_error {
                ui.label(RichText::new(error).color(theme::error(ui)).small());
                if ui
                    .button(lang.text("Retry save", "Повторить сохранение"))
                    .clicked()
                {
                    app.save_appearance(ui.ctx());
                }
            }
        });
}

pub fn show(app: &mut App, ui: &mut Ui) {
    ui.add_space(tokens::current(ui).small_gap);
    let lang = app.workspace.language;
    components::section_heading(ui, lang.text("Discovery", "Обнаружение"));
    ui.add_space(tokens::current(ui).heading_gap);

    let running = app.is_running();
    ui.add_enabled_ui(!running && app.workspace.pending_start.is_none(), |ui| {
        components::section_heading(ui, lang.text("1. Scan scope", "1. Область сканирования"));
        ui.add_space(tokens::current(ui).section_gap);
        ui.horizontal(|ui| {
            ui.label(RichText::new(lang.text("Network interface (Source IP)", "Сетевой интерфейс (исходный IP)")).strong());
            let metrics = tokens::current(ui);
            let response = ui.add_sized([metrics.refresh_size; 2], egui::Button::new(""));
            let rect = egui::Rect::from_center_size(response.rect.center(), egui::vec2(metrics.refresh_icon, metrics.refresh_icon));
            super::icons::paint(
                ui.painter(),
                rect,
                super::icons::Icon::Refresh,
                ui.visuals().text_color(),
            );
            if response
                .on_hover_text(lang.text("Refresh network interfaces list", "Обновить интерфейсы"))
                .clicked()
            {
                app.refresh_interfaces();
            }
        });

        let current_bind = app.bind_addr_input.trim().to_owned();
        let is_default = current_bind.is_empty()
            || current_bind.eq_ignore_ascii_case("default")
            || current_bind.eq_ignore_ascii_case("any");
        let current_ip = current_bind.parse::<std::net::IpAddr>().ok();
        let matching_interface = app.interfaces.iter().find(|i| Some(i.ip) == current_ip);
        let manual = app.workspace.manual_bind || (!is_default && matching_interface.is_none());
        let auto_label = lang.text("Automatic (OS routing)", "Авто (маршрутизация ОС)");
        let manual_label = lang.text("Enter IP manually…", "Указать IP вручную…");
        let selected_label = if manual {
            manual_label.to_owned()
        } else if let Some(iface) = matching_interface {
            iface.ip.to_string()
        } else {
            auto_label.to_owned()
        };

        let mut chosen_bind = None;
        let mut choose_manual = false;
        egui::ComboBox::from_id_salt("bind_interface_selector")
            .selected_text(selected_label)
            .width(ui.available_width())
            .show_ui(ui, |ui| {
                if ui
                    .selectable_label(!manual && is_default, auto_label)
                    .clicked()
                {
                    chosen_bind = Some(String::new());
                }
                for iface in &app.interfaces {
                    let ip_str = iface.ip.to_string();
                    let is_active = !manual && matching_interface.is_some_and(|i| i.ip == iface.ip);
                    let label = if iface.is_loopback {
                        format!("{ip_str} (loopback)")
                    } else {
                        ip_str.clone()
                    };
                    if ui
                        .selectable_label(is_active, label)
                        .on_hover_text(crate::scanner::interfaces::format_interface_label(iface))
                        .clicked()
                    {
                        chosen_bind = Some(ip_str);
                    }
                }
                if ui.selectable_label(manual, manual_label).clicked() {
                    choose_manual = true;
                }
            });

        let show_manual = chosen_bind.is_none() && (manual || choose_manual);
        if let Some(new_bind) = chosen_bind {
            app.bind_addr_input = new_bind;
            app.workspace.manual_bind = false;
        } else if choose_manual {
            app.workspace.manual_bind = true;
        }

        if show_manual {
            let response = ui
                .add(
                    egui::TextEdit::singleline(&mut app.bind_addr_input)
                        .desired_width(f32::INFINITY)
                        .hint_text(lang.text("Local IP address", "Локальный IP-адрес")),
                )
                .on_hover_text(lang.text(
                    "Enter an IP assigned to this computer; empty means OS routing.",
                    "Введите IP этого компьютера; пустое поле означает маршрутизацию ОС.",
                ));
            if response.changed() {
                app.workspace.manual_bind = true;
            }
        }

        ui.add_space(tokens::current(ui).section_gap);
        ui.label(RichText::new(lang.text("Targets", "Цели")).strong());
        ui.add(
            egui::TextEdit::multiline(&mut app.targets_input)
                .desired_rows(4)
                .desired_width(f32::INFINITY)
                .hint_text("10.0.0.1\n192.168.1.0/24\n192.168.1.1-254"),
        )
        .on_hover_text(
            lang.text(
                "One target per line: IP, hostname, CIDR or range (192.168.1.1-254).",
                "Одна цель на строку: IP, имя узла, CIDR или диапазон (192.168.1.1-254).",
            ),
        );

        ui.add_space(tokens::current(ui).section_gap);
        egui::CollapsingHeader::new(RichText::new(lang.text("Exclude targets (safety scope)", "Исключения сканирования")).strong())
            .default_open(false)
            .show(ui, |ui| {
                ui.add(
                    egui::TextEdit::multiline(&mut app.exclusions_input)
                        .desired_rows(3)
                        .desired_width(f32::INFINITY)
                        .hint_text("192.168.1.1, 192.168.1.200-254\n10.0.0.0/24\n2001:db8::/64"),
                )
                .on_hover_text(
                    "Excluded IPs, ranges and CIDRs are never probed. Also applies after hostname DNS resolution. Comments start with #.",
                );
                ui.label(
                    RichText::new("Invalid exclusions block scanning. DNS target exclusions apply after A/AAAA lookup.")
                        .small()
                        .weak(),
                );
            });

        components::section_divider(ui);
        components::section_heading(ui, lang.text("2. Ports and transport", "2. Порты и транспорт"));
        discovery::show_mode(app, ui, lang);
        ui.label(RichText::new(lang.text("Transport", "Транспорт")).strong());
        ui.horizontal(|ui| {
            let tcp_active = app.protocol == crate::scanner::ScanProtocol::Tcp;
            let udp_active = app.protocol == crate::scanner::ScanProtocol::Udp;
            if ui.selectable_label(tcp_active, "TCP").clicked() {
                app.protocol = crate::scanner::ScanProtocol::Tcp;
            }
            if ui.selectable_label(udp_active, "UDP").clicked() && !udp_active {
                app.protocol = crate::scanner::ScanProtocol::Udp;
                if app.concurrency > 64 {
                    app.concurrency = 32;
                    app.workspace.discovery.policy = discovery::Policy::Manual;
                }
            }
        });
        if app.protocol == crate::scanner::ScanProtocol::Udp {
            ui.label(
                RichText::new(
                    lang.text("UDP is connectionless. Silent ports are marked Open|Filtered (concurrency ≤ 64 recommended).", "UDP без соединения. Без ответа — Open|Filtered (рекомендуется параллелизм ≤ 64)."),
                )
                .weak()
                .small(),
            );
        }

        ui.add_space(tokens::current(ui).section_gap);
        ui.label(RichText::new(lang.text("Ports", "Порты")).strong());
        ui.add(
            egui::TextEdit::singleline(&mut app.ports_input)
                .desired_width(f32::INFINITY)
                .hint_text(lang.text("22,80,443 or 1-1024", "22,80,443 или 1-1024")),
        );

        discovery::show_presets(app, ui, lang);

        components::section_divider(ui);
        components::section_heading(ui, lang.text("3. Scan policy", "3. Политика сканирования"));
        discovery::show_policy(app, ui, lang);
        let before = (app.timeout_ms, app.concurrency, app.banner_grabbing, app.banner_timeout_ms, app.snmp_probe);
        ui.add_enabled(app.protocol == crate::scanner::ScanProtocol::Udp, egui::Checkbox::new(&mut app.snmp_probe, "SNMP GetRequest (UDP/161)"))
            .on_hover_text(lang.text("Enabled: SNMP v2c GetRequest (community public). Disabled: generic one-byte UDP probe. Does not change selected ports.", "Вкл.: SNMP v2c GetRequest (community public). Выкл.: обычная однобайтная UDP-проба. Список портов не меняется."));

        ui.add_space(tokens::current(ui).section_gap);
        egui::CollapsingHeader::new(lang.text("Advanced settings", "Расширенные настройки"))
            .default_open(false)
            .show(ui, |ui| {
                ui.add_space(tokens::current(ui).section_gap);
                ui.label(RichText::new(lang.text("Connection timeout", "Тайм-аут соединения")).strong());
                ui.add(
                    egui::Slider::new(&mut app.timeout_ms, 50..=5000)
                        .suffix(" ms")
                        .logarithmic(true),
                );

                ui.add_space(tokens::current(ui).small_gap);
                ui.label(RichText::new(lang.text("Concurrency", "Параллелизм")).strong());
                ui.add(egui::Slider::new(&mut app.concurrency, 1..=1024).logarithmic(true));
                ui.label(RichText::new(lang.text("Parallel connection attempts", "Параллельные попытки соединения")).weak().small());

                ui.add_space(tokens::current(ui).section_gap);
                ui.checkbox(&mut app.banner_grabbing, lang.text("Grab service banners", "Читать баннеры сервисов"))
                    .on_hover_text(
                        "Read service greetings or send probe to identify confirmed services (SSH, HTTP, FTP, etc.)",
                    );

                if app.banner_grabbing {
                    ui.add_space(tokens::current(ui).small_gap);
                    ui.label(RichText::new(lang.text("Banner timeout", "Тайм-аут баннера")).strong());
                    ui.add(
                        egui::Slider::new(&mut app.banner_timeout_ms, 100..=5000)
                            .suffix(" ms")
                            .logarithmic(true),
                    );
                    ui.label(
                        RichText::new(lang.text("Per-port banner read timeout (max 256 bytes)", "Тайм-аут чтения баннера (до 256 байт)"))
                            .weak()
                            .small(),
                    );
                }
            });

        if before != (app.timeout_ms, app.concurrency, app.banner_grabbing, app.banner_timeout_ms, app.snmp_probe) {
            app.workspace.discovery.policy = discovery::Policy::Manual;
        }

        ui.add_space(tokens::current(ui).section_gap);
        egui::CollapsingHeader::new(RichText::new(lang.text("Host identification", "Идентификация узлов")).strong())
            .default_open(false)
            .show(ui, |ui| {
                ui.checkbox(&mut app.resolve_ptr, lang.text("Resolve reverse DNS (PTR)", "Обратное разрешение DNS (PTR)"))
                    .on_hover_text("Background OS resolver lookup for each discovered unique IP. May contact configured DNS servers.");
                ui.checkbox(&mut app.read_neighbor_cache, lang.text("Read local ARP / NDP cache (MAC + OUI)", "Читать кэш ARP / NDP (MAC + OUI)"))
                    .on_hover_text("Read-only local operating system neighbor cache; no active discovery packets and no admin access required.");
                ui.label(RichText::new("Neighbor-cache MACs are read-only. IEEE CSV imports are offline and do not send probes.")
                    .small().weak());
                ui.label(lang.text("Manage reference databases in Knowledge Base.", "Управление справочниками — в Базе знаний."));
                if app.resolve_ptr {
                    ui.add(
                        egui::Slider::new(&mut app.ptr_soft_deadline_ms, 500..=30_000)
                            .text(lang.text("PTR warning (ms)", "Порог PTR (мс)")),
                    ).on_hover_text("Soft deadline: mark a long-running lookup as overdue. The operating system DNS call is not forcibly stopped.");
                }
                if app.resolve_ptr || app.read_neighbor_cache {
                    ui.separator();
                    ui.label(
                        RichText::new(format!(
                            "Processed: {} · Pending: {} · Backlog: {}",
                            app.host_info_stats.completed,
                            app.host_info_pending_len(),
                            app.host_info_backlog_len(),
                        )).small(),
                    );
                    if app.resolve_ptr {
                        ui.label(
                            RichText::new(format!(
                                "PTR: {} resolved · {} no name · {} errors",
                                app.host_info_stats.ptr_resolved,
                                app.host_info_stats.ptr_no_name,
                                app.host_info_stats.ptr_failed,
                            )).small(),
                        );
                        ui.label(RichText::new(format!(
                            "PTR exceeded warning threshold: {} total · {} still running",
                            app.host_info_stats.ptr_over_limit,
                            app.ptr_currently_overdue(),
                        )).small().color(theme::warning(ui)));
                        ui.label(RichText::new("Soft deadline only; the OS resolver is allowed to finish.").small().weak());
                        if let Some(error) = &app.host_info_stats.last_ptr_error {
                            ui.label(RichText::new(format!("Last PTR error: {error}"))
                                .small().color(theme::warning(ui)));
                        }
                    }
                    if app.read_neighbor_cache {
                        ui.label(
                            RichText::new(format!(
                                "Cached MAC: {} · Neighbor-cache errors: {}",
                                app.host_info_stats.mac_found,
                                app.host_info_stats.neighbor_failed,
                            )).small(),
                        );
                        if let Some(error) = &app.host_info_stats.last_neighbor_error {
                            ui.label(RichText::new(format!("Neighbor cache: {error}"))
                                .small().color(theme::warning(ui)));
                        }
                    }
                }
            });


    });

    let preview = app.refresh_input_preview().map_err(str::to_owned);
    ui.add_space(tokens::current(ui).section_gap);
    discovery::show_scope(app, &preview, ui, lang);
    ui.add_space(tokens::current(ui).large_gap);

    if !app.status.is_empty() {
        ui.add_space(tokens::current(ui).medium_gap);
        let status_text = components::status_text(ui, &app.status, app.status_level);
        if let Some(path) = &app.last_export_path
            && app.status.starts_with("Saved ")
        {
            ui.label(status_text);
            let display_name = path
                .file_name()
                .and_then(|n| n.to_str())
                .unwrap_or(lang.text("Open file", "Открыть файл"));
            if ui
                .link(display_name)
                .on_hover_text(format!("Click to reveal in folder:\n{}", path.display()))
                .clicked()
            {
                crate::export::reveal_in_file_manager(path);
            }
        } else {
            ui.label(status_text);
        }
    }

    components::section_divider(ui);
    summary(app, ui);
}

fn summary(app: &App, ui: &mut Ui) {
    let lang = app.workspace.language;
    components::section_heading(
        ui,
        lang.text("Last / active scan", "Последнее / активное сканирование"),
    );
    let (targets, ports, probes) = (app.target_count, app.port_count, app.total_probes);

    egui::Grid::new("scan_summary")
        .num_columns(2)
        .spacing([16.0, 4.0])
        .show(ui, |ui| {
            components::metric_row(ui, lang.text("Targets", "Цели"), targets, false);

            components::metric_row(ui, lang.text("Ports", "Порты"), ports, false);

            components::metric_row(ui, lang.text("Probes", "Проверки"), probes, false);

            components::metric_row(ui, lang.text("Stored open results", "Сохранённые результаты"), app.results().len(), true);

            components::metric_row(ui, lang.text("Open probes", "Открытые порты"), app.probe_counts.open, false);

            if app.probe_counts.open_filtered > 0 {
                ui.label(RichText::new("Open|Filtered").color(theme::warning(ui)))
                    .on_hover_text(
                        "No response received (UDP service is silent or packet filtered by firewall)",
                    );
                ui.label(app.probe_counts.open_filtered.to_string());
                ui.end_row();
            }

            components::metric_row(ui, lang.text("Refused", "Отказано"), app.probe_counts.refused, false);

            components::metric_row(ui, lang.text("Timed out", "Тайм-аут"), app.probe_counts.timed_out, false);

            if app.probe_counts.unreachable > 0 {
                ui.label(RichText::new(lang.text("Unreachable", "Недоступно")).color(theme::warning(ui)))
                    .on_hover_text(
                        "Network or host unreachable (e.g. IPv6 unrouted or disabled on host)",
                    );
                ui.label(app.probe_counts.unreachable.to_string());
                ui.end_row();
            }

            components::metric_row(ui, lang.text("Other errors", "Прочие ошибки"), app.probe_counts.errors, false);

            if app.results().dropped() > 0 {
                ui.label(RichText::new(lang.text("Not stored (limit)", "Не сохранено (лимит)")).color(theme::warning(ui)));
                ui.label(app.results().dropped().to_string());
                ui.end_row();
            }
        });

    ui.add_space(tokens::current(ui).medium_gap);
    ui.add(
        egui::ProgressBar::new(app.progress_fraction())
            .text(app.progress_text())
            .animate(app.is_running()),
    );
}

pub fn show_oui(app: &mut App, ui: &mut Ui) {
    ui.add_enabled_ui(!app.is_loading_oui(), |ui| {
        ui.horizontal_wrapped(|ui| {
        if ui.button("Import IEEE CSV...")
            .on_hover_text("Import official IEEE MA-L (oui.csv), MA-M (mam/oui28.csv), or MA-S (oui36.csv) data. Imports replace only that registry class.")
            .clicked()
            && let Some(path) = rfd::FileDialog::new()
                .add_filter("IEEE CSV", &["csv"])
                .pick_file()
        {
            app.load_oui_file(&path);
        }
        if ui.button("Reset OUI").clicked() {
            app.reset_oui_registry();
        }
        });
    });
    if app.is_loading_oui() {
        ui.horizontal(|ui| {
            ui.spinner();
            ui.label(
                RichText::new("Processing IEEE CSV in background...")
                    .small()
                    .weak(),
            );
        });
    }
    let (_, (mal, mam, mas)) = crate::knowledge_service::source_summary(app);
    ui.label(
        RichText::new(format!(
            "IEEE OUI entries: MA-L {mal} · MA-M {mam} · MA-S {mas}"
        ))
        .small()
        .weak(),
    );
    ui.label(RichText::new(&app.oui_status).small().weak());
}

pub fn show_services(app: &mut App, ui: &mut Ui) {
    ui.add_space(tokens::current(ui).section_gap);
    egui::CollapsingHeader::new(RichText::new("Services database").small().strong())
        .default_open(false)
        .show(ui, |ui| {
            ui.label(
                RichText::new(crate::knowledge_service::source_summary(app).0)
                    .small()
                    .weak(),
            );
            ui.horizontal(|ui| {
                if ui
                    .small_button("Load file...")
                    .on_hover_text("Load an external nmap-services, /etc/services or IANA CSV file")
                    .clicked()
                    && let Some(path) = rfd::FileDialog::new()
                        .add_filter("Services DB", &["txt", "services", "csv", "*"])
                        .pick_file()
                {
                    match crate::scanner::services::load_services_file(&path) {
                        Ok(count) => {
                            app.set_status(
                                StatusLevel::Success,
                                format!("Loaded {count} services from {}", path.display()),
                            );
                        }
                        Err(err) => {
                            app.set_status(StatusLevel::Error, format!("Services DB error: {err}"));
                        }
                    }
                }
                if ui
                    .small_button("Reset")
                    .on_hover_text("Reset to built-in default services")
                    .clicked()
                {
                    crate::scanner::services::reset_services_to_default();
                    app.set_status(
                        StatusLevel::Success,
                        "Services database reset to built-in defaults".to_owned(),
                    );
                }
            });
        });
}
