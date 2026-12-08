use std::collections::HashMap;
use sysinfo::{CpuRefreshKind, MemoryRefreshKind, Pid, ProcessRefreshKind, RefreshKind, System};

use super::ports::collect_active_ports;
use super::{ProcessEntry, SystemSnapshot};

const HISTORY_LEN: usize = 60;

pub struct TelemetryCollector {
    sys: System,
    cpu_history: Vec<f32>,
    host_name: String,
    os_version: String,
    cpu_brand: String,
}

impl TelemetryCollector {
    pub fn new() -> Self {
        let mut sys = System::new_with_specifics(
            RefreshKind::nothing()
                .with_cpu(CpuRefreshKind::everything())
                .with_memory(MemoryRefreshKind::everything())
                .with_processes(ProcessRefreshKind::everything()),
        );

        sys.refresh_all();

        let host_name = System::host_name().unwrap_or_else(|| String::from("Unknown-Host"));
        let os_version = System::long_os_version().unwrap_or_else(|| String::from("Windows OS"));
        let cpu_brand = sys
            .cpus()
            .first()
            .map(|c| c.brand().trim().to_string())
            .unwrap_or_else(|| String::from("Unknown Processor"));

        Self {
            sys,
            cpu_history: vec![0.0; HISTORY_LEN],
            host_name,
            os_version,
            cpu_brand,
        }
    }

    /// Captures a fresh snapshot of CPU, RAM, processes, and active TCP/UDP ports.
    pub fn capture_snapshot(&mut self) -> SystemSnapshot {
        self.sys.refresh_cpu_usage();
        self.sys.refresh_memory();
        self.sys.refresh_processes_specifics(
            sysinfo::ProcessesToUpdate::All,
            true,
            ProcessRefreshKind::everything(),
        );

        let global_cpu = self.sys.global_cpu_usage();
        if self.cpu_history.len() >= HISTORY_LEN {
            self.cpu_history.remove(0);
        }
        self.cpu_history.push(global_cpu);

        let core_usages: Vec<f32> = self.sys.cpus().iter().map(|c| c.cpu_usage()).collect();
        let logical_cores = core_usages.len().max(1) as f32;

        let mut pid_names = HashMap::with_capacity(self.sys.processes().len());
        let mut processes = Vec::with_capacity(self.sys.processes().len());

        for (pid, proc_info) in self.sys.processes() {
            let pid_u32 = pid.as_u32();
            let name = proc_info.name().to_string_lossy().into_owned();
            pid_names.insert(pid_u32, name.clone());

            processes.push(ProcessEntry {
                pid: pid_u32,
                name,
                // Normalize process CPU usage across logical cores (0% - 100% scale like Windows Task Manager)
                cpu_usage: (proc_info.cpu_usage() / logical_cores).min(100.0),
                memory_bytes: proc_info.memory(),
                status: format!("{:?}", proc_info.status()),
            });
        }

        let ports = collect_active_ports(&pid_names);

        SystemSnapshot {
            host_name: self.host_name.clone(),
            os_version: self.os_version.clone(),
            cpu_brand: self.cpu_brand.clone(),
            global_cpu_usage: global_cpu,
            core_usages,
            cpu_history: self.cpu_history.clone(),
            total_memory_bytes: self.sys.total_memory(),
            used_memory_bytes: self.sys.used_memory(),
            total_swap_bytes: self.sys.total_swap(),
            used_swap_bytes: self.sys.used_swap(),
            processes,
            ports,
        }
    }

    /// Terminates a target process by PID. Returns true if the termination signal succeeded.
    pub fn kill_process_by_pid(pid_u32: u32) -> bool {
        let mut sys = System::new();
        let pid = Pid::from_u32(pid_u32);
        sys.refresh_processes(sysinfo::ProcessesToUpdate::Some(&[pid]), true);

        if let Some(process) = sys.process(pid) {
            process.kill()
        } else {
            false
        }
    }
}