use ratatui::layout::{Constraint, Direction, Layout, Rect};
use ratatui::style::Style;
use ratatui::text::{Line, Span};
use ratatui::widgets::{Block, Borders, List, ListItem, Paragraph};
use ratatui::Frame;

use crate::app::{App, EventsFocus};
use crate::theme;

pub fn render(f: &mut Frame, area: Rect, app: &App) {
    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([Constraint::Length(7), Constraint::Min(0)])
        .split(area);

    render_controls(f, chunks[0], app);
    render_event_log(f, chunks[1], app);
}

fn render_controls(f: &mut Frame, area: Rect, app: &App) {
    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(3),
            Constraint::Length(3),
            Constraint::Length(1),
        ])
        .split(area);

    // Module input
    let mod_border = if app.events_focus == EventsFocus::Module {
        Style::default().fg(theme::ACCENT_COLOR)
    } else {
        theme::border_style()
    };
    let mod_block = Block::default()
        .title(Span::styled(" Module ", theme::title_style()))
        .borders(Borders::ALL)
        .border_style(mod_border);

    let mod_text = if app.events_module_input.is_empty() {
        Span::styled("  Module name...", Style::default().fg(theme::DIM_COLOR))
    } else {
        let cursor = if app.events_focus == EventsFocus::Module {
            "█"
        } else {
            ""
        };
        Span::styled(
            format!("  {}{}", app.events_module_input, cursor),
            Style::default().fg(theme::TEXT_COLOR),
        )
    };
    f.render_widget(Paragraph::new(Line::from(mod_text)).block(mod_block), chunks[0]);

    // Event name input
    let ev_border = if app.events_focus == EventsFocus::Event {
        Style::default().fg(theme::ACCENT_COLOR)
    } else {
        theme::border_style()
    };
    let ev_block = Block::default()
        .title(Span::styled(" Event Name ", theme::title_style()))
        .borders(Borders::ALL)
        .border_style(ev_border);

    let ev_text = if app.events_event_input.is_empty() {
        Span::styled("  Event name...", Style::default().fg(theme::DIM_COLOR))
    } else {
        let cursor = if app.events_focus == EventsFocus::Event {
            "█"
        } else {
            ""
        };
        Span::styled(
            format!("  {}{}", app.events_event_input, cursor),
            Style::default().fg(theme::TEXT_COLOR),
        )
    };
    f.render_widget(Paragraph::new(Line::from(ev_text)).block(ev_block), chunks[1]);
}

fn render_event_log(f: &mut Frame, area: Rect, app: &App) {
    let watching_label = if app.event_stream_active {
        format!(
            " Events  [watching {}.{}]  Esc to stop ",
            app.events_module_input, app.events_event_input
        )
    } else {
        format!(" Events ({})  Enter to start watching ", app.event_log.len())
    };

    let block = Block::default()
        .title(Span::styled(watching_label, theme::title_style()))
        .borders(Borders::ALL)
        .border_style(theme::border_style());

    if app.event_log.is_empty() {
        let msg = if app.event_stream_active {
            "  Waiting for events..."
        } else {
            "  Enter module and event name, then press Enter to start watching"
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

    let visible_count = (area.height as usize).saturating_sub(2);
    let start = app.event_log.len().saturating_sub(visible_count);

    let items: Vec<ListItem> = app.event_log[start..]
        .iter()
        .map(|line| {
            ListItem::new(Line::from(Span::styled(
                format!("  {}", line),
                Style::default().fg(theme::TEXT_COLOR),
            )))
        })
        .collect();

    let list = List::new(items).block(block);
    f.render_widget(list, area);
}
