use super::*;
use crossterm::event::{KeyCode, KeyEvent, KeyModifiers};

fn key(code: KeyCode) -> KeyEvent {
    KeyEvent::new(code, KeyModifiers::NONE)
}

fn key_with_mod(code: KeyCode, modifiers: KeyModifiers) -> KeyEvent {
    KeyEvent::new(code, modifiers)
}

#[test]
fn test_initial_state() {
    let app = App::new();
    assert_eq!(app.current_view, View::Dashboard);
    assert!(!app.show_help);
    assert_eq!(app.input_mode, InputMode::Normal);
    assert!(!app.should_quit);
    assert!(app.modules.is_empty());
    assert!(app.daemon_status.is_none());
}

#[test]
fn test_number_keys_switch_views() {
    let mut app = App::new();

    app.on_key(key(KeyCode::Char('2')));
    assert_eq!(app.current_view, View::Modules);

    app.on_key(key(KeyCode::Char('3')));
    assert_eq!(app.current_view, View::Call);

    app.on_key(key(KeyCode::Char('4')));
    assert_eq!(app.current_view, View::Events);

    app.on_key(key(KeyCode::Char('1')));
    assert_eq!(app.current_view, View::Dashboard);
}

#[test]
fn test_tab_cycles_views_in_non_input_views() {
    let mut app = App::new();
    assert_eq!(app.current_view, View::Dashboard);

    // Tab from Dashboard goes to Modules (no text input captures Tab)
    app.on_key(key(KeyCode::Tab));
    assert_eq!(app.current_view, View::Modules);

    // Tab from Modules goes to Call (no text input captures Tab)
    app.on_key(key(KeyCode::Tab));
    assert_eq!(app.current_view, View::Call);

    // In Call/Events views, Tab cycles internal fields, not views.
    // Use number keys for reliable view switching from input views.
}

#[test]
fn test_tab_in_call_view_cycles_fields() {
    let mut app = App::new();
    app.current_view = View::Call;

    assert_eq!(app.call_focus, CallFocus::Module);
    app.on_key(key(KeyCode::Tab));
    assert_eq!(app.call_focus, CallFocus::Method);
    // View should NOT change
    assert_eq!(app.current_view, View::Call);
}

#[test]
fn test_backtab_cycles_views_backward() {
    let mut app = App::new();
    assert_eq!(app.current_view, View::Dashboard);

    app.on_key(key(KeyCode::BackTab));
    assert_eq!(app.current_view, View::Events);

    app.on_key(key(KeyCode::BackTab));
    assert_eq!(app.current_view, View::Call);
}

#[test]
fn test_help_toggle() {
    let mut app = App::new();
    assert!(!app.show_help);

    app.on_key(key(KeyCode::Char('?')));
    assert!(app.show_help);

    app.on_key(key(KeyCode::Char('?')));
    assert!(!app.show_help);
}

#[test]
fn test_help_esc_closes() {
    let mut app = App::new();
    app.on_key(key(KeyCode::Char('?')));
    assert!(app.show_help);

    app.on_key(key(KeyCode::Esc));
    assert!(!app.show_help);
}

#[test]
fn test_quit() {
    let mut app = App::new();
    app.on_key(key(KeyCode::Char('q')));
    assert!(app.should_quit);
}

#[test]
fn test_command_mode_enter_and_exit() {
    let mut app = App::new();

    app.on_key(key(KeyCode::Char(':')));
    assert_eq!(app.input_mode, InputMode::Command);

    app.on_key(key(KeyCode::Char('h')));
    app.on_key(key(KeyCode::Char('i')));
    assert_eq!(app.command_input, "hi");

    app.on_key(key(KeyCode::Esc));
    assert_eq!(app.input_mode, InputMode::Normal);
    assert!(app.command_input.is_empty());
}

#[test]
fn test_command_mode_backspace() {
    let mut app = App::new();

    app.on_key(key(KeyCode::Char(':')));
    app.on_key(key(KeyCode::Char('a')));
    app.on_key(key(KeyCode::Char('b')));
    assert_eq!(app.command_input, "ab");

    app.on_key(key(KeyCode::Backspace));
    assert_eq!(app.command_input, "a");
}

#[test]
fn test_modules_view_navigation() {
    let mut app = App::new();
    app.current_view = View::Modules;

    app.modules = vec![
        crate::logoscore::ModuleInfo {
            name: "waku".into(),
            version: Some("0.1.0".into()),
            status: "loaded".into(),
            uptime_seconds: None,
        },
        crate::logoscore::ModuleInfo {
            name: "chat".into(),
            version: Some("0.2.0".into()),
            status: "not_loaded".into(),
            uptime_seconds: None,
        },
        crate::logoscore::ModuleInfo {
            name: "storage".into(),
            version: Some("0.3.0".into()),
            status: "loaded".into(),
            uptime_seconds: None,
        },
    ];

    assert_eq!(app.module_list_index, None);

    app.on_key(key(KeyCode::Char('j')));
    assert_eq!(app.module_list_index, Some(0));

    app.on_key(key(KeyCode::Char('j')));
    assert_eq!(app.module_list_index, Some(1));

    app.on_key(key(KeyCode::Char('j')));
    assert_eq!(app.module_list_index, Some(2));

    // Should stop at last
    app.on_key(key(KeyCode::Char('j')));
    assert_eq!(app.module_list_index, Some(2));

    app.on_key(key(KeyCode::Char('k')));
    assert_eq!(app.module_list_index, Some(1));

    app.on_key(key(KeyCode::Char('k')));
    assert_eq!(app.module_list_index, Some(0));

    // Should stop at first
    app.on_key(key(KeyCode::Char('k')));
    assert_eq!(app.module_list_index, Some(0));
}

#[test]
fn test_call_view_focus_cycling() {
    let mut app = App::new();
    app.current_view = View::Call;

    assert_eq!(app.call_focus, CallFocus::Module);

    app.on_key(key(KeyCode::Tab));
    assert_eq!(app.call_focus, CallFocus::Method);

    app.on_key(key(KeyCode::Tab));
    assert_eq!(app.call_focus, CallFocus::Args);

    app.on_key(key(KeyCode::Tab));
    assert_eq!(app.call_focus, CallFocus::Execute);

    app.on_key(key(KeyCode::Tab));
    assert_eq!(app.call_focus, CallFocus::Module);
}

#[test]
fn test_call_view_text_input() {
    let mut app = App::new();
    app.current_view = View::Call;

    // Type module name
    app.on_key(key(KeyCode::Char('c')));
    app.on_key(key(KeyCode::Char('h')));
    app.on_key(key(KeyCode::Char('a')));
    app.on_key(key(KeyCode::Char('t')));
    assert_eq!(app.call_module_input, "chat");

    // Tab to method
    app.on_key(key(KeyCode::Tab));
    app.on_key(key(KeyCode::Char('s')));
    app.on_key(key(KeyCode::Char('e')));
    app.on_key(key(KeyCode::Char('n')));
    app.on_key(key(KeyCode::Char('d')));
    assert_eq!(app.call_method_input, "send");

    // Tab to args
    app.on_key(key(KeyCode::Tab));
    app.on_key(key(KeyCode::Char('h')));
    app.on_key(key(KeyCode::Char('i')));
    assert_eq!(app.call_args_input, "hi");

    // Backspace
    app.on_key(key(KeyCode::Backspace));
    assert_eq!(app.call_args_input, "h");
}

#[test]
fn test_events_view_focus_cycling() {
    let mut app = App::new();
    app.current_view = View::Events;

    assert_eq!(app.events_focus, EventsFocus::Module);

    app.on_key(key(KeyCode::Tab));
    assert_eq!(app.events_focus, EventsFocus::Event);

    app.on_key(key(KeyCode::Tab));
    assert_eq!(app.events_focus, EventsFocus::Module);
}

#[test]
fn test_events_view_text_input() {
    let mut app = App::new();
    app.current_view = View::Events;

    app.on_key(key(KeyCode::Char('c')));
    app.on_key(key(KeyCode::Char('h')));
    app.on_key(key(KeyCode::Char('a')));
    app.on_key(key(KeyCode::Char('t')));
    assert_eq!(app.events_module_input, "chat");

    app.on_key(key(KeyCode::Tab));
    app.on_key(key(KeyCode::Char('m')));
    app.on_key(key(KeyCode::Char('s')));
    app.on_key(key(KeyCode::Char('g')));
    assert_eq!(app.events_event_input, "msg");
}

#[test]
fn test_module_detail_esc_closes() {
    let mut app = App::new();
    app.current_view = View::Modules;
    app.module_detail = Some(crate::logoscore::ModuleDetail {
        name: "test".into(),
        ..Default::default()
    });

    app.on_key(key(KeyCode::Esc));
    assert!(app.module_detail.is_none());
}

#[test]
fn test_view_next_prev() {
    assert_eq!(View::Dashboard.next(), View::Modules);
    assert_eq!(View::Modules.next(), View::Call);
    assert_eq!(View::Call.next(), View::Events);
    assert_eq!(View::Events.next(), View::Dashboard);

    assert_eq!(View::Dashboard.prev(), View::Events);
    assert_eq!(View::Modules.prev(), View::Dashboard);
}
