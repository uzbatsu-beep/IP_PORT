//! Explicit, isolated Windows backend acceptance tool. No automatic probes.
use std::collections::HashSet;
use std::net::{IpAddr, Ipv6Addr};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{Receiver, Sender, TryRecvError, channel};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use serde::Serialize;

use ip_port_scanner::discovery::{
    ActiveOutcome, ActiveRequest, ContextRegistry, NpcapRuntime, RouteQuery, ScopedIp,
    apply_active, windows,
};
use ip_port_scanner::hosts::{HostStore, Limits, SessionId};

#[derive(Clone, Copy, Debug)]
enum Action {
    Inspect,
    Probe,
    Series,
}

struct Input {
    target: String,
    source: String,
    timeout_ms: u64,
    count: u32,
    interval_ms: u64,
}

#[derive(Clone, Serialize)]
struct Sample {
    outcome: &'static str,
    call_ms: u128,
    mac: Option<String>,
    presence: Option<String>,
    interface_index: u32,
    adapter_luid: u64,
    compartment: u32,
    source: String,
    destination: String,
    adapter_mac: String,
    npcap_version: String,
}

#[derive(Clone, Serialize)]
struct Statistics {
    replies: usize,
    timeouts: usize,
    cancelled: usize,
    mac_conflict: bool,
    context_changed: bool,
    min_ms: Option<u128>,
    avg_ms: Option<f64>,
    max_ms: Option<u128>,
    p95_ms: Option<u128>,
}

fn statistics(samples: &[Sample]) -> Statistics {
    let mut times: Vec<_> = samples
        .iter()
        .filter(|s| s.outcome != "Cancelled")
        .map(|s| s.call_ms)
        .collect();
    times.sort_unstable();
    let count = times.len();
    let macs: HashSet<_> = samples.iter().filter_map(|s| s.mac.as_ref()).collect();
    let contexts: HashSet<_> = samples
        .iter()
        .map(|s| {
            (
                s.compartment,
                s.adapter_luid,
                s.interface_index,
                &s.source,
                &s.destination,
                &s.adapter_mac,
            )
        })
        .collect();
    Statistics {
        replies: samples.iter().filter(|s| s.outcome == "Reply").count(),
        timeouts: samples.iter().filter(|s| s.outcome == "TimedOut").count(),
        cancelled: samples.iter().filter(|s| s.outcome == "Cancelled").count(),
        mac_conflict: macs.len() > 1 && contexts.len() == 1,
        context_changed: contexts.len() > 1,
        min_ms: times.first().copied(),
        avg_ms: (count != 0).then(|| times.iter().map(|&t| t as f64).sum::<f64>() / count as f64),
        max_ms: times.last().copied(),
        p95_ms: (count * 95)
            .div_ceil(100)
            .checked_sub(1)
            .and_then(|i| times.get(i))
            .copied(),
    }
}

#[derive(Clone, Serialize)]
struct RunRecord {
    action: String,
    target: String,
    source: String,
    timeout_ms: u64,
    requested: u32,
    interval_ms: u64,
    started_unix_ms: Option<u128>,
    elapsed_ms: u128,
    cancel_requested: bool,
    cancel_to_finish_ms: Option<u128>,
    error: Option<String>,
    samples: Vec<Sample>,
    stats: Statistics,
}

#[derive(Serialize)]
struct ReportSnapshot {
    schema: &'static str,
    version: &'static str,
    build_sha: &'static str,
    exported_unix_ms: Option<u128>,
    runs: Vec<RunRecord>,
    log: String,
}

fn unix_ms() -> Option<u128> {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .ok()
        .map(|d| d.as_millis())
}

fn build_sha() -> &'static str {
    option_env!("IP_PORT_BUILD_SHA").unwrap_or("unknown (not supplied at build)")
}

fn report_header() -> String {
    format!(
        "IP_PORT {} / B.6.1 QA Preview 2\nBuild SHA: {}\n",
        env!("CARGO_PKG_VERSION"),
        build_sha()
    )
}

enum Event {
    Line(String),
    Finished(Box<RunRecord>, Instant),
}

struct Worker {
    rx: Receiver<Event>,
    cancel: Arc<AtomicBool>,
    started: Instant,
    cancel_at: Option<Instant>,
}

#[derive(Default)]
struct QaApp {
    target: String,
    source: String,
    timeout_ms: u64,
    report: String,
    worker: Option<Worker>,
    count: u32,
    interval_ms: u64,
    runs: Vec<RunRecord>,
    save_rx: Option<Receiver<String>>,
    save_status: String,
}

fn parse_ip(text: &str) -> Result<ScopedIp, String> {
    let text = text.trim();
    if let Some((address, zone)) = text.split_once('%') {
        let ip: Ipv6Addr = address.parse().map_err(|_| "Invalid IPv6 address")?;
        let scope_id: u32 = zone
            .parse()
            .map_err(|_| "Use a numeric IPv6 interface index")?;
        if scope_id == 0 {
            return Err("IPv6 zone must be nonzero".into());
        }
        Ok(ScopedIp {
            ip: IpAddr::V6(ip),
            scope_id,
        })
    } else {
        let ip: IpAddr = text.parse().map_err(|_| "Enter a literal IP address")?;
        Ok(ScopedIp { ip, scope_id: 0 })
    }
}

fn emit(tx: &Sender<Event>, message: String) {
    let _ = tx.send(Event::Line(message));
}

fn mac_text(bytes: &[u8]) -> String {
    if bytes.is_empty() {
        return "—".into();
    }
    bytes
        .iter()
        .map(|b| format!("{b:02X}"))
        .collect::<Vec<_>>()
        .join(":")
}

fn execute(
    action: Action,
    input: &Input,
    tx: &Sender<Event>,
    cancel: &AtomicBool,
) -> Result<Option<Sample>, String> {
    let adapters = windows::adapters().map_err(|e| format!("Adapters: {e:?}"))?;
    emit(tx, format!("Windows adapters: {}", adapters.len()));
    if matches!(action, Action::Inspect) {
        for adapter in &adapters {
            if cancel.load(Ordering::Acquire) {
                return Ok(None);
            }
            emit(
                tx,
                format!(
                    "Adapter: {} | key={:?} | IPv4 index={} | IPv6 index={} | MAC={} | status={} | IP={:?}",
                    adapter.friendly_name,
                    adapter.key,
                    adapter.ipv4_index,
                    adapter.ipv6_index,
                    mac_text(&adapter.physical_address),
                    adapter.oper_status,
                    adapter.addresses
                ),
            );
        }
        match windows::neighbors(&adapters) {
            Ok(cache) => {
                emit(
                    tx,
                    format!(
                        "Neighbor cache: {} rows, {} omitted",
                        cache.observations.len(),
                        cache.omitted
                    ),
                );
                emit(tx, format!("Omissions: {:?}", cache.omissions));
                for row in cache.observations.iter().take(256) {
                    emit(
                        tx,
                        format!(
                            "Cache: {:?} | interface={} | MAC={} | state={:?}",
                            row.address, row.interface_index, row.mac, row.state
                        ),
                    );
                }
                if cache.observations.len() > 256 {
                    emit(tx, "Cache display capped at 256 rows".into());
                }
            }
            Err(error) => emit(tx, format!("Neighbor cache error: {error:?}")),
        }
    }
    if cancel.load(Ordering::Acquire) {
        return Ok(None);
    }
    let mut runtime = NpcapRuntime::load().map_err(|e| format!("Npcap: {e:?}"))?;
    emit(tx, format!("Npcap: {}", runtime.version()));
    if matches!(action, Action::Inspect) {
        let devices = runtime
            .devices()
            .map_err(|e| format!("Npcap devices: {e:?}"))?;
        emit(tx, format!("Npcap devices: {}", devices.len()));
        for device in devices.iter().take(128) {
            emit(tx, format!("Capture device: {device:?}"));
        }
        return Ok(None);
    }
    let destination = parse_ip(&input.target)?;
    let source = if input.source.trim().is_empty() {
        None
    } else {
        Some(parse_ip(&input.source)?)
    };
    let route = windows::best_route(
        &adapters,
        RouteQuery {
            destination,
            source,
            adapter: None,
        },
    )
    .map_err(|e| format!("Route: {e:?}"))?;
    emit(tx, format!("Route: {route:?}"));
    let adapter = adapters
        .iter()
        .find(|a| a.key == route.adapter)
        .ok_or("Route adapter missing")?;
    emit(
        tx,
        format!(
            "Selected adapter: {} | MAC={} | IPv4 index={} | IPv6 index={} | addresses={:?}",
            adapter.friendly_name,
            mac_text(&adapter.physical_address),
            adapter.ipv4_index,
            adapter.ipv6_index,
            adapter.addresses
        ),
    );
    let request = ActiveRequest::new(
        adapter,
        route,
        &HashSet::from([destination.ip]),
        &HashSet::new(),
    )
    .map_err(|e| format!("Scope validation: {e:?}"))?;
    emit(
        tx,
        format!(
            "Explicit target: {:?}, timeout={} ms",
            destination, input.timeout_ms
        ),
    );
    let start = Instant::now();
    let outcome = runtime
        .probe_neighbor(request, Duration::from_millis(input.timeout_ms), cancel)
        .map_err(|e| format!("Active probe: {e:?}"))?;
    let call_ms = start.elapsed().as_millis();
    let mut sample = Sample {
        outcome: "Cancelled",
        call_ms,
        mac: None,
        presence: None,
        interface_index: route.interface_index,
        adapter_luid: route.adapter.luid,
        compartment: route.adapter.compartment,
        source: format!("{:?}", route.source),
        destination: format!("{:?}", route.destination),
        adapter_mac: mac_text(&adapter.physical_address),
        npcap_version: runtime.version().to_owned(),
    };
    if cancel.load(Ordering::Acquire) || outcome == ActiveOutcome::Cancelled {
        emit(
            tx,
            format!("Outcome: Cancelled; total probe call: {call_ms} ms"),
        );
        emit(tx, "Cancelled: no evidence committed".into());
        return Ok(Some(sample));
    }
    let (status, mac) = match outcome {
        ActiveOutcome::Reply(mac) => ("Reply", Some(mac.to_string())),
        ActiveOutcome::TimedOut => ("TimedOut", None),
        ActiveOutcome::Cancelled => ("Cancelled", None),
    };
    emit(
        tx,
        format!(
            "Outcome: {status}; MAC={}; total probe call: {call_ms} ms",
            mac.as_deref().unwrap_or("—")
        ),
    );
    let mut contexts = ContextRegistry::new(1);
    let mut hosts = HostStore::new(SessionId(1), Limits::default());
    let id = apply_active(request, outcome, &mut contexts, &mut hosts, 0)
        .map_err(|e| format!("HostStore: {e:?}"))?;
    let presence = id.and_then(|id| hosts.resolve(id)).map(|record| {
        emit(
            tx,
            format!(
                "HostStore: {:?}; presence={:?}",
                record.key(),
                record.presence()
            ),
        );
        format!("{:?}", record.presence())
    });
    sample.outcome = status;
    sample.mac = mac;
    sample.presence = presence;
    Ok(Some(sample))
}

fn run_action(
    action: Action,
    input: Input,
    tx: &Sender<Event>,
    cancel: &AtomicBool,
    started: Instant,
) {
    let started_unix_ms = unix_ms();
    let requested = match action {
        Action::Inspect => 0,
        Action::Probe => 1,
        Action::Series => input.count.clamp(1, 1000),
    };
    let mut samples = Vec::new();
    let mut error = None;
    for i in 0..requested.max(1) {
        if cancel.load(Ordering::Acquire) {
            break;
        }
        if i > 0 {
            let until = Instant::now() + Duration::from_millis(input.interval_ms);
            while Instant::now() < until && !cancel.load(Ordering::Acquire) {
                std::thread::sleep(Duration::from_millis(5));
            }
            if cancel.load(Ordering::Acquire) {
                break;
            }
        }
        if requested > 0 {
            emit(tx, format!("Probe {}/{}", i + 1, requested));
        }
        match execute(action, &input, tx, cancel) {
            Ok(Some(sample)) => samples.push(sample),
            Ok(None) => {}
            Err(message) => {
                emit(tx, format!("ERROR: {message}"));
                error = Some(message);
                break;
            }
        }
    }
    let finished = Instant::now();
    let record = RunRecord {
        action: format!("{action:?}"),
        target: input.target,
        source: input.source,
        timeout_ms: input.timeout_ms,
        requested,
        interval_ms: input.interval_ms,
        started_unix_ms,
        elapsed_ms: finished.duration_since(started).as_millis(),
        cancel_requested: cancel.load(Ordering::Acquire),
        cancel_to_finish_ms: None,
        error,
        stats: statistics(&samples),
        samples,
    };
    let _ = tx.send(Event::Finished(Box::new(record), finished));
}

impl QaApp {
    fn start(&mut self, action: Action) {
        if self.worker.is_some() || self.save_rx.is_some() {
            return;
        }
        if self.runs.len() >= 32 || self.report.len() >= 2_000_000 {
            self.save_status = "Save and clear the report before starting another run".into();
            return;
        }
        let input = Input {
            target: self.target.clone(),
            source: self.source.clone(),
            timeout_ms: self.timeout_ms,
            count: self.count,
            interval_ms: self.interval_ms,
        };
        let (tx, rx) = channel();
        let cancel = Arc::new(AtomicBool::new(false));
        let flag = Arc::clone(&cancel);
        let started = Instant::now();
        self.report.push_str(&format!(
            "\n--- {action:?} ---\nStart UTC unix ms: {:?}\n",
            unix_ms()
        ));
        let result = std::thread::Builder::new()
            .name("backend-qa".into())
            .spawn(move || run_action(action, input, &tx, &flag, started));
        match result {
            Ok(_) => {
                self.worker = Some(Worker {
                    rx,
                    cancel,
                    started,
                    cancel_at: None,
                })
            }
            Err(error) => self
                .report
                .push_str(&format!("Worker start error: {error}\n")),
        }
    }

    fn poll(&mut self) {
        let mut finished = false;
        if let Some(worker) = &self.worker {
            loop {
                match worker.rx.try_recv() {
                    Ok(Event::Line(line)) => {
                        self.report.push_str(&line);
                        self.report.push('\n');
                    }
                    Ok(Event::Finished(mut run, finished_at)) => {
                        if run.cancel_requested {
                            run.cancel_to_finish_ms = worker.cancel_at.and_then(|at| {
                                finished_at
                                    .checked_duration_since(at)
                                    .map(|d| d.as_millis())
                            });
                        }
                        self.report.push_str(&format!(
                            "Finished in {} ms; cancel requested={}; cancel-to-finish={:?} ms\n",
                            run.elapsed_ms, run.cancel_requested, run.cancel_to_finish_ms
                        ));
                        self.report.push_str(&format!(
                            "Samples: {}/{}; Reply={} Timeout={} Cancelled={} Errors={} MAC conflict={} Context changed={}\nMin={:?} Avg={:?} Max={:?} P95={:?} ms\n",
                            run.samples.len(), run.requested, run.stats.replies, run.stats.timeouts,
                            run.stats.cancelled, if run.error.is_some() { 1 } else { 0 }, run.stats.mac_conflict, run.stats.context_changed,
                            run.stats.min_ms, run.stats.avg_ms, run.stats.max_ms, run.stats.p95_ms
                        ));
                        self.runs.push(*run);
                    }
                    Err(TryRecvError::Empty) => break,
                    Err(TryRecvError::Disconnected) => {
                        finished = true;
                        break;
                    }
                }
            }
        }
        if finished {
            self.worker = None;
        }
        if let Some(rx) = &self.save_rx {
            match rx.try_recv() {
                Ok(status) => {
                    self.save_status = status;
                    self.save_rx = None;
                }
                Err(TryRecvError::Disconnected) => {
                    self.save_status = "Save worker disconnected".into();
                    self.save_rx = None;
                }
                Err(TryRecvError::Empty) => {}
            }
        }
    }

    fn save(&mut self, json: bool) {
        if self.worker.is_some() || self.save_rx.is_some() {
            return;
        }
        let extension = if json { "json" } else { "txt" };
        let Some(path) = rfd::FileDialog::new()
            .add_filter("QA report", &[extension])
            .set_file_name(format!("ip_port_backend_qa.{extension}"))
            .save_file()
        else {
            return;
        };
        let snapshot = ReportSnapshot {
            schema: "ip-port-backend-qa/v1",
            version: env!("CARGO_PKG_VERSION"),
            build_sha: build_sha(),
            exported_unix_ms: unix_ms(),
            runs: if json { self.runs.clone() } else { Vec::new() },
            log: self.report.clone(),
        };
        let (tx, rx) = channel();
        let result = std::thread::Builder::new()
            .name("qa-report-save".into())
            .spawn(move || {
                let bytes = if json {
                    serde_json::to_vec_pretty(&snapshot).map_err(|e| e.to_string())
                } else {
                    Ok(snapshot.log.into_bytes())
                };
                let status = match bytes
                    .and_then(|bytes| std::fs::write(&path, bytes).map_err(|e| e.to_string()))
                {
                    Ok(()) => format!("Saved: {}", path.display()),
                    Err(error) => format!("Save failed: {error}"),
                };
                let _ = tx.send(status);
            });
        match result {
            Ok(_) => {
                self.save_status = "Saving report...".into();
                self.save_rx = Some(rx);
            }
            Err(error) => self.save_status = format!("Save worker start error: {error}"),
        }
    }
}

impl eframe::App for QaApp {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        self.poll();
        let ctx = ui.ctx().clone();
        egui::CentralPanel::default().show(ui, |ui| {
            ui.heading("IP_PORT — Windows Backend QA");
            ui.label("B.6.1 / DEC-027 — explicit single-target test or series; no automatic scan.");
            ui.label("Use only a local network and devices you are authorized to test.");
            ui.separator();
            let idle = self.worker.is_none() && self.save_rx.is_none();
            ui.add_enabled_ui(idle, |ui| {
                ui.horizontal(|ui| {
                    ui.label("Target IP (IPv6: address%index)");
                    ui.text_edit_singleline(&mut self.target);
                });
                ui.horizontal(|ui| {
                    ui.label("Source IP (blank = Auto)");
                    ui.text_edit_singleline(&mut self.source);
                });
                ui.add(egui::Slider::new(&mut self.timeout_ms, 50..=5000).text("Timeout ms"));
                ui.add(egui::Slider::new(&mut self.count, 1..=1000).text("Series count"));
                ui.add(egui::Slider::new(&mut self.interval_ms, 50..=1000).text("Interval ms"));
                ui.horizontal(|ui| {
                    if ui.button("Inspect adapters / cache / Npcap").clicked() {
                        self.start(Action::Inspect);
                    }
                    if ui
                        .add_enabled(
                            !self.target.trim().is_empty(),
                            egui::Button::new("Probe one ARP/NDP target"),
                        )
                        .clicked()
                    {
                        self.start(Action::Probe);
                    }
                    if ui
                        .add_enabled(
                            !self.target.trim().is_empty(),
                            egui::Button::new("Start series"),
                        )
                        .clicked()
                    {
                        self.start(Action::Series);
                    }
                });
            });
            ui.horizontal(|ui| {
                if let Some(worker) = &mut self.worker {
                    if ui
                        .add_enabled(worker.cancel_at.is_none(), egui::Button::new("Cancel"))
                        .clicked()
                    {
                        worker.cancel_at = Some(Instant::now());
                        worker.cancel.store(true, Ordering::Release);
                    }
                    ui.label(format!(
                        "Worker elapsed: {:.2} s",
                        worker.started.elapsed().as_secs_f32()
                    ));
                    if worker.cancel.load(Ordering::Acquire) {
                        ui.label("Cancellation requested; waiting for native call");
                    }
                }
                if ui.button("Copy report").clicked() {
                    ctx.copy_text(self.report.clone());
                }
                if ui
                    .add_enabled(idle, egui::Button::new("Clear report"))
                    .clicked()
                {
                    self.report = report_header();
                    self.runs.clear();
                    self.save_status.clear();
                }
                if ui
                    .add_enabled(idle, egui::Button::new("Save TXT"))
                    .clicked()
                {
                    self.save(false);
                }
                if ui
                    .add_enabled(idle, egui::Button::new("Save JSON"))
                    .clicked()
                {
                    self.save(true);
                }
            });
            ui.label(&self.save_status);
            ui.separator();
            egui::ScrollArea::vertical()
                .stick_to_bottom(true)
                .show(ui, |ui| {
                    ui.add(
                        egui::Label::new(egui::RichText::new(&self.report).monospace())
                            .selectable(true),
                    );
                });
        });
        if self.worker.is_some() || self.save_rx.is_some() {
            ctx.request_repaint_after(Duration::from_millis(50));
        }
    }
}

impl Drop for QaApp {
    fn drop(&mut self) {
        if let Some(worker) = &self.worker {
            worker.cancel.store(true, Ordering::Release);
        }
    }
}

pub fn run() -> eframe::Result<()> {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([900.0, 640.0])
            .with_title("IP_PORT Backend QA"),
        ..Default::default()
    };
    eframe::run_native(
        "IP_PORT Backend QA",
        options,
        Box::new(|_| {
            Ok(Box::new(QaApp {
                timeout_ms: 1000,
                report: report_header(),
                target: String::new(),
                source: String::new(),
                worker: None,
                count: 10,
                interval_ms: 100,
                runs: Vec::new(),
                save_rx: None,
                save_status: String::new(),
            }))
        }),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn statistics_preserve_timeouts_and_exclude_cancelled() {
        let mut samples = Vec::new();
        for (outcome, call_ms, mac) in [
            ("Reply", 10, Some("00:01:02:03:04:05")),
            ("Reply", 20, Some("00:01:02:03:04:06")),
            ("TimedOut", 1000, None),
            ("Cancelled", 300, None),
        ] {
            samples.push(Sample {
                outcome,
                call_ms,
                mac: mac.map(str::to_owned),
                presence: None,
                interface_index: 1,
                adapter_luid: 1,
                compartment: 1,
                source: String::new(),
                destination: String::new(),
                adapter_mac: String::new(),
                npcap_version: String::new(),
            });
        }
        let stats = statistics(&samples);
        assert_eq!((stats.replies, stats.timeouts, stats.cancelled), (2, 1, 1));
        assert_eq!(stats.min_ms, Some(10));
        assert_eq!(stats.max_ms, Some(1000));
        assert_eq!(stats.p95_ms, Some(1000));
        assert!(stats.mac_conflict);
        assert!(!stats.context_changed);
        samples[1].adapter_luid = 2;
        assert!(statistics(&samples).context_changed);
        assert!(!statistics(&samples).mac_conflict);
        assert_eq!(statistics(&[]).avg_ms, None);
        assert_eq!(statistics(&[]).p95_ms, None);
    }

    #[test]
    fn mac_format_is_hex() {
        assert_eq!(mac_text(&[80, 255, 32, 45, 170, 217]), "50:FF:20:2D:AA:D9");
    }
}
