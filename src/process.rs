use sysinfo::{ProcessRefreshKind, RefreshKind, System, ProcessesToUpdate};
use std::path::PathBuf;

#[derive(Clone)]
pub struct Process {
    pub name: String,
    pub pid: u32,
    pub cpu: f32,
    pub memory: u64,
    pub exe_path: Option<PathBuf>,
}

pub struct ProcessManager {
    system: System,
    pub processes: Vec<Process>,
}

impl ProcessManager {
    pub fn new() -> Self {
        let mut system = System::new_with_specifics(
            RefreshKind::new().with_processes(ProcessRefreshKind::everything()),
        );
        system.refresh_all();
        
        let mut pm = ProcessManager {
            system,
            processes: Vec::new(),
        };
        pm.refresh();
        pm
    }

    pub fn refresh(&mut self) {
        self.system.refresh_processes_specifics(
            ProcessesToUpdate::All,
            true,
            ProcessRefreshKind::everything()
        );
        
        self.processes = self
            .system
            .processes()
            .iter()
            .map(|(pid, process)| Process {
                name: process.name().to_string_lossy().to_string(),
                pid: pid.as_u32(),
                cpu: process.cpu_usage(),
                memory: process.memory(),
                exe_path: process.exe().map(|p| p.to_path_buf()),
            })
            .collect();

        // Sort by CPU usage (descending)
        self.processes.sort_by(|a, b| b.cpu.partial_cmp(&a.cpu).unwrap());
    }

    pub fn kill_process(&mut self, pid: u32) -> bool {
        let sysinfo_pid = sysinfo::Pid::from_u32(pid);
        if let Some(process) = self.system.process(sysinfo_pid) {
            process.kill();
            self.refresh();
            true
        } else {
            false
        }
    }
}
