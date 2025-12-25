use crossterm::{
    event::{self, DisableMouseCapture, EnableMouseCapture, Event, KeyCode},
    execute,
    terminal::{disable_raw_mode, enable_raw_mode, EnterAlternateScreen, LeaveAlternateScreen},
};
use ratatui::{
    backend::CrosstermBackend,
    layout::{Constraint, Direction, Layout},
    style::{Color, Modifier, Style, Stylize},
    widgets::{Block, Borders, Cell, Row, Table, TableState, Scrollbar, ScrollbarOrientation, ScrollbarState, Paragraph, Wrap},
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
    scrollbar_state: ScrollbarState,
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
            scrollbar_state: ScrollbarState::default(),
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
        
        self.scrollbar_state = self.scrollbar_state.content_length(self.processes.len());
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
            let chunks = Layout::default()
                .direction(Direction::Vertical)
                .constraints([
                    Constraint::Min(0),
                    Constraint::Length(3),
                ])
                .split(f.area());

            let main_area = chunks[0];
            let status_area = chunks[1];

            // Create the table header
            let header_cells = ["PROCESS", "PID", "CPU %", "MEM (KB)"]
                .iter()
                .map(|h| Cell::from(*h).style(Style::default().fg(Color::Magenta).add_modifier(Modifier::BOLD)));
            let header = Row::new(header_cells)
                .style(Style::default().bg(Color::Rgb(20, 0, 20)))
                .height(1);

            // Create table rows
            let rows = app.processes.iter().map(|p| {
                let cells = vec![
                    Cell::from(p.name.clone()).fg(Color::Cyan),
                    Cell::from(p.pid.to_string()).fg(Color::Yellow),
                    Cell::from(format!("{:.2}", p.cpu)).fg(Color::LightGreen),
                    Cell::from(format!("{}", p.memory / 1024)).fg(Color::LightBlue),
                ];
                Row::new(cells).height(1)
            });

            // Create the table widget
            let table = Table::new(
                rows,
                [
                    Constraint::Percentage(45),
                    Constraint::Percentage(15),
                    Constraint::Percentage(20),
                    Constraint::Percentage(20),
                ],
            )
            .header(header)
            .block(
                Block::default()
                    .borders(Borders::ALL)
                    .title(" 🚀 RETRO-PROC-MON V1.0 ")
                    .title_style(Style::default().fg(Color::Yellow).add_modifier(Modifier::BOLD))
                    .border_style(Style::default().fg(Color::Magenta)),
            )
            .row_highlight_style(
                Style::default()
                    .bg(Color::Rgb(50, 0, 50))
                    .fg(Color::White)
                    .add_modifier(Modifier::BOLD),
            )
            .highlight_symbol(">> ");

            f.render_stateful_widget(table, main_area, &mut app.state);

            // Render Scrollbar
            f.render_stateful_widget(
                Scrollbar::default()
                    .orientation(ScrollbarOrientation::VerticalRight)
                    .begin_symbol(Some("▲"))
                    .end_symbol(Some("▼"))
                    .track_symbol(Some("│"))
                    .thumb_symbol("█"),
                main_area,
                &mut app.scrollbar_state,
            );

            // Render Status Bar
            let selected_index = app.state.selected().unwrap_or(0);
            let total_count = app.processes.len();
            let status_text = format!(
                " [ Q: QUIT | R: REFRESH | UP/DOWN: NAVIGATE ]   ---   ITEMS: {} / {} ",
                selected_index + 1,
                total_count
            );
            let status = Paragraph::new(status_text)
                .style(Style::default().fg(Color::Cyan).bg(Color::Rgb(0, 20, 20)))
                .block(Block::default().borders(Borders::ALL).border_style(Style::default().fg(Color::Cyan)))
                .wrap(Wrap { trim: true });
            
            f.render_widget(status, status_area);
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
