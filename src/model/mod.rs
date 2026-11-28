use std::thread::panicking;

use kill_tree::blocking::kill_tree;
use netstat2::{AddressFamilyFlags, ProtocolFlags, ProtocolSocketInfo, TcpState, get_sockets_info};
use sysinfo::{Pid, ProcessRefreshKind, ProcessesToUpdate, System, UpdateKind};

use crate::util::DurationUtil;

#[derive(Debug, Clone)]
pub enum PortStatus {
    Listening,
    Established,
    TimeWait,
    CloseWait,
    Udp,
    Other(String),
}

pub struct Progress {
    pub port: String,
    pub pid: u32,
    pub port_status: PortStatus,
    pub progress_name: String,
    pub start_time: String,
    pub runtime: String,
    pub excutable_file: String,
    pub command: String,
}

impl Progress {
    fn new(
        port: String,
        pid: u32,
        port_status: PortStatus,
        progress_name: String,
        start_time: String,
        runtime: String,
        excutable_file: String,
        command: String,
    ) -> Self {
        Self {
            port,
            pid,
            port_status,
            progress_name,
            start_time,
            runtime,
            excutable_file,
            command,
        }
    }

    fn kill(&self) {
        let result = kill_tree(self.pid);
        match result {
            Ok(_) => println!("Process {} killed successfully.", self.pid),
            Err(e) => eprintln!("Failed to kill process {}: {}", self.pid, e),
        }
    }
}

pub struct Monitor {
    pub progress_list: Vec<Progress>,
}

impl Monitor {
    pub fn new() -> Self {
        Self {
            progress_list: Self::scan(),
        }
    }

    pub fn update(&mut self) {
        let next = Self::scan();
        self.progress_list = next;
    }

    pub fn kill(&mut self, pid: u32) {
        if let Some(pos) = self.progress_list.iter().position(|p| p.pid == pid) {
            let progress = &self.progress_list[pos];
            progress.kill();
            self.progress_list.remove(pos);
        } else {
            eprintln!("Process with PID {} not found.", pid);
        }
    }

    fn scan() -> Vec<Progress> {
        let mut sys = System::new();
        let refresh_kind = ProcessRefreshKind::nothing()
            .with_exe(UpdateKind::Always)
            .with_cmd(UpdateKind::Always);

        sys.refresh_processes_specifics(ProcessesToUpdate::All, true, refresh_kind);

        let af_flags = AddressFamilyFlags::IPV4 | AddressFamilyFlags::IPV6;
        let proto_flags = ProtocolFlags::TCP | ProtocolFlags::UDP;
        let sockets_info =
            get_sockets_info(af_flags, proto_flags).expect("Failed to get sockets info.");

        let mut result = Vec::new();

        for si in sockets_info {
            if si.associated_pids.is_empty() {
                continue;
            }

            let (port, port_status) = match si.protocol_socket_info {
                ProtocolSocketInfo::Tcp(tcp) => {
                    let status = match tcp.state {
                        TcpState::Listen => PortStatus::Listening,
                        TcpState::Established => PortStatus::Established,
                        TcpState::TimeWait => PortStatus::TimeWait,
                        TcpState::CloseWait => PortStatus::CloseWait,
                        other => PortStatus::Other(format!("{:?}", other)),
                    };
                    (tcp.local_port.to_string(), status)
                }
                ProtocolSocketInfo::Udp(udp) => (udp.local_port.to_string(), PortStatus::Udp),
            };
            for &pid_u32 in &si.associated_pids {
                let pid = Pid::from_u32(pid_u32);
                if let Some(proc_info) = sys.process(pid) {
                    let progress_name = proc_info.name().to_string_lossy().into_owned();
                    let start_time = proc_info.start_time().to_string();
                    let runtime = DurationUtil::format(proc_info.run_time());

                    let excutable_file = proc_info
                        .exe()
                        .map(|p| p.to_string_lossy().into_owned())
                        .unwrap_or_default();

                    let command = proc_info
                        .cmd()
                        .iter()
                        .map(|s| s.to_string_lossy())
                        .collect::<Vec<_>>()
                        .join(" ");

                    result.push(Progress::new(
                        port.clone(),
                        pid_u32,
                        port_status.clone(),
                        progress_name,
                        start_time,
                        runtime,
                        excutable_file,
                        command,
                    ));
                }
            }
        }
        result
    }
}
