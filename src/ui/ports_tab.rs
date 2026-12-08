use eframe::egui;

use crate::telemetry::{NetworkProtocol, PortEntry, TelemetryCollector};

pub struct PortsTabState {
    pub search_query: String,
    pub only_listening: bool,
    pub protocol_filter: Option<NetworkProtocol>,
    pub status_banner: Option<(String, bool)>,
}

impl Default for PortsTabState {
    fn default() -> Self {
        Self {
            search_query: String::new(),
            only_listening: false,
            protocol_filter: None,
            status_banner: None,
        }
    }
}

pub fn render_ports_tab(
    ui: &mut egui::Ui,
    ports: &[PortEntry],
    state: &mut PortsTabState,
) {
    ui.horizontal(|ui| {
        ui.heading("Active Network Ports & Sockets");
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            ui.label(egui::RichText::new(format!("Endpoints: {}", ports.len())).weak());
        });
    });

    ui.add_space(6.0);

    // Filter Toolbar
    ui.horizontal(|ui| {
        ui.label("Search:");
        ui.add(
            egui::TextEdit::singleline(&mut state.search_query)
                .hint_text("Port (e.g. 5432, 8080), process, or PID...")
                .desired_width(250.0),
        );

        ui.separator();

        if ui
            .selectable_label(state.protocol_filter.is_none(), "All")
            .clicked()
        {
            state.protocol_filter = None;
        }
        if ui
            .selectable_label(state.protocol_filter == Some(NetworkProtocol::Tcp), "TCP")
            .clicked()
        {
            state.protocol_filter = Some(NetworkProtocol::Tcp);
        }
        if ui
            .selectable_label(state.protocol_filter == Some(NetworkProtocol::Udp), "UDP")
            .clicked()
        {
            state.protocol_filter = Some(NetworkProtocol::Udp);
        }

        ui.separator();
        ui.checkbox(&mut state.only_listening, "LISTEN Only");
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
    let mut filtered: Vec<&PortEntry> = ports
        .iter()
        .filter(|entry| {
            if let Some(proto) = state.protocol_filter {
                if entry.protocol != proto {
                    return false;
                }
            }
            if state.only_listening && entry.state != "LISTEN" && entry.state != "BOUND" {
                return false;
            }
            if query.is_empty() {
                return true;
            }
            entry.local_port.to_string().contains(&query)
                || entry.remote_port.to_string().contains(&query)
                || entry.pid.to_string().contains(&query)
                || entry.process_name.to_lowercase().contains(&query)
                || entry.local_addr.to_string().contains(&query)
        })
        .collect();

    filtered.sort_by_key(|e| e.local_port);

    egui::Grid::new("ports_table_header")
        .num_columns(7)
        .min_col_width(75.0)
        .spacing([12.0, 4.0])
        .show(ui, |ui| {
            ui.strong("Proto");
            ui.strong("Local Endpoint");
            ui.strong("Remote Endpoint");
            ui.strong("State");
            ui.strong("PID");
            ui.strong("Owning Process");
            ui.strong("Action");
            ui.end_row();
        });

    ui.separator();

    egui::ScrollArea::vertical()
        .auto_shrink([false; 2])
        .show_rows(ui, 24.0, filtered.len(), |ui, row_range| {
            egui::Grid::new("ports_table_rows")
                .num_columns(7)
                .min_col_width(75.0)
                .striped(true)
                .spacing([12.0, 6.0])
                .show(ui, |ui| {
                    for entry in &filtered[row_range] {
                        let proto_color = match entry.protocol {
                            NetworkProtocol::Tcp => egui::Color32::from_rgb(56, 189, 248),
                            NetworkProtocol::Udp => egui::Color32::from_rgb(168, 85, 247),
                        };
                        ui.colored_label(proto_color, entry.protocol.as_str());

                        ui.monospace(format!("{}:{}", entry.local_addr, entry.local_port));

                        if entry.remote_port == 0 {
                            ui.monospace("*:*");
                        } else {
                            ui.monospace(format!("{}:{}", entry.remote_addr, entry.remote_port));
                        }

                        let state_color = if entry.state == "LISTEN" {
                            egui::Color32::from_rgb(46, 204, 113)
                        } else if entry.state == "ESTABLISHED" {
                            egui::Color32::from_rgb(250, 204, 21)
                        } else {
                            ui.visuals().weak_text_color()
                        };
                        ui.colored_label(state_color, entry.state);

                        ui.monospace(entry.pid.to_string());
                        ui.label(egui::RichText::new(&entry.process_name).strong());

                        if entry.pid > 4 {
                            if ui
                                .add(
                                    egui::Button::new(
                                        egui::RichText::new("Free Port")
                                            .color(egui::Color32::from_rgb(255, 110, 110)),
                                    )
                                    .small(),
                                )
                                .clicked()
                            {
                                if TelemetryCollector::kill_process_by_pid(entry.pid) {
                                    state.status_banner = Some((
                                        format!(
                                            "Terminated '{}' (PID: {}) holding port {}.",
                                            entry.process_name, entry.pid, entry.local_port
                                        ),
                                        true,
                                    ));
                                } else {
                                    state.status_banner = Some((
                                        format!(
                                            "Access denied terminating PID {} ({}). Run as Administrator.",
                                            entry.pid, entry.process_name
                                        ),
                                        false,
                                    ));
                                }
                            }
                        } else {
                            ui.label(egui::RichText::new("Kernel").weak());
                        }
                        ui.end_row();
                    }
                });
        });
}