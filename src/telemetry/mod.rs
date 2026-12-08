pub mod collector;
pub mod ports;

pub use collector::TelemetryCollector;
pub use ports::{NetworkProtocol, PortEntry};

#[derive(Debug, Clone)]
pub struct ProcessEntry {
    pub pid: u32,
    pub name: String,
    pub cpu_usage: f32,
    pub memory_bytes: u64,
    pub status: String,
}

#[derive(Debug, Clone)]
pub struct SystemSnapshot {
    pub host_name: String,
    pub os_version: String,
    pub cpu_brand: String,
    pub global_cpu_usage: f32,
    pub core_usages: Vec<f32>,
    pub cpu_history: Vec<f32>,
    pub total_memory_bytes: u64,
    pub used_memory_bytes: u64,
    pub total_swap_bytes: u64,
    pub used_swap_bytes: u64,
    pub processes: Vec<ProcessEntry>,
    pub ports: Vec<PortEntry>,
}

impl Default for SystemSnapshot {
    fn default() -> Self {
        Self {
            host_name: String::from("Detecting..."),
            os_version: String::from("Windows"),
            cpu_brand: String::from("Detecting CPU..."),
            global_cpu_usage: 0.0,
            core_usages: Vec::new(),
            cpu_history: vec![0.0; 60],
            total_memory_bytes: 1,
            used_memory_bytes: 0,
            total_swap_bytes: 0,
            used_swap_bytes: 0,
            processes: Vec::new(),
            ports: Vec::new(),
        }
    }
}