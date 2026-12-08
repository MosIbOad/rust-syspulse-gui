# SysPulse — Native System, Process & Network Port Monitor (Pure Rust)

A lightweight, GPU-accelerated Windows Task Manager and active TCP/UDP Network Port Monitor built in **Pure Rust** using `eframe` (`egui`), multi-threaded telemetry collection, and direct Windows `iphlpapi.dll` FFI bindings.

## Preview

### Hardware Overview
<img width="1296" height="852" alt="image" src="https://github.com/user-attachments/assets/74489205-93be-4512-9e4b-0e0fbb107381" />


### Process Manager
<img width="1296" height="852" alt="image" src="https://github.com/user-attachments/assets/9389db91-3f15-4b9c-ad29-19b83d8b5879" />


### Network Port Inspector
<img width="1296" height="852" alt="image" src="https://github.com/user-attachments/assets/20233872-8a28-42c3-b89a-dd719d0f6d73" />


## Key Engineering Highlights

- **Non-Blocking Multi-Threaded Telemetry (`std::thread` + `Arc<Mutex<T>>`):** OS metrics, running processes, and active network sockets are polled on a dedicated background thread at 1-second intervals, leaving the 60 FPS GPU-accelerated UI thread completely lock-free and responsive.
- **Direct Windows Network Table FFI (`iphlpapi.dll`):** Resolves active IPv4 TCP (`GetExtendedTcpTable`) and UDP (`GetExtendedUdpTable`) endpoints and maps local/remote ports directly to their owning process PIDs without external networking crates.
- **Custom Vector Sparkline & Hardware Overview:** Real-time 60-second CPU utilization graph rendered via `egui::Painter`, per-core thread load bars, and physical/virtual memory gauges.
- **Process & Port Control:** Instant search/filtering by port number (`5432`, `8080`, `3000`, etc.), process name, or PID with one-click process termination (`Kill` / `Free Port`).

## Project Architecture

```text
src/
├── main.rs                  # GUI entry point, background telemetry thread, and graceful shutdown
├── telemetry/
│   ├── mod.rs               # Shared thread-safe telemetry models (SystemSnapshot, ProcessEntry)
│   ├── collector.rs         # CPU core, RAM/Swap, and process metrics + PID termination
│   └── ports.rs             # Windows iphlpapi.dll FFI bindings for TCP/UDP port-to-PID mapping
└── ui/
    ├── mod.rs               # UI module exports
    ├── app.rs               # Main eframe::App layout, navigation sidebar, and non-blocking state sync
    ├── dashboard_tab.rs     # Hardware overview, custom vector sparkline, and per-core load grid
    ├── processes_tab.rs     # Searchable, sortable virtualized process table
    └── ports_tab.rs         # Active TCP/UDP socket inspector and port releaser
```

## Build & Run

### Build Optimized Release Binary
```powershell
cargo build --release
```
The standalone Windows GUI executable (with no background console window) will be generated at:
`target/release/rust-syspulse-gui.exe`

*(Tip: Run as Administrator if you need to terminate elevated system or background service processes.)*

## License
MIT
