//! Single-line, width-aware status bar. The counters are scanner snapshots,
//! not the visible or stored result rows.
use std::time::Instant;

use egui::{FontId, Ui};

use super::{scan_progress::Phase, theme, workspace::Language};
use crate::app::{App, StatusLevel};

pub fn rate_text(lang: Language, rate: Option<f64>) -> String {
    match rate {
        Some(rate) => format!("{rate:.1} {}", lang.text("probes/s", "пров./с")),
        None => format!("— {}", lang.text("probes/s", "пров./с")),
    }
}

pub fn eta_text(lang: Language, seconds: Option<f64>) -> String {
    let value = seconds.map_or_else(
        || "—".to_owned(),
        |seconds| format!("{:.0} {}", seconds.ceil(), lang.text("s", "с")),
    );
    format!("{} {value}", lang.text("ETA", "Осталось"))
}

fn phase_text(lang: Language, phase: Phase) -> &'static str {
    match phase {
        Phase::Ready => lang.text("Ready", "Готово"),
        Phase::Preparing => lang.text("Preparing", "Подготовка"),
        Phase::Scanning => lang.text("Scanning", "Сканирование"),
        Phase::Stopping => lang.text("Stopping", "Остановка"),
        Phase::Completed => lang.text("Completed", "Завершено"),
        Phase::Cancelled => lang.text("Cancelled", "Отменено"),
        Phase::Failed => lang.text("Scan failed", "Ошибка сканирования"),
    }
}

// Keep the leftmost (highest priority) segments; removing a long low-priority
// segment must never make a still lower-priority segment jump ahead.
fn fit_prefix(widths: impl IntoIterator<Item = f32>, available: f32, gap: f32) -> usize {
    let mut used = 0.0;
    let mut count = 0;
    for width in widths {
        let next = used + if count == 0 { 0.0 } else { gap } + width;
        if next > available {
            break;
        }
        used = next;
        count += 1;
    }
    count
}

fn segments(app: &App, now: Instant) -> Vec<String> {
    let lang = app.workspace.language;
    let metrics = app
        .scan_progress
        .rate_eta(now, app.done_probes, app.total_probes);
    let phase = app.scan_progress.phase;
    let counts = app.probe_counts;
    let percent = if app.total_probes == 0 || phase == Phase::Preparing {
        "—".to_owned()
    } else {
        format!("{:.1}%", app.progress_fraction() * 100.0)
    };
    let state = if app.status_level == StatusLevel::Error && phase != Phase::Failed {
        format!(
            "{} · {}",
            phase_text(lang, phase),
            lang.text("Action error", "Ошибка действия")
        )
    } else {
        phase_text(lang, phase).to_owned()
    };
    vec![
        state,
        format!("{}/{} ({percent})", app.done_probes, app.total_probes),
        rate_text(lang, metrics.rate),
        eta_text(lang, metrics.eta_seconds),
        format!("{} {}", lang.text("Open", "Открыто"), counts.open),
        format!("open|filtered {}", counts.open_filtered),
        format!("{} {}", lang.text("Closed", "Закрыто"), counts.refused),
        format!("{} {}", lang.text("Timeout", "Тайм-аут"), counts.timed_out),
        format!(
            "{} {}",
            lang.text("Unreachable", "Недоступно"),
            counts.unreachable
        ),
        format!("{} {}", lang.text("Errors", "Ошибки"), counts.errors),
        format!(
            "{} {}",
            lang.text("Stored", "Сохранено"),
            app.results().len()
        ),
    ]
}

fn render(app: &App, ui: &mut Ui, now: Instant) -> usize {
    let lang = app.workspace.language;
    let labels = segments(app, now);
    let neutral = ui.visuals().text_color();
    let colors = [
        if app.status_level == StatusLevel::Error {
            theme::error(ui)
        } else {
            match app.scan_progress.phase {
                Phase::Ready | Phase::Cancelled => neutral,
                Phase::Preparing | Phase::Scanning => theme::accent(ui),
                Phase::Stopping => theme::warning(ui),
                Phase::Completed => theme::success(ui),
                Phase::Failed => theme::error(ui),
            }
        },
        neutral,
        neutral,
        neutral,
        theme::success(ui),
        theme::warning(ui),
        neutral,
        neutral,
        neutral,
        theme::error(ui),
        neutral,
    ];
    let font = FontId::proportional(super::tokens::current(ui).status_font);
    let galleys: Vec<_> = labels
        .iter()
        .zip(colors)
        .map(|(label, color)| {
            ui.painter()
                .layout_no_wrap(label.clone(), font.clone(), color)
        })
        .collect();
    let count = fit_prefix(
        galleys.iter().map(|galley| galley.size().x),
        ui.available_width(),
        ui.spacing().item_spacing.x,
    )
    .max(1);
    let details = format!(
        "{}\n{}\n{}\n{}",
        labels.join(" · "),
        lang.text(
            "Rate: completed probes received by UI in the last 5 s; ETA is an estimate.",
            "Скорость: завершённые проверки, полученные UI за последние 5 с; время — оценка.",
        ),
        lang.text(
            "Closed = refused; unreachable and errors are separate. Preparing total is provisional (DNS).",
            "Закрыто = отказ; недоступность и ошибки отдельно. При подготовке объём предварительный (DNS).",
        ),
        app.status,
    );

    ui.horizontal(|ui| {
        for (index, galley) in galleys.into_iter().take(count).enumerate() {
            let response = ui.add(egui::Label::new(galley).truncate());
            if index == 0 {
                response.on_hover_text(&details);
            }
        }
    });
    count
}

pub fn show(app: &App, ui: &mut Ui) {
    egui::Panel::bottom("workspace_status")
        .resizable(false)
        .show(ui, |ui| {
            render(app, ui, Instant::now());
        });
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::scanner::ProbeCounts;
    use crate::ui::theme::{Appearance, Palette, Theme};

    #[test]
    fn priority_fit_is_a_prefix_and_reserves_spacing() {
        let widths = [100.0, 80.0, 60.0, 20.0];
        assert_eq!(fit_prefix(widths, 315.0, 5.0), 4);
        assert_eq!(fit_prefix(widths, 254.0, 5.0), 3);
        assert_eq!(fit_prefix(widths, 190.0, 5.0), 2);
        assert_eq!(fit_prefix(widths, 99.0, 5.0), 0);
    }

    #[test]
    fn outcomes_are_not_conflated_and_preparation_is_provisional() {
        let now = Instant::now();
        let mut app = App::default_state();
        app.scan_progress.prepare();
        app.total_probes = 500;
        assert_eq!(segments(&app, now)[1], "0/500 (—)");
        app.scan_progress.begin(now);
        app.total_probes = 10;
        app.done_probes = 7;
        app.probe_counts = ProbeCounts {
            open: 1,
            open_filtered: 2,
            refused: 3,
            timed_out: 1,
            unreachable: 0,
            errors: 0,
        };
        let labels = segments(&app, now);
        assert_eq!(labels[1], "7/10 (70.0%)");
        assert_eq!(labels[3], "ETA —");
        assert_eq!(
            &labels[4..8],
            ["Open 1", "open|filtered 2", "Closed 3", "Timeout 1"]
        );
        app.workspace.language = Language::Russian;
        let labels = segments(&app, now);
        assert_eq!(labels[3], "Осталось —");
        assert_eq!(labels[6], "Закрыто 3");
    }

    #[test]
    fn status_renders_one_line_at_supported_widths_in_all_appearances() {
        let mut app = App::default_state();
        let now = Instant::now();
        app.scan_progress.begin(now);
        app.done_probes = 100_000;
        app.total_probes = 200_000;
        app.probe_counts = ProbeCounts {
            open: 50_000,
            open_filtered: 20_000,
            refused: 20_000,
            timed_out: 10_000,
            unreachable: 0,
            errors: 0,
        };
        app.scan_progress
            .observe(now + std::time::Duration::from_secs(1), app.done_probes);
        for language in [Language::English, Language::Russian] {
            app.workspace.language = language;
            for theme in [Theme::Light, Theme::Dark] {
                for palette in Palette::ALL {
                    let ctx = egui::Context::default();
                    crate::ui::theme::apply_appearance(
                        &ctx,
                        Appearance {
                            theme,
                            palette,
                            ..Default::default()
                        },
                    );
                    let mut previous = 0;
                    for width in [880.0, 1180.0, 1920.0] {
                        let input = egui::RawInput {
                            screen_rect: Some(egui::Rect::from_min_size(
                                egui::Pos2::ZERO,
                                egui::vec2(width, 560.0),
                            )),
                            ..Default::default()
                        };
                        let mut output = ctx.run_ui(input, |ui| {
                            let before = ui.available_width();
                            let start_y = ui.cursor().min.y;
                            let count = render(&app, ui, now + std::time::Duration::from_secs(1));
                            assert!(count >= 4 && count >= previous);
                            assert!(ui.cursor().min.y - start_y < 40.0);
                            assert!(ui.min_rect().width() <= before + 1.0);
                            previous = count;
                        });
                        output.textures_delta.clear();
                    }
                    assert_eq!(previous, 11);
                }
            }
        }
    }
}
