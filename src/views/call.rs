use ratatui::layout::{Constraint, Direction, Layout, Rect};
use ratatui::style::{Modifier, Style};
use ratatui::text::{Line, Span};
use ratatui::widgets::{Block, Borders, List, ListItem, Paragraph};
use ratatui::Frame;

use crate::app::{App, CallFocus};
use crate::theme;

pub fn render(f: &mut Frame, area: Rect, app: &App) {
    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(3),
            Constraint::Length(3),
            Constraint::Length(3),
            Constraint::Length(3),
            Constraint::Min(0),
        ])
        .split(area);

    render_module_input(f, chunks[0], app);
    render_method_input(f, chunks[1], app);
    render_args_input(f, chunks[2], app);
    render_execute_bar(f, chunks[3], app);
    render_results(f, chunks[4], app);
}

fn field_border_style(app: &App, focus: CallFocus) -> Style {
    if app.call_focus == focus {
        Style::default().fg(theme::ACCENT_COLOR)
    } else {
        theme::border_style()
    }
}

fn render_module_input(f: &mut Frame, area: Rect, app: &App) {
    let block = Block::default()
        .title(Span::styled(" Module ", theme::title_style()))
        .borders(Borders::ALL)
        .border_style(field_border_style(app, CallFocus::Module));

    let text = if app.call_module_input.is_empty() {
        Span::styled(
            "  Type module name...",
            Style::default().fg(theme::DIM_COLOR),
        )
    } else {
        let cursor = if app.call_focus == CallFocus::Module {
            "█"
        } else {
            ""
        };
        Span::styled(
            format!("  {}{}", app.call_module_input, cursor),
            Style::default().fg(theme::TEXT_COLOR),
        )
    };

    f.render_widget(Paragraph::new(Line::from(text)).block(block), area);
}

fn render_method_input(f: &mut Frame, area: Rect, app: &App) {
    let block = Block::default()
        .title(Span::styled(" Method ", theme::title_style()))
        .borders(Borders::ALL)
        .border_style(field_border_style(app, CallFocus::Method));

    let text = if app.call_method_input.is_empty() {
        Span::styled(
            "  Type method name...",
            Style::default().fg(theme::DIM_COLOR),
        )
    } else {
        let cursor = if app.call_focus == CallFocus::Method {
            "█"
        } else {
            ""
        };
        Span::styled(
            format!("  {}{}", app.call_method_input, cursor),
            Style::default().fg(theme::TEXT_COLOR),
        )
    };

    f.render_widget(Paragraph::new(Line::from(text)).block(block), area);
}

fn render_args_input(f: &mut Frame, area: Rect, app: &App) {
    let block = Block::default()
        .title(Span::styled(
            " Arguments (space-separated) ",
            theme::title_style(),
        ))
        .borders(Borders::ALL)
        .border_style(field_border_style(app, CallFocus::Args));

    let text = if app.call_args_input.is_empty() {
        Span::styled(
            "  arg1 arg2 ...",
            Style::default().fg(theme::DIM_COLOR),
        )
    } else {
        let cursor = if app.call_focus == CallFocus::Args {
            "█"
        } else {
            ""
        };
        Span::styled(
            format!("  {}{}", app.call_args_input, cursor),
            Style::default().fg(theme::TEXT_COLOR),
        )
    };

    f.render_widget(Paragraph::new(Line::from(text)).block(block), area);
}

fn render_execute_bar(f: &mut Frame, area: Rect, app: &App) {
    let can_execute = !app.call_module_input.is_empty() && !app.call_method_input.is_empty();

    let style = if can_execute && app.call_focus == CallFocus::Execute {
        Style::default()
            .fg(theme::TAB_ACTIVE_FG)
            .bg(theme::SUCCESS_COLOR)
            .add_modifier(Modifier::BOLD)
    } else if can_execute {
        Style::default()
            .fg(theme::SUCCESS_COLOR)
            .add_modifier(Modifier::BOLD)
    } else {
        Style::default().fg(theme::DIM_COLOR)
    };

    let block = Block::default()
        .borders(Borders::ALL)
        .border_style(field_border_style(app, CallFocus::Execute));

    let label = if app.call_executing {
        "  ⏳ Executing..."
    } else {
        "  ⏎ Execute  (Enter)"
    };

    f.render_widget(
        Paragraph::new(Line::from(Span::styled(label, style))).block(block),
        area,
    );
}

fn render_results(f: &mut Frame, area: Rect, app: &App) {
    let block = Block::default()
        .title(Span::styled(
            format!(" Results ({}) ", app.call_history.len()),
            theme::title_style(),
        ))
        .borders(Borders::ALL)
        .border_style(theme::border_style());

    if app.call_history.is_empty() {
        f.render_widget(
            Paragraph::new(Line::from(Span::styled(
                "  No calls yet",
                Style::default().fg(theme::DIM_COLOR),
            )))
            .block(block),
            area,
        );
        return;
    }

    let items: Vec<ListItem> = app
        .call_history
        .iter()
        .rev()
        .map(|entry| {
            let (icon, color) = if entry.success {
                ("✓", theme::SUCCESS_COLOR)
            } else {
                ("✗", theme::ERROR_COLOR)
            };

            let header = Line::from(vec![
                Span::styled(format!(" {} ", icon), Style::default().fg(color)),
                Span::styled(
                    format!("{}.{}({})", entry.module, entry.method, entry.args),
                    Style::default()
                        .fg(theme::TEXT_COLOR)
                        .add_modifier(Modifier::BOLD),
                ),
            ]);

            let result_text = if entry.result.len() > 200 {
                format!("{}...", &entry.result[..200])
            } else {
                entry.result.clone()
            };

            let result_line = Line::from(Span::styled(
                format!("   → {}", result_text),
                Style::default().fg(theme::DIM_COLOR),
            ));

            ListItem::new(vec![header, result_line])
        })
        .collect();

    let list = List::new(items).block(block);
    f.render_widget(list, area);
}
