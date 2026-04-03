use ratatui::style::{Color, Modifier, Style};

pub const HEADER_BG: Color = Color::Rgb(30, 30, 46);
pub const HEADER_FG: Color = Color::Rgb(205, 214, 244);
pub const TAB_ACTIVE_BG: Color = Color::Rgb(137, 180, 250);
pub const TAB_ACTIVE_FG: Color = Color::Rgb(30, 30, 46);
pub const TAB_INACTIVE_FG: Color = Color::Rgb(147, 153, 178);
pub const STATUS_BAR_BG: Color = Color::Rgb(49, 50, 68);
pub const STATUS_BAR_FG: Color = Color::Rgb(205, 214, 244);

pub const LOADED_COLOR: Color = Color::Rgb(166, 227, 161);
pub const NOT_LOADED_COLOR: Color = Color::Rgb(147, 153, 178);
pub const CRASHED_COLOR: Color = Color::Rgb(243, 139, 168);
pub const ERROR_COLOR: Color = Color::Rgb(243, 139, 168);
pub const SUCCESS_COLOR: Color = Color::Rgb(166, 227, 161);
pub const ACCENT_COLOR: Color = Color::Rgb(137, 180, 250);
pub const DIM_COLOR: Color = Color::Rgb(108, 112, 134);
pub const TEXT_COLOR: Color = Color::Rgb(205, 214, 244);
pub const BG_COLOR: Color = Color::Rgb(30, 30, 46);
pub const SURFACE_COLOR: Color = Color::Rgb(49, 50, 68);
pub const BORDER_COLOR: Color = Color::Rgb(88, 91, 112);

pub fn header_style() -> Style {
    Style::default().fg(HEADER_FG).bg(HEADER_BG)
}

pub fn tab_active_style() -> Style {
    Style::default()
        .fg(TAB_ACTIVE_FG)
        .bg(TAB_ACTIVE_BG)
        .add_modifier(Modifier::BOLD)
}

pub fn tab_inactive_style() -> Style {
    Style::default().fg(TAB_INACTIVE_FG).bg(HEADER_BG)
}

pub fn status_bar_style() -> Style {
    Style::default().fg(STATUS_BAR_FG).bg(STATUS_BAR_BG)
}

pub fn selected_style() -> Style {
    Style::default().fg(TAB_ACTIVE_FG).bg(TAB_ACTIVE_BG)
}

pub fn border_style() -> Style {
    Style::default().fg(BORDER_COLOR)
}

pub fn title_style() -> Style {
    Style::default()
        .fg(ACCENT_COLOR)
        .add_modifier(Modifier::BOLD)
}

pub fn status_color(status: &str) -> Color {
    match status {
        "loaded" => LOADED_COLOR,
        "crashed" => CRASHED_COLOR,
        _ => NOT_LOADED_COLOR,
    }
}
