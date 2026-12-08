use std::collections::HashMap;
use std::net::Ipv4Addr;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NetworkProtocol {
    Tcp,
    Udp,
}

impl NetworkProtocol {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Tcp => "TCP",
            Self::Udp => "UDP",
        }
    }
}

#[derive(Debug, Clone)]
pub struct PortEntry {
    pub protocol: NetworkProtocol,
    pub local_addr: Ipv4Addr,
    pub local_port: u16,
    pub remote_addr: Ipv4Addr,
    pub remote_port: u16,
    pub state: &'static str,
    pub pid: u32,
    pub process_name: String,
}

const AF_INET: u32 = 2;
const TCP_TABLE_OWNER_PID_ALL: u32 = 5;
const UDP_TABLE_OWNER_PID: u32 = 1;
const NO_ERROR: u32 = 0;
const ERROR_INSUFFICIENT_BUFFER: u32 = 122;

#[repr(C)]
struct MibTcpRowOwnerPid {
    dw_state: u32,
    dw_local_addr: u32,
    dw_local_port: u32,
    dw_remote_addr: u32,
    dw_remote_port: u32,
    dw_owning_pid: u32,
}

#[repr(C)]
struct MibUdpRowOwnerPid {
    dw_local_addr: u32,
    dw_local_port: u32,
    dw_owning_pid: u32,
}

#[link(name = "iphlpapi")]
unsafe extern "system" {
    fn GetExtendedTcpTable(
        p_tcp_table: *mut u8,
        pdw_size: *mut u32,
        b_order: i32,
        ul_af: u32,
        table_class: u32,
        reserved: u32,
    ) -> u32;

    fn GetExtendedUdpTable(
        p_udp_table: *mut u8,
        pdw_size: *mut u32,
        b_order: i32,
        ul_af: u32,
        table_class: u32,
        reserved: u32,
    ) -> u32;
}

fn tcp_state_name(state: u32) -> &'static str {
    match state {
        1 => "CLOSED",
        2 => "LISTEN",
        3 => "SYN_SENT",
        4 => "SYN_RCVD",
        5 => "ESTABLISHED",
        6 => "FIN_WAIT1",
        7 => "FIN_WAIT2",
        8 => "CLOSE_WAIT",
        9 => "CLOSING",
        10 => "LAST_ACK",
        11 => "TIME_WAIT",
        12 => "DELETE_TCB",
        _ => "UNKNOWN",
    }
}

fn port_from_network_dword(raw: u32) -> u16 {
    u16::from_be((raw & 0xFFFF) as u16)
}

/// Queries active IPv4 TCP & UDP endpoints and maps their owning PIDs to process names.
pub fn collect_active_ports(pid_names: &HashMap<u32, String>) -> Vec<PortEntry> {
    let mut entries = Vec::with_capacity(256);

    // 1. Query IPv4 TCP Table
    let mut tcp_size: u32 = 0;
    let status = unsafe {
        GetExtendedTcpTable(
            std::ptr::null_mut(),
            &mut tcp_size,
            1,
            AF_INET,
            TCP_TABLE_OWNER_PID_ALL,
            0,
        )
    };

    if status == ERROR_INSUFFICIENT_BUFFER && tcp_size > 0 {
        let mut buffer = vec![0u8; tcp_size as usize];
        let res = unsafe {
            GetExtendedTcpTable(
                buffer.as_mut_ptr(),
                &mut tcp_size,
                1,
                AF_INET,
                TCP_TABLE_OWNER_PID_ALL,
                0,
            )
        };

        if res == NO_ERROR && buffer.len() >= 4 {
            let num_entries = u32::from_ne_bytes([buffer[0], buffer[1], buffer[2], buffer[3]]) as usize;
            let row_size = std::mem::size_of::<MibTcpRowOwnerPid>();
            let rows_ptr = unsafe { buffer.as_ptr().add(4) as *const MibTcpRowOwnerPid };

            for i in 0..num_entries {
                if 4 + (i + 1) * row_size > buffer.len() {
                    break;
                }
                let row = unsafe { &*rows_ptr.add(i) };
                let local_addr = Ipv4Addr::from(u32::from_be(row.dw_local_addr));
                let local_port = port_from_network_dword(row.dw_local_port);
                let remote_addr = Ipv4Addr::from(u32::from_be(row.dw_remote_addr));
                let remote_port = if row.dw_state == 2 {
                    0
                } else {
                    port_from_network_dword(row.dw_remote_port)
                };

                let process_name = pid_names
                    .get(&row.dw_owning_pid)
                    .cloned()
                    .unwrap_or_else(|| String::from("System / Protected"));

                entries.push(PortEntry {
                    protocol: NetworkProtocol::Tcp,
                    local_addr,
                    local_port,
                    remote_addr,
                    remote_port,
                    state: tcp_state_name(row.dw_state),
                    pid: row.dw_owning_pid,
                    process_name,
                });
            }
        }
    }

    // 2. Query IPv4 UDP Table
    let mut udp_size: u32 = 0;
    let udp_status = unsafe {
        GetExtendedUdpTable(
            std::ptr::null_mut(),
            &mut udp_size,
            1,
            AF_INET,
            UDP_TABLE_OWNER_PID,
            0,
        )
    };

    if udp_status == ERROR_INSUFFICIENT_BUFFER && udp_size > 0 {
        let mut buffer = vec![0u8; udp_size as usize];
        let res = unsafe {
            GetExtendedUdpTable(
                buffer.as_mut_ptr(),
                &mut udp_size,
                1,
                AF_INET,
                UDP_TABLE_OWNER_PID,
                0,
            )
        };

        if res == NO_ERROR && buffer.len() >= 4 {
            let num_entries = u32::from_ne_bytes([buffer[0], buffer[1], buffer[2], buffer[3]]) as usize;
            let row_size = std::mem::size_of::<MibUdpRowOwnerPid>();
            let rows_ptr = unsafe { buffer.as_ptr().add(4) as *const MibUdpRowOwnerPid };

            for i in 0..num_entries {
                if 4 + (i + 1) * row_size > buffer.len() {
                    break;
                }
                let row = unsafe { &*rows_ptr.add(i) };
                let local_addr = Ipv4Addr::from(u32::from_be(row.dw_local_addr));
                let local_port = port_from_network_dword(row.dw_local_port);

                let process_name = pid_names
                    .get(&row.dw_owning_pid)
                    .cloned()
                    .unwrap_or_else(|| String::from("System / Protected"));

                entries.push(PortEntry {
                    protocol: NetworkProtocol::Udp,
                    local_addr,
                    local_port,
                    remote_addr: Ipv4Addr::UNSPECIFIED,
                    remote_port: 0,
                    state: "BOUND",
                    pid: row.dw_owning_pid,
                    process_name,
                });
            }
        }
    }

    entries
}