use ratatui::widgets::{TableState, ScrollbarState};
use std::time::Instant;
use crate::process::ProcessManager;

pub struct App {
    pub process_manager: ProcessManager,
    pub state: TableState,
    pub scrollbar_state: ScrollbarState,
    pub last_refresh: Instant,
}

impl App {
    pub fn new() -> App {
        let process_manager = ProcessManager::new();
        let mut state = TableState::default();
        state.select(Some(0));
        
        let scrollbar_state = ScrollbarState::default().content_length(process_manager.processes.len());
        
        App {
            process_manager,
            state,
            scrollbar_state,
            last_refresh: Instant::now(),
        }
    }

    pub fn refresh_processes(&mut self) {
        self.process_manager.refresh();
        self.scrollbar_state = self.scrollbar_state.content_length(self.process_manager.processes.len());
        self.last_refresh = Instant::now();
    }

    pub fn next(&mut self) {
        let total_processes = self.process_manager.processes.len();
        if total_processes == 0 {
            return;
        }
        let i = match self.state.selected() {
            Some(i) => {
                if i >= total_processes - 1 {
                    0
                } else {
                    i + 1
                }
            }
            None => 0,
        };
        self.state.select(Some(i));
        self.scrollbar_state = self.scrollbar_state.position(i);
    }

    pub fn previous(&mut self) {
        let total_processes = self.process_manager.processes.len();
        if total_processes == 0 {
            return;
        }
        let i = match self.state.selected() {
            Some(i) => {
                if i == 0 {
                    total_processes - 1
                } else {
                    i - 1
                }
            }
            None => 0,
        };
        self.state.select(Some(i));
        self.scrollbar_state = self.scrollbar_state.position(i);
    }

    pub fn kill_selected_process(&mut self) {
        if let Some(i) = self.state.selected() {
            if let Some(process) = self.process_manager.processes.get(i) {
                if self.process_manager.kill_process(process.pid) {
                    // Re-calculate scrollbar position if needed
                    let pos = self.state.selected().unwrap_or(0);
                    self.scrollbar_state = self.scrollbar_state.position(pos);
                }
            }
        }
    }

    pub fn open_selected_process_dir(&mut self) {
        if let Some(i) = self.state.selected() {
            if let Some(process) = self.process_manager.processes.get(i) {
                if let Some(ref path) = process.exe_path {
                    #[cfg(target_os = "windows")]
                    {
                        let _ = std::process::Command::new("explorer.exe")
                            .arg("/select,")
                            .arg(path)
                            .spawn();
                    }
                }
            }
        }
    }
}
