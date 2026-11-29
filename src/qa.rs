//! Explicit, isolated Windows backend acceptance tool. No automatic probes.
use std::collections::HashSet;
use std::net::{IpAddr, Ipv6Addr};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{Receiver, Sender, TryRecvError, channel};
use std::time::{Duration, Instant};

use ip_port_scanner::discovery::{
    ActiveOutcome, ActiveRequest, ContextRegistry, NpcapRuntime, RouteQuery, ScopedIp,
    apply_active, windows,
};
use ip_port_scanner::hosts::{HostStore, Limits, SessionId};

#[derive(Clone, Copy, Debug)]
enum Action {
    Inspect,
    Probe,
}

struct Input {
    target: String,
    source: String,
    timeout_ms: u64,
}

struct Worker {
    rx: Receiver<String>,
    cancel: Arc<AtomicBool>,
    started: Instant,
}

#[derive(Default)]
struct QaApp {
    target: String,
    source: String,
    timeout_ms: u64,
    report: String,
    worker: Option<Worker>,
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

fn emit(tx: &Sender<String>, message: String) {
    let _ = tx.send(message);
}

fn execute(
    action: Action,
    input: Input,
    tx: &Sender<String>,
    cancel: &AtomicBool,
) -> Result<(), String> {
    let adapters = windows::adapters().map_err(|e| format!("Adapters: {e:?}"))?;
    emit(tx, format!("Windows adapters: {}", adapters.len()));
    if matches!(action, Action::Inspect) {
        for adapter in &adapters {
            if cancel.load(Ordering::Acquire) {
                return Ok(());
            }
            emit(
                tx,
                format!(
                    "Adapter: {} | key={:?} | IPv4 index={} | IPv6 index={} | MAC={:02X?} | status={} | IP={:?}",
                    adapter.friendly_name,
                    adapter.key,
                    adapter.ipv4_index,
                    adapter.ipv6_index,
                    adapter.physical_address,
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
                for row in cache.observations.iter().take(256) {
                    emit(tx, format!("Cache: {row:?}"));
                }
                if cache.observations.len() > 256 {
                    emit(tx, "Cache display capped at 256 rows".into());
                }
            }
            Err(error) => emit(tx, format!("Neighbor cache error: {error:?}")),
        }
    }
    if cancel.load(Ordering::Acquire) {
        return Ok(());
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
        return Ok(());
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
    emit(
        tx,
        format!(
            "Outcome: {outcome:?}; total probe call: {} ms",
            start.elapsed().as_millis()
        ),
    );
    if cancel.load(Ordering::Acquire) || outcome == ActiveOutcome::Cancelled {
        emit(tx, "Cancelled: no evidence committed".into());
        return Ok(());
    }
    let mut contexts = ContextRegistry::new(1);
    let mut hosts = HostStore::new(SessionId(1), Limits::default());
    let id = apply_active(request, outcome, &mut contexts, &mut hosts, 0)
        .map_err(|e| format!("HostStore: {e:?}"))?;
    if let Some(record) = id.and_then(|id| hosts.resolve(id)) {
        emit(
            tx,
            format!(
                "HostStore: {:?}; presence={:?}",
                record.key(),
                record.presence()
            ),
        );
    }
    Ok(())
}

impl QaApp {
    fn start(&mut self, action: Action) {
        if self.worker.is_some() {
            return;
        }
        let input = Input {
            target: self.target.clone(),
            source: self.source.clone(),
            timeout_ms: self.timeout_ms,
        };
        let (tx, rx) = channel();
        let cancel = Arc::new(AtomicBool::new(false));
        let flag = Arc::clone(&cancel);
        let started = Instant::now();
        self.report.push_str(&format!("\n--- {action:?} ---\n"));
        let result = std::thread::Builder::new()
            .name("backend-qa".into())
            .spawn(move || {
                if let Err(error) = execute(action, input, &tx, &flag) {
                    emit(&tx, format!("ERROR: {error}"));
                }
                emit(
                    &tx,
                    format!(
                        "Finished in {} ms; cancel requested={}",
                        started.elapsed().as_millis(),
                        flag.load(Ordering::Acquire)
                    ),
                );
            });
        match result {
            Ok(_) => {
                self.worker = Some(Worker {
                    rx,
                    cancel,
                    started,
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
                    Ok(line) => {
                        self.report.push_str(&line);
                        self.report.push('\n');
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
    }
}

impl eframe::App for QaApp {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        self.poll();
        let ctx = ui.ctx().clone();
        egui::CentralPanel::default().show(ui, |ui| {
            ui.heading("IP_PORT — Windows Backend QA");
            ui.label("B.6 / DEC-026 — explicit single-target test; no automatic scan.");
            ui.label("Use only a local network and devices you are authorized to test.");
            ui.separator();
            let idle = self.worker.is_none();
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
                });
            });
            ui.horizontal(|ui| {
                if let Some(worker) = &self.worker {
                    if ui.button("Cancel").clicked() {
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
                    self.report.clear();
                }
            });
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
        if self.worker.is_some() {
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
                report: format!(
                    "IP_PORT {} / B.6 acceptance mode\n",
                    env!("CARGO_PKG_VERSION")
                ),
                target: String::new(),
                source: String::new(),
                worker: None,
            }))
        }),
    )
}
