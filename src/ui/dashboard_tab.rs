use eframe::egui;

use crate::telemetry::SystemSnapshot;

fn bytes_to_gb(bytes: u64) -> f64 {
    bytes as f64 / (1024.0 * 1024.0 * 1024.0)
}

fn usage_color(percent: f32) -> egui::Color32 {
    if percent >= 85.0 {
        egui::Color32::from_rgb(235, 87, 87) // High load (Red)
    } else if percent >= 60.0 {
        egui::Color32::from_rgb(242, 153, 74) // Medium load (Orange)
    } else {
        egui::Color32::from_rgb(46, 204, 113) // Healthy load (Emerald)
    }
}

pub fn render_dashboard_tab(ui: &mut egui::Ui, snapshot: &SystemSnapshot) {
    ui.heading("System Hardware Overview");
    ui.label(
        egui::RichText::new(format!(
            "Host: {}  |  OS: {}  |  Processor: {}",
            snapshot.host_name, snapshot.os_version, snapshot.cpu_brand
        ))
        .weak(),
    );
    ui.add_space(10.0);

    // Top Summary Cards (CPU & Memory)
    ui.columns(2, |columns| {
        // Left Column: Global CPU + Live Sparkline Graph
        columns[0].group(|ui| {
            ui.set_min_height(155.0);
            ui.horizontal(|ui| {
                ui.strong("CPU Utilization");
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    ui.colored_label(
                        usage_color(snapshot.global_cpu_usage),
                        format!("{:.1}%", snapshot.global_cpu_usage),
                    );
                });
            });

            ui.add(
                egui::ProgressBar::new((snapshot.global_cpu_usage / 100.0).clamp(0.0, 1.0))
                    .fill(usage_color(snapshot.global_cpu_usage)),
            );

            ui.add_space(8.0);
            ui.label(egui::RichText::new("60-Second Utilization History").small().weak());

            // Custom Vector Sparkline Chart using egui::Painter
            let desired_size = egui::vec2(ui.available_width(), 75.0);
            let (rect, _response) = ui.allocate_exact_size(desired_size, egui::Sense::hover());
            let painter = ui.painter_at(rect);

            painter.rect_filled(rect, 4.0, egui::Color32::from_rgb(24, 26, 31));
            painter.rect_stroke(
                rect,
                4.0,
                egui::Stroke::new(1.0_f32, egui::Color32::from_rgb(50, 54, 64)),
                egui::StrokeKind::Inside,
            );

            let history = &snapshot.cpu_history;
            if history.len() >= 2 {
                let step_x = rect.width() / (history.len() - 1) as f32;
                let points: Vec<egui::Pos2> = history
                    .iter()
                    .enumerate()
                    .map(|(i, &val)| {
                        let x = rect.left() + i as f32 * step_x;
                        let normalized_y = (val / 100.0).clamp(0.0, 1.0);
                        let y = rect.bottom() - (normalized_y * (rect.height() - 6.0)) - 3.0;
                        egui::pos2(x, y)
                    })
                    .collect();

                painter.add(egui::Shape::line(
                    points,
                    egui::Stroke::new(2.0_f32, egui::Color32::from_rgb(56, 189, 248)),
                ));
            }
        });

        // Right Column: Physical RAM & Swap Memory
        columns[1].group(|ui| {
            ui.set_min_height(155.0);
            let mem_percent = if snapshot.total_memory_bytes > 0 {
                (snapshot.used_memory_bytes as f32 / snapshot.total_memory_bytes as f32) * 100.0
            } else {
                0.0
            };

            ui.horizontal(|ui| {
                ui.strong("Physical Memory (RAM)");
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    ui.colored_label(
                        usage_color(mem_percent),
                        format!(
                            "{:.2} / {:.2} GB ({:.1}%)",
                            bytes_to_gb(snapshot.used_memory_bytes),
                            bytes_to_gb(snapshot.total_memory_bytes),
                            mem_percent
                        ),
                    );
                });
            });

            ui.add(
                egui::ProgressBar::new((mem_percent / 100.0).clamp(0.0, 1.0))
                    .fill(usage_color(mem_percent)),
            );

            ui.add_space(16.0);

            let swap_percent = if snapshot.total_swap_bytes > 0 {
                (snapshot.used_swap_bytes as f32 / snapshot.total_swap_bytes as f32) * 100.0
            } else {
                0.0
            };

            ui.horizontal(|ui| {
                ui.strong("Virtual Memory / Pagefile");
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    ui.label(format!(
                        "{:.2} / {:.2} GB ({:.1}%)",
                        bytes_to_gb(snapshot.used_swap_bytes),
                        bytes_to_gb(snapshot.total_swap_bytes),
                        swap_percent
                    ));
                });
            });

            ui.add(
                egui::ProgressBar::new((swap_percent / 100.0).clamp(0.0, 1.0))
                    .fill(egui::Color32::from_rgb(139, 92, 246)),
            );

            ui.add_space(10.0);
            ui.label(
                egui::RichText::new(format!(
                    "Active Processes: {}  |  Bound Network Endpoints: {}",
                    snapshot.processes.len(),
                    snapshot.ports.len()
                ))
                .small()
                .weak(),
            );
        });
    });

    ui.add_space(14.0);
    ui.strong(format!(
        "Logical CPU Cores ({} Threads)",
        snapshot.core_usages.len()
    ));
    ui.add_space(6.0);

    // Per-Core Utilization Grid
    egui::ScrollArea::vertical().show(ui, |ui| {
        let num_cols = 4;
        let cores = &snapshot.core_usages;

        for chunk in cores.chunks(num_cols) {
            ui.columns(num_cols, |cols| {
                for (idx, &usage) in chunk.iter().enumerate() {
                    let global_core_idx = cores
                        .as_ptr()
                        .addr()
                        .saturating_sub(chunk.as_ptr().addr());
                    let _ = global_core_idx;
                    cols[idx].group(|ui| {
                        ui.horizontal(|ui| {
                            ui.label(format!("Core #{:02}", idx));
                            ui.with_layout(
                                egui::Layout::right_to_left(egui::Align::Center),
                                |ui| {
                                    ui.colored_label(
                                        usage_color(usage),
                                        format!("{:.0}%", usage),
                                    );
                                },
                            );
                        });
                        ui.add(
                            egui::ProgressBar::new((usage / 100.0).clamp(0.0, 1.0))
                                .desired_height(8.0)
                                .fill(usage_color(usage)),
                        );
                    });
                }
            });
            ui.add_space(4.0);
        }
    });
}