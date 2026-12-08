use std::sync::{Arc, Mutex};
use std::time::Duration;

use eframe::egui;

use super::dashboard_tab::render_dashboard_tab;
use super::ports_tab::{render_ports_tab, PortsTabState};
use super::processes_tab::{render_processes_tab, ProcessTabState};
use crate::telemetry::SystemSnapshot;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum ActiveTab {
    Dashboard,
    Processes,
    Ports,
}

pub struct SysPulseApp {
    shared_snapshot: Arc<Mutex<SystemSnapshot>>,
    cached_snapshot: SystemSnapshot,
    active_tab: ActiveTab,
    paused: bool,
    process_state: ProcessTabState,
    ports_state: PortsTabState,
}

impl SysPulseApp {
    pub fn new(shared_snapshot: Arc<Mutex<SystemSnapshot>>) -> Self {
        let initial = shared_snapshot
            .lock()
            .map(|guard| guard.clone())
            .unwrap_or_default();

        Self {
            shared_snapshot,
            cached_snapshot: initial,
            active_tab: ActiveTab::Dashboard,
            paused: false,
            process_state: ProcessTabState::default(),
            ports_state: PortsTabState::default(),
        }
    }
}

impl eframe::App for SysPulseApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        // Pull latest snapshot from background telemetry thread without blocking UI
        if !self.paused {
            if let Ok(guard) = self.shared_snapshot.try_lock() {
                self.cached_snapshot = guard.clone();
            }
            ctx.request_repaint_after(Duration::from_millis(500));
        }

        // Top Header Bar
        egui::TopBottomPanel::top("top_header").show(ctx, |ui| {
            ui.add_space(4.0);
            ui.horizontal(|ui| {
                ui.heading("SysPulse");
                ui.label(egui::RichText::new("Native System & Port Monitor").weak());

                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    let toggle_label = if self.paused { "▶ Resume" } else { "⏸ Pause" };
                    if ui.button(toggle_label).clicked() {
                        self.paused = !self.paused;
                    }

                    ui.separator();
                    ui.label(format!(
                        "RAM: {:.1}%",
                        if self.cached_snapshot.total_memory_bytes > 0 {
                            (self.cached_snapshot.used_memory_bytes as f32
                                / self.cached_snapshot.total_memory_bytes as f32)
                                * 100.0
                        } else {
                            0.0
                        }
                    ));
                    ui.separator();
                    ui.label(format!("CPU: {:.1}%", self.cached_snapshot.global_cpu_usage));
                });
            });
            ui.add_space(4.0);
        });

        // Left Navigation Sidebar
        egui::SidePanel::left("nav_sidebar")
            .resizable(false)
            .default_width(175.0)
            .show(ctx, |ui| {
                ui.add_space(10.0);
                ui.label(egui::RichText::new("NAVIGATION").small().weak());
                ui.add_space(6.0);

                ui.selectable_value(
                    &mut self.active_tab,
                    ActiveTab::Dashboard,
                    "📊  Overview",
                );
                ui.add_space(4.0);
                ui.selectable_value(
                    &mut self.active_tab,
                    ActiveTab::Processes,
                    format!("⚙  Processes ({})", self.cached_snapshot.processes.len()),
                );
                ui.add_space(4.0);
                ui.selectable_value(
                    &mut self.active_tab,
                    ActiveTab::Ports,
                    format!("🌐  Network Ports ({})", self.cached_snapshot.ports.len()),
                );

                ui.with_layout(egui::Layout::bottom_up(egui::Align::LEFT), |ui| {
                    ui.add_space(8.0);
                    ui.label(egui::RichText::new("Pure Rust + egui").small().weak());
                    ui.label(
                        egui::RichText::new(if self.paused {
                            "Status: Paused"
                        } else {
                            "Status: Live (1s)"
                        })
                        .small()
                        .color(if self.paused {
                            egui::Color32::from_rgb(250, 204, 21)
                        } else {
                            egui::Color32::from_rgb(46, 204, 113)
                        }),
                    );
                    ui.separator();
                });
            });

        // Main Content Viewport
        egui::CentralPanel::default().show(ctx, |ui| match self.active_tab {
            ActiveTab::Dashboard => render_dashboard_tab(ui, &self.cached_snapshot),
            ActiveTab::Processes => render_processes_tab(
                ui,
                &self.cached_snapshot.processes,
                &mut self.process_state,
            ),
            ActiveTab::Ports => {
                render_ports_tab(ui, &self.cached_snapshot.ports, &mut self.ports_state)
            }
        });
    }
}