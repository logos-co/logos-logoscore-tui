use ratatui::layout::{Constraint, Direction, Layout, Rect};
use ratatui::style::{Modifier, Style};
use ratatui::text::{Line, Span};
use ratatui::widgets::{Block, Borders, Paragraph, Row, Table};
use ratatui::Frame;

use crate::app::App;
use crate::theme;

pub fn render(f: &mut Frame, area: Rect, app: &App) {
    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([Constraint::Length(10), Constraint::Min(0)])
        .split(area);

    render_daemon_info(f, chunks[0], app);
    render_resource_summary(f, chunks[1], app);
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
                ]),
                Line::from(vec![
                    Span::styled("  PID:     ", Style::default().fg(theme::DIM_COLOR)),
                    Span::styled(
                        daemon
                            .pid
                            .map(|p| p.to_string())
                            .unwrap_or_else(|| "—".into()),
                        Style::default().fg(theme::TEXT_COLOR),
                    ),
                ]),
                Line::from(vec![
                    Span::styled("  Uptime:  ", Style::default().fg(theme::DIM_COLOR)),
                    Span::styled(uptime, Style::default().fg(theme::TEXT_COLOR)),
                ]),
                Line::from(vec![
                    Span::styled("  Version: ", Style::default().fg(theme::DIM_COLOR)),
                    Span::styled(
                        daemon.version.as_deref().unwrap_or("—"),
                        Style::default().fg(theme::TEXT_COLOR),
                    ),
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
                    Span::styled(" loaded  ", Style::default().fg(theme::DIM_COLOR)),
                    Span::styled(
                        format!("{}", summary.crashed),
                        Style::default()
                            .fg(theme::CRASHED_COLOR)
                            .add_modifier(Modifier::BOLD),
                    ),
                    Span::styled(" crashed  ", Style::default().fg(theme::DIM_COLOR)),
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
