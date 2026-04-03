use ratatui::layout::{Constraint, Direction, Layout, Rect};
use ratatui::style::{Modifier, Style};
use ratatui::text::{Line, Span};
use ratatui::widgets::{Block, Borders, Clear, Paragraph};
use ratatui::Frame;

use crate::theme;

pub fn render(f: &mut Frame, area: Rect) {
    let popup_area = centered_rect(60, 70, area);

    f.render_widget(Clear, popup_area);

    let block = Block::default()
        .title(Span::styled(
            " Help  (press ? or Esc to close) ",
            theme::title_style(),
        ))
        .borders(Borders::ALL)
        .border_style(Style::default().fg(theme::ACCENT_COLOR))
        .style(Style::default().bg(theme::BG_COLOR));

    let sections = vec![
        Line::from(Span::styled(
            " Navigation",
            Style::default()
                .fg(theme::ACCENT_COLOR)
                .add_modifier(Modifier::BOLD),
        )),
        key_line("1-4", "Switch view (Dashboard/Modules/Call/Events)"),
        key_line("Tab / Shift-Tab", "Cycle views forward/backward"),
        key_line("j/k / ↑↓", "Navigate lists"),
        key_line("Enter", "Select / expand / execute"),
        key_line("Esc", "Close overlay / stop watching / go back"),
        key_line("q", "Quit"),
        key_line("?", "Toggle this help"),
        Line::from(""),
        Line::from(Span::styled(
            " Modules View",
            Style::default()
                .fg(theme::ACCENT_COLOR)
                .add_modifier(Modifier::BOLD),
        )),
        key_line("l", "Load selected module"),
        key_line("u", "Unload selected module"),
        key_line("r", "Reload selected module"),
        key_line("Enter", "Show module detail / methods"),
        key_line("Esc", "Close detail panel"),
        Line::from(""),
        Line::from(Span::styled(
            " Call View",
            Style::default()
                .fg(theme::ACCENT_COLOR)
                .add_modifier(Modifier::BOLD),
        )),
        key_line("Tab", "Next field (Module → Method → Args → Execute)"),
        key_line("Enter", "Execute call (when on Execute button)"),
        Line::from(""),
        Line::from(Span::styled(
            " Events View",
            Style::default()
                .fg(theme::ACCENT_COLOR)
                .add_modifier(Modifier::BOLD),
        )),
        key_line("Tab", "Switch between Module / Event fields"),
        key_line("Enter", "Start watching events"),
        key_line("Esc", "Stop watching"),
        Line::from(""),
        Line::from(Span::styled(
            " Command Mode",
            Style::default()
                .fg(theme::ACCENT_COLOR)
                .add_modifier(Modifier::BOLD),
        )),
        key_line(":", "Enter command mode"),
        key_line("Enter", "Execute command"),
        key_line("Esc", "Cancel command"),
    ];

    let paragraph = Paragraph::new(sections).block(block);
    f.render_widget(paragraph, popup_area);
}

fn key_line<'a>(key: &'a str, desc: &'a str) -> Line<'a> {
    Line::from(vec![
        Span::styled(
            format!("  {:20}", key),
            Style::default()
                .fg(theme::TEXT_COLOR)
                .add_modifier(Modifier::BOLD),
        ),
        Span::styled(desc, Style::default().fg(theme::DIM_COLOR)),
    ])
}

fn centered_rect(percent_x: u16, percent_y: u16, r: Rect) -> Rect {
    let popup_layout = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Percentage((100 - percent_y) / 2),
            Constraint::Percentage(percent_y),
            Constraint::Percentage((100 - percent_y) / 2),
        ])
        .split(r);

    Layout::default()
        .direction(Direction::Horizontal)
        .constraints([
            Constraint::Percentage((100 - percent_x) / 2),
            Constraint::Percentage(percent_x),
            Constraint::Percentage((100 - percent_x) / 2),
        ])
        .split(popup_layout[1])[1]
}
