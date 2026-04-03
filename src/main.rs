#![allow(dead_code)]

mod app;
mod logoscore;
mod theme;
mod views;

use std::io;
use std::time::Duration;

use crossterm::event::{self, DisableMouseCapture, EnableMouseCapture, Event, KeyEventKind};
use crossterm::execute;
use crossterm::terminal::{
    disable_raw_mode, enable_raw_mode, EnterAlternateScreen, LeaveAlternateScreen,
};
use ratatui::backend::CrosstermBackend;
use ratatui::layout::{Constraint, Direction, Layout};
use ratatui::style::{Modifier, Style};
use ratatui::text::{Line, Span};
use ratatui::widgets::Paragraph;
use ratatui::Terminal;

use app::App;
use views::View;

pub const VERSION: &str = env!("CARGO_PKG_VERSION");

fn main() -> Result<(), Box<dyn std::error::Error>> {
    enable_raw_mode()?;
    let mut stdout = io::stdout();
    execute!(stdout, EnterAlternateScreen, EnableMouseCapture)?;
    let backend = CrosstermBackend::new(stdout);
    let mut terminal = Terminal::new(backend)?;

    let result = run_app(&mut terminal);

    disable_raw_mode()?;
    execute!(
        terminal.backend_mut(),
        LeaveAlternateScreen,
        DisableMouseCapture
    )?;
    terminal.show_cursor()?;

    if let Err(err) = result {
        eprintln!("Error: {}", err);
    }

    Ok(())
}

fn run_app(
    terminal: &mut Terminal<CrosstermBackend<io::Stdout>>,
) -> Result<(), Box<dyn std::error::Error>> {
    let mut app = App::new();

    loop {
        app.tick();

        terminal.draw(|f| {
            let size = f.area();

            let chunks = Layout::default()
                .direction(Direction::Vertical)
                .constraints([
                    Constraint::Length(1), // tab bar
                    Constraint::Min(0),    // content
                    Constraint::Length(1), // status bar
                ])
                .split(size);

            render_tab_bar(f, chunks[0], &app);
            render_content(f, chunks[1], &mut app);
            render_status_bar(f, chunks[2], &app);

            if app.show_help {
                views::help::render(f, size);
            }

            if app.input_mode == app::InputMode::Command {
                render_command_input(f, chunks[2], &app);
            }
        })?;

        if app.should_quit {
            return Ok(());
        }

        if event::poll(Duration::from_millis(100))? {
            if let Event::Key(key) = event::read()? {
                if key.kind == KeyEventKind::Press {
                    app.on_key(key);
                }
            }
        }
    }
}

fn render_tab_bar(f: &mut ratatui::Frame, area: ratatui::layout::Rect, app: &App) {
    let logo_style = Style::default()
        .fg(theme::ACCENT_COLOR)
        .bg(theme::HEADER_BG)
        .add_modifier(Modifier::BOLD);
    let title_style = Style::default()
        .fg(theme::TEXT_COLOR)
        .bg(theme::HEADER_BG)
        .add_modifier(Modifier::BOLD);
    let ver_style = Style::default()
        .fg(theme::DIM_COLOR)
        .bg(theme::HEADER_BG);

    let mut spans = vec![
        Span::styled(" λ ", logo_style),
        Span::styled("logoscore", title_style),
        Span::styled(format!(" v{} ", VERSION), ver_style),
        Span::styled("│ ", Style::default().fg(theme::BORDER_COLOR).bg(theme::HEADER_BG)),
    ];

    for (i, view) in View::ALL.iter().enumerate() {
        let label = format!(" {}:{} ", i + 1, view.label());
        let style = if app.current_view == *view {
            theme::tab_active_style()
        } else {
            theme::tab_inactive_style()
        };
        spans.push(Span::styled(label, style));
        spans.push(Span::styled(" ", theme::header_style()));
    }

    let used: usize = spans.iter().map(|s| s.width()).sum();
    let remaining = (area.width as usize).saturating_sub(used);
    if remaining > 0 {
        spans.push(Span::styled(
            " ".repeat(remaining),
            theme::header_style(),
        ));
    }

    f.render_widget(Paragraph::new(Line::from(spans)), area);
}

fn render_content(f: &mut ratatui::Frame, area: ratatui::layout::Rect, app: &mut App) {
    match app.current_view {
        View::Dashboard => views::dashboard::render(f, area, app),
        View::Modules => views::modules::render(f, area, app),
        View::Call => views::call::render(f, area, app),
        View::Events => views::events::render(f, area, app),
    }
}

fn render_status_bar(f: &mut ratatui::Frame, area: ratatui::layout::Rect, app: &App) {
    let connected = app.daemon_status.is_some();
    let status_icon = if connected { "●" } else { "○" };
    let status_color = if connected {
        theme::LOADED_COLOR
    } else {
        theme::CRASHED_COLOR
    };

    let loaded = app
        .daemon_status
        .as_ref()
        .map(|s| s.modules_summary.loaded)
        .unwrap_or(0);
    let total = app.modules.len();

    let mut spans = vec![
        Span::styled(" ", theme::status_bar_style()),
        Span::styled(
            format!("{} ", status_icon),
            Style::default()
                .fg(status_color)
                .bg(theme::STATUS_BAR_BG),
        ),
        Span::styled(
            if connected {
                "Connected"
            } else {
                "Disconnected"
            },
            theme::status_bar_style(),
        ),
        Span::styled(
            format!("  │  Modules: {}/{}", loaded, total),
            theme::status_bar_style(),
        ),
    ];

    if let Some(msg) = &app.status_message {
        spans.push(Span::styled(
            format!("  │  {}", msg),
            Style::default()
                .fg(theme::ACCENT_COLOR)
                .bg(theme::STATUS_BAR_BG),
        ));
    } else if let Some(err) = &app.last_error {
        spans.push(Span::styled(
            format!("  │  {}", err),
            Style::default()
                .fg(theme::ERROR_COLOR)
                .bg(theme::STATUS_BAR_BG),
        ));
    }

    let help_hint = " ?:Help ";
    let used = spans.iter().map(|s| s.width()).sum::<usize>();
    let remaining = (area.width as usize).saturating_sub(used + help_hint.len());
    if remaining > 0 {
        spans.push(Span::styled(
            " ".repeat(remaining),
            theme::status_bar_style(),
        ));
    }
    spans.push(Span::styled(help_hint, theme::status_bar_style()));

    f.render_widget(Paragraph::new(Line::from(spans)), area);
}

fn render_command_input(f: &mut ratatui::Frame, area: ratatui::layout::Rect, app: &App) {
    let line = Line::from(vec![
        Span::styled(
            ":",
            Style::default()
                .fg(theme::ACCENT_COLOR)
                .bg(theme::STATUS_BAR_BG)
                .add_modifier(Modifier::BOLD),
        ),
        Span::styled(
            &app.command_input,
            Style::default()
                .fg(theme::TEXT_COLOR)
                .bg(theme::STATUS_BAR_BG),
        ),
        Span::styled(
            "█",
            Style::default()
                .fg(theme::TEXT_COLOR)
                .bg(theme::STATUS_BAR_BG),
        ),
    ]);
    f.render_widget(Paragraph::new(line), area);
}
