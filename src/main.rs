#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod telemetry;
mod ui;

use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::Duration;

use eframe::egui;
use telemetry::{SystemSnapshot, TelemetryCollector};
use ui::SysPulseApp;

fn main() -> eframe::Result<()> {
    let shared_snapshot = Arc::new(Mutex::new(SystemSnapshot::default()));
    let running = Arc::new(AtomicBool::new(true));

    // Spawn dedicated background thread for non-blocking OS telemetry collection
    let bg_snapshot = Arc::clone(&shared_snapshot);
    let bg_running = Arc::clone(&running);
    let collector_handle = thread::spawn(move || {
        let mut collector = TelemetryCollector::new();

        while bg_running.load(Ordering::Relaxed) {
            let latest = collector.capture_snapshot();
            if let Ok(mut guard) = bg_snapshot.lock() {
                *guard = latest;
            }
            thread::sleep(Duration::from_secs(1));
        }
    });

    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([1080.0, 680.0])
            .with_min_inner_size([840.0, 520.0])
            .with_title("SysPulse — Native System, Process & Port Monitor"),
        ..Default::default()
    };

    let ui_result = eframe::run_native(
        "SysPulse",
        options,
        Box::new(move |cc| {
            cc.egui_ctx.set_visuals(egui::Visuals::dark());
            Ok(Box::new(SysPulseApp::new(shared_snapshot)))
        }),
    );

    // Signal background thread to stop gracefully when window closes
    running.store(false, Ordering::Relaxed);
    let _ = collector_handle.join();

    ui_result
}