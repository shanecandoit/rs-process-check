mod app;
mod process;

use crossterm::{
    event::{self, DisableMouseCapture, EnableMouseCapture, Event, KeyCode},
    execute,
    terminal::{disable_raw_mode, enable_raw_mode, EnterAlternateScreen, LeaveAlternateScreen},
};
use ratatui::{
    backend::CrosstermBackend,
    layout::{Constraint, Direction, Layout},
    style::{Color, Modifier, Style, Stylize},
    widgets::{Block, Borders, Cell, Row, Table, Scrollbar, ScrollbarOrientation, Paragraph, Wrap},
    Terminal,
};
use std::{
    io,
    time::Duration,
};
use crate::app::App;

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
                .map(|h| Cell::from(*h).style(Style::default().fg(Color::DarkGray).add_modifier(Modifier::BOLD)));
            let header = Row::new(header_cells)
                .style(Style::default().bg(Color::Rgb(30, 30, 30)))
                .height(1);

            // Create table rows
            let rows = app.process_manager.processes.iter().map(|p| {
                let cells = vec![
                    Cell::from(p.name.clone()).fg(Color::Gray),
                    Cell::from(p.pid.to_string()).fg(Color::DarkGray),
                    Cell::from(format!("{:.2}", p.cpu)).fg(Color::DarkGray),
                    Cell::from(format!("{}", p.memory / 1024)).fg(Color::DarkGray),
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
                    .title(" PROCESS MONITOR ")
                    .title_style(Style::default().fg(Color::DarkGray))
                    .border_style(Style::default().fg(Color::Rgb(60, 60, 60))),
            )
            .row_highlight_style(
                Style::default()
                    .bg(Color::Rgb(40, 40, 40))
                    .fg(Color::White),
            )
            .highlight_symbol("> ");

            f.render_stateful_widget(table, main_area, &mut app.state);

            // Render Scrollbar
            f.render_stateful_widget(
                Scrollbar::default()
                    .orientation(ScrollbarOrientation::VerticalRight)
                    .begin_symbol(None)
                    .end_symbol(None)
                    .track_symbol(Some(" "))
                    .thumb_symbol("┃")
                    .style(Style::default().fg(Color::Rgb(60, 60, 60))),
                main_area,
                &mut app.scrollbar_state,
            );

            // Render Status Bar
            let selected_index = app.state.selected().unwrap_or(0);
            let total_count = app.process_manager.processes.len();
            let status_text = format!(
                " [Q] QUIT  [R] REFRESH  [K] KILL  [O] OPEN DIR  [↑↓] NAVIGATE   |   ITEM: {} / {} ",
                selected_index + 1,
                total_count
            );
            let status = Paragraph::new(status_text)
                .style(Style::default().fg(Color::DarkGray))
                .block(Block::default().borders(Borders::ALL).border_style(Style::default().fg(Color::Rgb(50, 50, 50))))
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
                    KeyCode::Char('k') => app.kill_selected_process(),
                    KeyCode::Char('o') => app.open_selected_process_dir(),
                    KeyCode::Down => app.next(),
                    KeyCode::Up => app.previous(),
                    _ => {}
                }
            }
        }
    }
}
