use crate::domain::{yn, AncMode, EqPreset, LatencyAction, QualityPref, Snapshot};
use crate::rpc::HttpRpc;
use crate::service::DeviceService;
use anyhow::Result;
use eframe::egui;
use std::time::{Duration, Instant};

pub fn run(rpc_base: &str) -> Result<()> {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([520.0, 640.0])
            .with_title("ofb — OpenFreebuds"),
        ..Default::default()
    };
    let rpc = rpc_base.to_string();
    eframe::run_native(
        "ofb",
        options,
        Box::new(move |_cc| Ok(Box::new(OfbApp::new(rpc)))),
    )
    .map_err(|e| anyhow::anyhow!("gui failed: {e}"))
}

struct OfbApp {
    rpc_base: String,
    snap: Option<Snapshot>,
    status: String,
    last_refresh: Instant,
    auto: bool,
}

impl OfbApp {
    fn new(rpc_base: String) -> Self {
        let mut app = Self {
            rpc_base,
            snap: None,
            status: String::new(),
            last_refresh: Instant::now() - Duration::from_secs(10),
            auto: true,
        };
        app.refresh();
        app
    }

    fn service(&self) -> DeviceService<HttpRpc> {
        DeviceService::new(HttpRpc::new(&self.rpc_base))
    }

    fn refresh(&mut self) {
        match self.service().snapshot() {
            Ok(s) => {
                self.status = format!(
                    "ok · bat={}% · {}",
                    s.battery_pct().unwrap_or(-1),
                    s.anc_mode().unwrap_or_else(|| "?".into())
                );
                self.snap = Some(s);
            }
            Err(e) => self.status = format!("rpc error: {e:#}"),
        }
        self.last_refresh = Instant::now();
    }

    fn apply<F>(&mut self, f: F)
    where
        F: FnOnce(&DeviceService<HttpRpc>) -> Result<String>,
    {
        match f(&self.service()) {
            Ok(msg) => {
                self.status = msg;
                self.refresh();
            }
            Err(e) => self.status = format!("{e:#}"),
        }
    }
}

impl eframe::App for OfbApp {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        if self.auto && self.last_refresh.elapsed() > Duration::from_secs(2) {
            self.refresh();
        }

        egui::CentralPanel::default().show(ui, |ui| {
            ui.heading("OpenFreebuds");
            ui.label(format!("RPC  {}", self.rpc_base));
            ui.horizontal(|ui| {
                if ui.button("Refresh").clicked() {
                    self.refresh();
                }
                ui.checkbox(&mut self.auto, "auto 2s");
                if ui.button("Open docs").clicked() {
                    let _ = HttpRpc::new(&self.rpc_base).open_docs();
                }
            });
            ui.separator();
            ui.colored_label(egui::Color32::LIGHT_GREEN, &self.status);
            ui.separator();

            let Some(snap) = self.snap.clone() else {
                ui.label("No snapshot yet — is OpenFreebuds running?");
                return;
            };

            ui.group(|ui| {
                ui.strong("Battery");
                ui.label(format!(
                    "{}%  charging={}",
                    snap.battery_pct()
                        .map(|n| n.to_string())
                        .unwrap_or_else(|| "?".into()),
                    yn(snap.battery_charging())
                ));
            });

            ui.add_space(8.0);
            ui.group(|ui| {
                ui.strong("ANC");
                ui.horizontal_wrapped(|ui| {
                    for mode in AncMode::all() {
                        let selected = snap.anc_mode().as_deref() == Some(mode.as_rpc());
                        if ui.selectable_label(selected, mode.as_rpc()).clicked() {
                            self.apply(|svc| svc.set_anc(*mode));
                        }
                    }
                    if ui.button("next_mode").clicked() {
                        self.apply(|svc| svc.run_shortcut("next_mode"));
                    }
                });
            });

            ui.add_space(8.0);
            ui.group(|ui| {
                ui.strong("Equalizer");
                ui.horizontal_wrapped(|ui| {
                    for preset in EqPreset::all() {
                        let selected = snap.eq_preset().as_deref() == Some(preset.short());
                        if ui.selectable_label(selected, preset.short()).clicked() {
                            self.apply(|svc| svc.set_eq(*preset));
                        }
                    }
                });
            });

            ui.add_space(8.0);
            ui.group(|ui| {
                ui.strong("Quality / latency");
                ui.horizontal_wrapped(|ui| {
                    for q in QualityPref::all() {
                        let selected = snap.quality().as_deref() == Some(q.short());
                        if ui.selectable_label(selected, q.short()).clicked() {
                            self.apply(|svc| svc.set_quality(*q));
                        }
                    }
                    ui.separator();
                    ui.label(format!("latency={}", yn(snap.low_latency())));
                    if ui.button("toggle").clicked() {
                        self.apply(|svc| svc.set_latency(LatencyAction::Toggle));
                    }
                });
            });

            ui.add_space(8.0);
            ui.group(|ui| {
                ui.strong("Dual connect");
                ui.label(format!(
                    "enabled={}  preferred={}",
                    yn(snap.dual_enabled()),
                    snap.dual_preferred_label()
                ));
                egui::Grid::new("dual_grid").striped(true).show(ui, |ui| {
                    ui.label("addr");
                    ui.label("name");
                    ui.label("conn");
                    ui.label("play");
                    ui.end_row();
                    for d in snap.dual_devices() {
                        ui.monospace(&d.addr);
                        ui.label(&d.name);
                        ui.label(yn(d.connected));
                        ui.label(yn(d.playing));
                        ui.end_row();
                    }
                });
            });

            ui.add_space(8.0);
            ui.group(|ui| {
                ui.strong("Shortcuts");
                ui.horizontal_wrapped(|ui| {
                    for name in [
                        "connect",
                        "disconnect",
                        "toggle_connect",
                        "show_main_window",
                        "enable_low_latency",
                    ] {
                        if ui.button(name).clicked() {
                            self.apply(|svc| svc.run_shortcut(name));
                        }
                    }
                });
            });
        });

        ui.ctx().request_repaint_after(Duration::from_millis(200));
    }
}
