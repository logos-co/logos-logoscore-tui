use ratatui::layout::{Constraint, Direction, Layout, Rect};
use ratatui::style::{Modifier, Style};
use ratatui::text::{Line, Span};
use ratatui::widgets::{Block, Borders, Clear, List, ListItem, Paragraph};
use ratatui::Frame;

use crate::app::{App, CallFocus};
use crate::theme;

const DROPDOWN_MAX: usize = 6;

pub fn render(f: &mut Frame, area: Rect, app: &mut App) {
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

    if app.call_focus == CallFocus::Module {
        let suggestions = app.module_suggestions();
        if !suggestions.is_empty() {
            let display: Vec<(String, String)> =
                suggestions.iter().map(|s| (s.clone(), s.clone())).collect();
            render_dropdown(f, chunks[0], &display, app.call_dropdown_index);
        }
    } else if app.call_focus == CallFocus::Method {
        let suggestions = app.method_suggestions();
        if !suggestions.is_empty() {
            render_dropdown(f, chunks[1], &suggestions, app.call_dropdown_index);
        }
    }
}

fn field_border_style(app: &App, focus: CallFocus) -> Style {
    if app.call_focus == focus {
        Style::default().fg(theme::ACCENT_COLOR)
    } else {
        theme::border_style()
    }
}

fn render_input_field(
    f: &mut Frame,
    area: Rect,
    app: &App,
    focus: CallFocus,
    title: &str,
    value: &str,
    placeholder: &str,
) {
    let block = Block::default()
        .title(Span::styled(format!(" {} ", title), theme::title_style()))
        .borders(Borders::ALL)
        .border_style(field_border_style(app, focus));

    let text = if value.is_empty() {
        Span::styled(
            format!("  {}", placeholder),
            Style::default().fg(theme::DIM_COLOR),
        )
    } else {
        let cursor = if app.call_focus == focus { "█" } else { "" };
        Span::styled(
            format!("  {}{}", value, cursor),
            Style::default().fg(theme::TEXT_COLOR),
        )
    };

    f.render_widget(Paragraph::new(Line::from(text)).block(block), area);
}

fn render_module_input(f: &mut Frame, area: Rect, app: &App) {
    let hint = if app.call_focus == CallFocus::Module {
        "Module ↑↓ select"
    } else {
        "Module"
    };
    render_input_field(
        f,
        area,
        app,
        CallFocus::Module,
        hint,
        &app.call_module_input,
        "Type module name...",
    );
}

fn render_method_input(f: &mut Frame, area: Rect, app: &App) {
    let hint = if app.call_focus == CallFocus::Method && !app.call_module_methods.is_empty() {
        "Method ↑↓ select"
    } else {
        "Method"
    };
    render_input_field(
        f,
        area,
        app,
        CallFocus::Method,
        hint,
        &app.call_method_input,
        "Type method name...",
    );
}

fn render_args_input(f: &mut Frame, area: Rect, app: &App) {
    render_input_field(
        f,
        area,
        app,
        CallFocus::Args,
        "Arguments (space-separated)",
        &app.call_args_input,
        "arg1 arg2 ...",
    );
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

fn render_dropdown(
    f: &mut Frame,
    field_area: Rect,
    items: &[(String, String)],
    selected: Option<usize>,
) {
    let visible = items.len().min(DROPDOWN_MAX);
    let dropdown_height = visible as u16 + 2;

    let available_below = f.area().height.saturating_sub(field_area.y + field_area.height);
    if available_below < 3 || visible == 0 {
        return;
    }
    let clamped_height = dropdown_height.min(available_below);

    let area = Rect {
        x: field_area.x,
        y: field_area.y + field_area.height,
        width: field_area.width,
        height: clamped_height,
    };

    f.render_widget(Clear, area);

    let block = Block::default()
        .borders(Borders::ALL)
        .border_style(Style::default().fg(theme::ACCENT_COLOR))
        .style(Style::default().bg(theme::SURFACE_COLOR));

    let offset = selected
        .map(|s| s.saturating_sub(clamped_height.saturating_sub(3) as usize))
        .unwrap_or(0);

    let list_items: Vec<ListItem> = items
        .iter()
        .enumerate()
        .skip(offset)
        .take((clamped_height - 2) as usize)
        .map(|(i, (_name, display))| {
            let style = if Some(i) == selected {
                theme::selected_style()
            } else {
                Style::default()
                    .fg(theme::TEXT_COLOR)
                    .bg(theme::SURFACE_COLOR)
            };
            ListItem::new(Line::from(Span::styled(format!("  {}", display), style)))
        })
        .collect();

    f.render_widget(List::new(list_items).block(block), area);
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

    let inner_height = area.height.saturating_sub(2) as usize;
    let mut all_lines: Vec<Line> = Vec::new();

    for entry in app.call_history.iter().rev() {
        let (icon, color) = if entry.success {
            ("✓", theme::SUCCESS_COLOR)
        } else {
            ("✗", theme::ERROR_COLOR)
        };

        all_lines.push(Line::from(vec![
            Span::styled(format!(" {} ", icon), Style::default().fg(color)),
            Span::styled(
                format!("{}.{}({})", entry.module, entry.method, entry.args),
                Style::default()
                    .fg(theme::TEXT_COLOR)
                    .add_modifier(Modifier::BOLD),
            ),
        ]));

        let result_color = if entry.success {
            theme::DIM_COLOR
        } else {
            theme::ERROR_COLOR
        };

        for line in entry.result.lines() {
            all_lines.push(Line::from(Span::styled(
                format!("   {}", line),
                Style::default().fg(result_color),
            )));
        }

        all_lines.push(Line::from(""));

        if all_lines.len() > inner_height * 2 {
            break;
        }
    }

    f.render_widget(Paragraph::new(all_lines).block(block), area);
}
