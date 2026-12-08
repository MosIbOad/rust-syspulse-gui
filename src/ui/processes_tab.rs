use eframe::egui;

use crate::telemetry::{ProcessEntry, TelemetryCollector};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ProcessSortColumn {
    Cpu,
    Memory,
    Name,
    Pid,
}

pub struct ProcessTabState {
    pub search_query: String,
    pub sort_by: ProcessSortColumn,
    pub descending: bool,
    pub status_banner: Option<(String, bool)>, // (Message, is_success)
}

impl Default for ProcessTabState {
    fn default() -> Self {
        Self {
            search_query: String::new(),
            sort_by: ProcessSortColumn::Memory,
            descending: true,
            status_banner: None,
        }
    }
}

fn format_mb(bytes: u64) -> String {
    format!("{:.1} MB", bytes as f64 / (1024.0 * 1024.0))
}

pub fn render_processes_tab(
    ui: &mut egui::Ui,
    processes: &[ProcessEntry],
    state: &mut ProcessTabState,
) {
    ui.horizontal(|ui| {
        ui.heading("Running Processes");
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            ui.label(egui::RichText::new(format!("Total: {}", processes.len())).weak());
        });
    });

    ui.add_space(6.0);

    // Search and Sort Controls
    ui.horizontal(|ui| {
        ui.label("Filter:");
        ui.add(
            egui::TextEdit::singleline(&mut state.search_query)
                .hint_text("Search by process name or PID...")
                .desired_width(240.0),
        );

        if !state.search_query.is_empty() && ui.button("Clear").clicked() {
            state.search_query.clear();
        }

        ui.separator();
        ui.label("Sort by:");

        for (label, col) in [
            ("Memory", ProcessSortColumn::Memory),
            ("CPU %", ProcessSortColumn::Cpu),
            ("Name", ProcessSortColumn::Name),
            ("PID", ProcessSortColumn::Pid),
        ] {
            if ui.selectable_label(state.sort_by == col, label).clicked() {
                if state.sort_by == col {
                    state.descending = !state.descending;
                } else {
                    state.sort_by = col;
                    state.descending = matches!(col, ProcessSortColumn::Memory | ProcessSortColumn::Cpu);
                }
            }
        }
    });

    if let Some((msg, ok)) = state.status_banner.clone() {
        ui.add_space(4.0);
        ui.horizontal(|ui| {
            let color = if ok {
                egui::Color32::from_rgb(46, 204, 113)
            } else {
                egui::Color32::from_rgb(235, 87, 87)
            };
            ui.colored_label(color, msg);
            if ui.small_button("Dismiss").clicked() {
                state.status_banner = None;
            }
        });
    }

    ui.separator();

    let query = state.search_query.trim().to_lowercase();
    let mut filtered: Vec<&ProcessEntry> = processes
        .iter()
        .filter(|p| {
            query.is_empty()
                || p.name.to_lowercase().contains(&query)
                || p.pid.to_string().contains(&query)
        })
        .collect();

    filtered.sort_by(|a, b| {
        let ord = match state.sort_by {
            ProcessSortColumn::Cpu => a
                .cpu_usage
                .partial_cmp(&b.cpu_usage)
                .unwrap_or(std::cmp::Ordering::Equal),
            ProcessSortColumn::Memory => a.memory_bytes.cmp(&b.memory_bytes),
            ProcessSortColumn::Name => a.name.to_lowercase().cmp(&b.name.to_lowercase()),
            ProcessSortColumn::Pid => a.pid.cmp(&b.pid),
        };
        if state.descending {
            ord.reverse()
        } else {
            ord
        }
    });

    // Table Header
    egui::Grid::new("process_table_header")
        .num_columns(6)
        .min_col_width(80.0)
        .spacing([12.0, 4.0])
        .show(ui, |ui| {
            ui.strong("PID");
            ui.strong("Process Name");
            ui.strong("CPU %");
            ui.strong("Memory");
            ui.strong("Status");
            ui.strong("Action");
            ui.end_row();
        });

    ui.separator();

    // Virtualized ScrollArea for high FPS even with 300+ active processes
    egui::ScrollArea::vertical()
        .auto_shrink([false; 2])
        .show_rows(ui, 24.0, filtered.len(), |ui, row_range| {
            egui::Grid::new("process_table_rows")
                .num_columns(6)
                .min_col_width(80.0)
                .striped(true)
                .spacing([12.0, 6.0])
                .show(ui, |ui| {
                    for proc in &filtered[row_range] {
                        ui.monospace(format!("{:<6}", proc.pid));
                        ui.label(egui::RichText::new(&proc.name).strong());

                        let cpu_color = if proc.cpu_usage > 25.0 {
                            egui::Color32::from_rgb(235, 87, 87)
                        } else {
                            ui.visuals().text_color()
                        };
                        ui.colored_label(cpu_color, format!("{:.1}%", proc.cpu_usage));

                        ui.label(format_mb(proc.memory_bytes));
                        ui.label(egui::RichText::new(&proc.status).weak());

                        if ui
                            .add(
                                egui::Button::new(
                                    egui::RichText::new("Kill")
                                        .color(egui::Color32::from_rgb(255, 110, 110)),
                                )
                                .small(),
                            )
                            .clicked()
                        {
                            if TelemetryCollector::kill_process_by_pid(proc.pid) {
                                state.status_banner = Some((
                                    format!(
                                        "Sent termination signal to '{}' (PID: {}).",
                                        proc.name, proc.pid
                                    ),
                                    true,
                                ));
                            } else {
                                state.status_banner = Some((
                                    format!(
                                        "Failed to terminate '{}' (PID: {}). Requires Administrator privileges or protected OS process.",
                                        proc.name, proc.pid
                                    ),
                                    false,
                                ));
                            }
                        }
                        ui.end_row();
                    }
                });
        });
}