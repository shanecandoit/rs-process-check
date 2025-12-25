use crossterm::{
    event::{self, DisableMouseCapture, EnableMouseCapture, Event, KeyCode},
    execute,
    terminal::{disable_raw_mode, enable_raw_mode, EnterAlternateScreen, LeaveAlternateScreen},
};
use ratatui::{
    backend::CrosstermBackend,
    layout::Constraint,
    style::{Color, Modifier, Style},
    widgets::{Block, Borders, Cell, Row, Table, TableState},
    Terminal,
};
use sysinfo::{ProcessRefreshKind, RefreshKind, System, ProcessesToUpdate};
use std::{
    io,
    time::{Duration, Instant},
};

struct App {
    system: System,
    processes: Vec<ProcessInfo>,
    state: TableState,
    last_refresh: Instant,
}

#[derive(Clone)]
struct ProcessInfo {
    name: String,
    pid: u32,
    cpu: f32,
    memory: u64,
}

impl App {
    fn new() -> App {
        let mut system = System::new_with_specifics(
            RefreshKind::new().with_processes(ProcessRefreshKind::everything()),
        );
        system.refresh_all();
        
        let mut app = App {
            system,
            processes: Vec::new(),
            state: TableState::default(),
            last_refresh: Instant::now(),
        };
        
        app.state.select(Some(0));
        app.refresh_processes();
        app
    }

    fn refresh_processes(&mut self) {
        self.system.refresh_processes_specifics(ProcessesToUpdate::All, true, ProcessRefreshKind::everything());
        
        self.processes = self
            .system
            .processes()
            .iter()
            .map(|(pid, process)| ProcessInfo {
                name: process.name().to_string_lossy().to_string(),
                pid: pid.as_u32(),
                cpu: process.cpu_usage(),
                memory: process.memory(),
            })
            .collect();

        // Sort by CPU usage (descending)
        self.processes.sort_by(|a, b| b.cpu.partial_cmp(&a.cpu).unwrap());
        
        self.last_refresh = Instant::now();
    }

    fn next(&mut self) {
        if self.processes.is_empty() {
            return;
        }
        let i = match self.state.selected() {
            Some(i) => {
                if i >= self.processes.len() - 1 {
                    0
                } else {
                    i + 1
                }
            }
            None => 0,
        };
        self.state.select(Some(i));
    }

    fn previous(&mut self) {
        if self.processes.is_empty() {
            return;
        }
        let i = match self.state.selected() {
            Some(i) => {
                if i == 0 {
                    self.processes.len() - 1
                } else {
                    i - 1
                }
            }
            None => 0,
        };
        self.state.select(Some(i));
    }
}

fn main() -> Result<(), io::Error> {
    // Setup terminal
    enable_raw_mode()?;
    let mut stdout = io::stdout();
    execute!(stdout, EnterAlternateScreen, EnableMouseCapture)?;
    let backend = CrosstermBackend::new(stdout);
    let mut terminal = Terminal::new(backend)?;

    // Create app state
    let mut app = App::new();

    // Run the app
    let res = run_app(&mut terminal, &mut app);

    // Restore terminal
    disable_raw_mode()?;
    execute!(
        terminal.backend_mut(),
        LeaveAlternateScreen,
        DisableMouseCapture
    )?;
    terminal.show_cursor()?;

    if let Err(err) = res {
        println!("Error: {:?}", err);
    }

    Ok(())
}

fn run_app<B: ratatui::backend::Backend>(
    terminal: &mut Terminal<B>,
    app: &mut App,
) -> io::Result<()> {
    loop {
        terminal.draw(|f| {
            let size = f.area();

            // Create the table header
            let header_cells = ["Process Name", "PID", "CPU %", "Memory (KB)"]
                .iter()
                .map(|h| Cell::from(*h).style(Style::default().fg(Color::Yellow).add_modifier(Modifier::BOLD)));
            let header = Row::new(header_cells)
                .style(Style::default().bg(Color::DarkGray))
                .height(1);

            // Create table rows
            let rows = app.processes.iter().map(|p| {
                let cells = vec![
                    Cell::from(p.name.clone()),
                    Cell::from(p.pid.to_string()),
                    Cell::from(format!("{:.2}", p.cpu)),
                    Cell::from(format!("{}", p.memory / 1024)),
                ];
                Row::new(cells).height(1)
            });

            // Create the table widget
            let table = Table::new(
                rows,
                [
                    Constraint::Percentage(50),
                    Constraint::Percentage(15),
                    Constraint::Percentage(15),
                    Constraint::Percentage(20),
                ],
            )
            .header(header)
            .block(
                Block::default()
                    .borders(Borders::ALL)
                    .title(" Process Monitor (q: quit | r: refresh | ↑↓: scroll) ")
                    .style(Style::default().fg(Color::Cyan)),
            )
            .row_highlight_style(
                Style::default()
                    .bg(Color::Blue)
                    .add_modifier(Modifier::BOLD),
            )
            .highlight_symbol(">> ");

            f.render_stateful_widget(table, size, &mut app.state);
        })?;

        // Auto-refresh every 2 seconds
        if app.last_refresh.elapsed() >= Duration::from_secs(2) {
            app.refresh_processes();
        }

        // Handle input with timeout
        if event::poll(Duration::from_millis(100))? {
            if let Event::Key(key) = event::read()? {
                match key.code {
                    KeyCode::Char('q') => return Ok(()),
                    KeyCode::Char('r') => app.refresh_processes(),
                    KeyCode::Down => app.next(),
                    KeyCode::Up => app.previous(),
                    _ => {}
                }
            }
        }
    }
}
