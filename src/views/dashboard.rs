use ratatui::layout::{Constraint, Direction, Layout, Rect};
use ratatui::style::{Modifier, Style};
use ratatui::text::{Line, Span};
use ratatui::widgets::{Block, Borders, Paragraph, Row, Table};
use ratatui::Frame;

use crate::app::App;
use crate::theme;

const LOGO_0: &[&str] = &[
    r"$$\                                              ",
    r"$$ |                                             ",
    r"$$ |      $$$$$$\   $$$$$$\   $$$$$$\   $$$$$$$\ ",
    r"$$ |     $$  __$$\ $$  __$$\ $$  __$$\ $$  _____|",
    r"$$ |     $$ /  $$ |$$ /  $$ |$$ /  $$ |\$$$$$$\  ",
    r"$$ |     $$ |  $$ |$$ |  $$ |$$ |  $$ | \____$$\ ",
    r"$$$$$$$$\\$$$$$$  |\$$$$$$$ |\$$$$$$  |$$$$$$$  |",
    r"\________|\______/  \____$$ | \______/ \_______/ ",
    r"                   $$\   $$ |                    ",
    r"                   \$$$$$$  |                    ",
    r"                    \______/                     ",
];

const LOGO_3: &[&str] = &[
    r"     |  \                                             ",
    r"     | $$       ______    ______    ______    _______ ",
    r"     | $$      /      \  /      \  /      \  /       \",
    r"     | $$     |  $$$$$$\|  $$$$$$\|  $$$$$$\|  $$$$$$$",
    r"     | $$     | $$  | $$| $$  | $$| $$  | $$ \$$    \ ",
    r"     | $$_____| $$__/ $$| $$__| $$| $$__/ $$ _\$$$$$$\",
    r"     | $$     \\$$    $$ \$$    $$ \$$    $$|       $$",
    r"      \$$$$$$$$ \$$$$$$  _\$$$$$$$  \$$$$$$  \$$$$$$$ ",
    r"                        |  \__| $$                    ",
    r"                         \$$    $$                    ",
    r"                          \$$$$$$                     ",
];

const LOGO_4: &[&str] = &[
    r"      _                                             ",
    r"     FJ         ____     ___ _     ____      ____   ",
    r"    J |        F __ J   F __` L   F __ J    F ___J  ",
    r"    | |       | |--| | | |--| |  | |--| |  | '----_ ",
    r"    F L_____  F L__J J F L__J J  F L__J J  )-____  L",
    r"   J________LJ\______/F)-____  LJ\______/FJ\______/F",
    r"   |________| J______FJ\______/F J______F  J______F ",
    r"                       J______F                     ",
];

const LOGO_5: &[&str] = &[
    r"  /\ \                                       ",
    r"  \ \ \        ___      __     ___     ____  ",
    r"   \ \ \  __  / __`\  /'_ `\  / __`\  /',__\ ",
    r"    \ \ \L\ \/\ \L\ \/\ \L\ \/\ \L\ \/\__, `\",
    r"     \ \____/\ \____/\ \____ \ \____/\/\____/",
    r"      \/___/  \/___/  \/___L\ \/___/  \/___/ ",
    r"                        /\____/              ",
    r"                        \_/__/               ",
];

const LOGO_6: &[&str] = &[
    r"  /\ \       /\  __ \   /\  ___\   /\  __ \   /\  ___\  ",
    r"  \ \ \____  \ \ \/\ \  \ \ \__ \  \ \ \/\ \  \ \___  \ ",
    r"   \ \_____\  \ \_____\  \ \_____\  \ \_____\  \/\_____\",
    r"    \/_____/   \/_____/   \/_____/   \/_____/   \/_____/",
];

const LOGOS: &[&[&str]] = &[
    LOGO_0, LOGO_3, LOGO_4, LOGO_5,
    LOGO_6,
];

pub fn render(f: &mut Frame, area: Rect, app: &App) {
    let logo = LOGOS[app.logo_index % LOGOS.len()];
    let banner_height = logo.len() as u16 + 2; // +2 for border

    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(banner_height),
            Constraint::Length(6),
            Constraint::Min(0),
        ])
        .split(area);

    render_logo_banner(f, chunks[0], app, logo);
    render_daemon_info(f, chunks[1], app);
    render_resource_summary(f, chunks[2], app);
}

fn render_logo_banner(f: &mut Frame, area: Rect, app: &App, logo: &[&str]) {
    let block = Block::default()
        .borders(Borders::ALL)
        .border_style(theme::border_style());

    let inner = block.inner(area);
    f.render_widget(block, area);

    let logo_width = logo.iter().map(|l| l.len()).max().unwrap_or(0) as u16 + 2;

    let logo_cols = Layout::default()
        .direction(Direction::Horizontal)
        .constraints([Constraint::Length(logo_width), Constraint::Min(0)])
        .split(inner);

    let logo_lines: Vec<Line> = logo
        .iter()
        .map(|l| {
            Line::from(Span::styled(
                format!(" {}", l),
                Style::default()
                    .fg(theme::ACCENT_COLOR)
                    .add_modifier(Modifier::BOLD),
            ))
        })
        .collect();
    f.render_widget(Paragraph::new(logo_lines), logo_cols[0]);

    let daemon_ver = app
        .daemon_status
        .as_ref()
        .and_then(|s| s.daemon.version.as_deref())
        .unwrap_or("—");

    let mut info_lines = vec![
        Line::from(Span::styled(
            "Modular application platform",
            Style::default().fg(theme::DIM_COLOR),
        )),
        Line::from(""),
        Line::from(vec![
            Span::styled("TUI:    ", Style::default().fg(theme::DIM_COLOR)),
            Span::styled(
                format!("v{}", crate::VERSION),
                Style::default().fg(theme::ACCENT_COLOR),
            ),
        ]),
        Line::from(vec![
            Span::styled("Daemon: ", Style::default().fg(theme::DIM_COLOR)),
            Span::styled(
                format!("v{}", daemon_ver),
                Style::default().fg(theme::ACCENT_COLOR),
            ),
        ]),
        Line::from(vec![
            Span::styled("Stack:  ", Style::default().fg(theme::DIM_COLOR)),
            Span::styled(
                "ratatui + crossterm",
                Style::default().fg(theme::DIM_COLOR),
            ),
        ]),
        Line::from(vec![
            Span::styled("IPC:    ", Style::default().fg(theme::DIM_COLOR)),
            Span::styled(
                "logoscore CLI (JSON)",
                Style::default().fg(theme::DIM_COLOR),
            ),
        ]),
    ];

    // Pad to vertically center the info relative to the logo
    let logo_h = logo.len();
    let info_h = info_lines.len();
    if logo_h > info_h {
        let pad = (logo_h - info_h) / 2;
        for _ in 0..pad {
            info_lines.insert(0, Line::from(""));
        }
    }

    f.render_widget(Paragraph::new(info_lines), logo_cols[1]);
}

fn render_daemon_info(f: &mut Frame, area: Rect, app: &App) {
    let block = Block::default()
        .title(Span::styled(" Daemon Status ", theme::title_style()))
        .borders(Borders::ALL)
        .border_style(theme::border_style());

    match &app.daemon_status {
        Some(status) => {
            let daemon = &status.daemon;
            let summary = &status.modules_summary;

            let status_color = if daemon.status == "running" {
                theme::LOADED_COLOR
            } else {
                theme::CRASHED_COLOR
            };

            let uptime = daemon
                .uptime_seconds
                .map(format_uptime)
                .unwrap_or_else(|| "—".into());

            let lines = vec![
                Line::from(vec![
                    Span::styled("  Status:  ", Style::default().fg(theme::DIM_COLOR)),
                    Span::styled(
                        &daemon.status,
                        Style::default()
                            .fg(status_color)
                            .add_modifier(Modifier::BOLD),
                    ),
                    Span::styled("      PID: ", Style::default().fg(theme::DIM_COLOR)),
                    Span::styled(
                        daemon
                            .pid
                            .map(|p| p.to_string())
                            .unwrap_or_else(|| "—".into()),
                        Style::default().fg(theme::TEXT_COLOR),
                    ),
                    Span::styled("      Uptime: ", Style::default().fg(theme::DIM_COLOR)),
                    Span::styled(uptime, Style::default().fg(theme::TEXT_COLOR)),
                ]),
                Line::from(""),
                Line::from(vec![
                    Span::styled("  Modules: ", Style::default().fg(theme::DIM_COLOR)),
                    Span::styled(
                        format!("{}", summary.loaded),
                        Style::default()
                            .fg(theme::LOADED_COLOR)
                            .add_modifier(Modifier::BOLD),
                    ),
                    Span::styled(" loaded   ", Style::default().fg(theme::DIM_COLOR)),
                    Span::styled(
                        format!("{}", summary.crashed),
                        Style::default()
                            .fg(theme::CRASHED_COLOR)
                            .add_modifier(Modifier::BOLD),
                    ),
                    Span::styled(" crashed   ", Style::default().fg(theme::DIM_COLOR)),
                    Span::styled(
                        format!("{}", summary.not_loaded),
                        Style::default().fg(theme::NOT_LOADED_COLOR),
                    ),
                    Span::styled(" available", Style::default().fg(theme::DIM_COLOR)),
                ]),
            ];

            f.render_widget(Paragraph::new(lines).block(block), area);
        }
        None => {
            let msg = if let Some(err) = &app.last_error {
                format!("  {}", err)
            } else {
                "  Connecting to daemon...".into()
            };
            let lines = vec![Line::from(Span::styled(
                msg,
                Style::default().fg(theme::DIM_COLOR),
            ))];
            f.render_widget(Paragraph::new(lines).block(block), area);
        }
    }
}

fn render_resource_summary(f: &mut Frame, area: Rect, app: &App) {
    let block = Block::default()
        .title(Span::styled(" Resource Usage ", theme::title_style()))
        .borders(Borders::ALL)
        .border_style(theme::border_style());

    if app.module_stats.is_empty() {
        let msg = if app.daemon_status.is_some() {
            "  No loaded modules"
        } else {
            "  Waiting for data..."
        };
        f.render_widget(
            Paragraph::new(Line::from(Span::styled(
                msg,
                Style::default().fg(theme::DIM_COLOR),
            )))
            .block(block),
            area,
        );
        return;
    }

    let header = Row::new(vec!["Module", "PID", "CPU %", "Memory (MB)"])
        .style(
            Style::default()
                .fg(theme::ACCENT_COLOR)
                .add_modifier(Modifier::BOLD),
        )
        .height(1);

    let rows: Vec<Row> = app
        .module_stats
        .iter()
        .map(|s| {
            Row::new(vec![
                s.name.clone(),
                s.pid.to_string(),
                format!("{:.1}", s.cpu_percent),
                format!("{:.1}", s.memory_mb),
            ])
            .style(Style::default().fg(theme::TEXT_COLOR))
        })
        .collect();

    let widths = [
        Constraint::Percentage(40),
        Constraint::Percentage(15),
        Constraint::Percentage(20),
        Constraint::Percentage(25),
    ];

    let table = Table::new(rows, widths).header(header).block(block);

    f.render_widget(table, area);
}

fn format_uptime(seconds: i64) -> String {
    let days = seconds / 86400;
    let hours = (seconds % 86400) / 3600;
    let mins = (seconds % 3600) / 60;
    let secs = seconds % 60;
    if days > 0 {
        format!("{}d {}h {}m", days, hours, mins)
    } else if hours > 0 {
        format!("{}h {}m {}s", hours, mins, secs)
    } else if mins > 0 {
        format!("{}m {}s", mins, secs)
    } else {
        format!("{}s", secs)
    }
}
