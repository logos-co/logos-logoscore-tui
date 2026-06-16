use ratatui::layout::{Constraint, Direction, Layout, Rect};
use ratatui::style::{Modifier, Style};
use ratatui::text::{Line, Span};
use ratatui::widgets::{Block, Borders, List, ListItem, Paragraph, Row, Table};
use ratatui::Frame;

use crate::app::App;
use crate::theme;

pub fn render(f: &mut Frame, area: Rect, app: &mut App) {
    if app.module_detail.is_some() {
        let chunks = Layout::default()
            .direction(Direction::Horizontal)
            .constraints([Constraint::Percentage(40), Constraint::Percentage(60)])
            .split(area);
        render_module_list(f, chunks[0], app);
        render_detail_panel(f, chunks[1], app);
    } else {
        render_module_list(f, area, app);
    }
}

fn render_module_list(f: &mut Frame, area: Rect, app: &mut App) {
    let block = Block::default()
        .title(Span::styled(
            " Modules  [l]oad [u]nload [r]eload ",
            theme::title_style(),
        ))
        .borders(Borders::ALL)
        .border_style(theme::border_style());

    if app.modules.is_empty() {
        let msg = if app.daemon_status.is_some() {
            "  No modules discovered"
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

    let stats_map: std::collections::HashMap<&str, &crate::logoscore::ModuleStats> = app
        .module_stats
        .iter()
        .map(|s| (s.name.as_str(), s))
        .collect();

    let header = Row::new(vec!["Module", "Version", "Status", "CPU%", "Mem(MB)"])
        .style(
            Style::default()
                .fg(theme::ACCENT_COLOR)
                .add_modifier(Modifier::BOLD),
        )
        .height(1);

    let rows: Vec<Row> = app
        .modules
        .iter()
        .enumerate()
        .map(|(i, m)| {
            let style = if Some(i) == app.module_list_index {
                theme::selected_style()
            } else {
                Style::default().fg(theme::TEXT_COLOR)
            };

            let (cpu, mem) = stats_map
                .get(m.name.as_str())
                .map(|s| (format!("{:.1}", s.cpu_percent), format!("{:.1}", s.memory_mb)))
                .unwrap_or_else(|| ("—".into(), "—".into()));

            Row::new(vec![
                m.name.clone(),
                m.version.clone().unwrap_or_else(|| "—".into()),
                m.status.clone(),
                cpu,
                mem,
            ])
            .style(style)
            .height(1)
        })
        .collect();

    let widths = [
        Constraint::Percentage(30),
        Constraint::Percentage(15),
        Constraint::Percentage(20),
        Constraint::Percentage(15),
        Constraint::Percentage(20),
    ];

    let table = Table::new(rows, widths).header(header).block(block);

    f.render_widget(table, area);
}

fn render_detail_panel(f: &mut Frame, area: Rect, app: &mut App) {
    let detail = match &app.module_detail {
        Some(d) => d,
        None => return,
    };

    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([Constraint::Length(9), Constraint::Min(0)])
        .split(area);

    // Info section
    let info_block = Block::default()
        .title(Span::styled(
            format!(" {} ", detail.name),
            theme::title_style(),
        ))
        .borders(Borders::ALL)
        .border_style(theme::border_style());

    let status_color = theme::status_color(&detail.status);
    let uptime = detail
        .uptime_seconds
        .map(|s| {
            let h = s / 3600;
            let m = (s % 3600) / 60;
            format!("{}h {}m", h, m)
        })
        .unwrap_or_else(|| "—".into());

    let deps_str = if detail.dependencies.is_empty() {
        "none".into()
    } else {
        detail.dependencies.join(", ")
    };

    let info_lines = vec![
        Line::from(vec![
            Span::styled("  Version: ", Style::default().fg(theme::DIM_COLOR)),
            Span::styled(
                detail.version.as_deref().unwrap_or("—"),
                Style::default().fg(theme::TEXT_COLOR),
            ),
            Span::styled("    Status: ", Style::default().fg(theme::DIM_COLOR)),
            Span::styled(
                &detail.status,
                Style::default()
                    .fg(status_color)
                    .add_modifier(Modifier::BOLD),
            ),
        ]),
        Line::from(vec![
            Span::styled("  PID:     ", Style::default().fg(theme::DIM_COLOR)),
            Span::styled(
                detail
                    .pid
                    .map(|p| p.to_string())
                    .unwrap_or_else(|| "—".into()),
                Style::default().fg(theme::TEXT_COLOR),
            ),
            Span::styled("    Uptime: ", Style::default().fg(theme::DIM_COLOR)),
            Span::styled(uptime, Style::default().fg(theme::TEXT_COLOR)),
        ]),
        Line::from(""),
        Line::from(vec![
            Span::styled("  Deps:    ", Style::default().fg(theme::DIM_COLOR)),
            Span::styled(deps_str, Style::default().fg(theme::TEXT_COLOR)),
        ]),
    ];

    f.render_widget(Paragraph::new(info_lines).block(info_block), chunks[0]);

    // Methods section
    let methods_block = Block::default()
        .title(Span::styled(
            format!(" Methods ({}) ", detail.methods.len()),
            theme::title_style(),
        ))
        .borders(Borders::ALL)
        .border_style(theme::border_style());

    if detail.methods.is_empty() {
        f.render_widget(
            Paragraph::new(Line::from(Span::styled(
                "  No methods",
                Style::default().fg(theme::DIM_COLOR),
            )))
            .block(methods_block),
            chunks[1],
        );
        return;
    }

    let items: Vec<ListItem> = detail
        .methods
        .iter()
        .enumerate()
        .map(|(i, m)| {
            let params: Vec<String> = m
                .parameters
                .iter()
                .map(|p| format!("{}: {}", p.name, p.param_type))
                .collect();
            let sig = format!("  {}({}) -> {}", m.name, params.join(", "), m.return_type);

            let style = if Some(i) == app.method_list_index {
                theme::selected_style()
            } else {
                Style::default().fg(theme::TEXT_COLOR)
            };

            // One ListItem per method (keeps method_list_index 1:1), but render
            // the signature plus any documented description on following lines —
            // mirrors the CLI's human `module-info` output.
            let mut lines = vec![Line::from(Span::styled(sig, style))];
            for dline in m.description.lines() {
                lines.push(Line::from(Span::styled(
                    format!("      {}", dline),
                    Style::default().fg(theme::DIM_COLOR),
                )));
            }

            ListItem::new(lines)
        })
        .collect();

    let list = List::new(items).block(methods_block);
    f.render_widget(list, chunks[1]);
}
