use std::sync::mpsc;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use crate::logoscore::{DaemonStatus, LogoscoreClient, ModuleDetail, ModuleInfo, ModuleStats};
use crate::views::View;

const REFRESH_INTERVAL: Duration = Duration::from_secs(3);

fn fuzzy_match(haystack: &str, needle: &str) -> bool {
    let mut hay = haystack.chars();
    for ch in needle.chars() {
        loop {
            match hay.next() {
                Some(h) if h == ch => break,
                Some(_) => continue,
                None => return false,
            }
        }
    }
    true
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CallFocus {
    Module,
    Method,
    Args,
    Execute,
}

impl CallFocus {
    pub fn next(self) -> Self {
        match self {
            CallFocus::Module => CallFocus::Method,
            CallFocus::Method => CallFocus::Args,
            CallFocus::Args => CallFocus::Execute,
            CallFocus::Execute => CallFocus::Module,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EventsFocus {
    Module,
    Event,
}

impl EventsFocus {
    pub fn next(self) -> Self {
        match self {
            EventsFocus::Module => EventsFocus::Event,
            EventsFocus::Event => EventsFocus::Module,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum InputMode {
    Normal,
    Command,
}

#[derive(Debug, Clone)]
pub struct CallHistoryEntry {
    pub module: String,
    pub method: String,
    pub args: String,
    pub result: String,
    pub success: bool,
}

pub struct App {
    pub current_view: View,
    pub show_help: bool,
    pub input_mode: InputMode,
    pub command_input: String,
    pub should_quit: bool,

    // Dashboard
    pub daemon_status: Option<DaemonStatus>,
    pub module_stats: Vec<ModuleStats>,

    // Modules
    pub modules: Vec<ModuleInfo>,
    pub module_list_index: Option<usize>,
    pub module_detail: Option<ModuleDetail>,
    pub method_list_index: Option<usize>,

    // Call
    pub call_focus: CallFocus,
    pub call_module_input: String,
    pub call_method_input: String,
    pub call_args_input: String,
    pub call_executing: bool,
    pub call_history: Vec<CallHistoryEntry>,
    pub call_dropdown_index: Option<usize>,
    pub call_module_methods: Vec<crate::logoscore::MethodInfo>,
    pub call_methods_module: String,

    // Events
    pub events_focus: EventsFocus,
    pub events_module_input: String,
    pub events_event_input: String,
    pub event_log: Vec<String>,
    pub event_stream_active: bool,

    // Status bar
    pub last_error: Option<String>,
    pub status_message: Option<String>,

    // Branding
    pub logo_index: usize,

    // Background work
    bg_receiver: mpsc::Receiver<BgMessage>,
    bg_sender: mpsc::Sender<BgMessage>,
    last_refresh: Instant,
}

enum BgMessage {
    StatusResult(crate::logoscore::Result<DaemonStatus>),
    ModulesResult(crate::logoscore::Result<Vec<ModuleInfo>>),
    StatsResult(crate::logoscore::Result<Vec<ModuleStats>>),
    ModuleInfoResult(crate::logoscore::Result<ModuleDetail>),
    LoadResult(String, crate::logoscore::Result<crate::logoscore::CommandResult>),
    UnloadResult(String, crate::logoscore::Result<crate::logoscore::CommandResult>),
    ReloadResult(String, crate::logoscore::Result<crate::logoscore::CommandResult>),
    CallResult(String, String, String, crate::logoscore::Result<serde_json::Value>),
    CallMethodsResult(String, crate::logoscore::Result<ModuleDetail>),
    EventLine(String),
}

// Messages are sent from background threads
unsafe impl Send for BgMessage {}

impl App {
    pub fn new() -> Self {
        let (tx, rx) = mpsc::channel();
        let nanos = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|d| d.as_nanos() as usize)
            .unwrap_or(0);
        let logo_index = (nanos ^ std::process::id() as usize) % 11;
        Self {
            current_view: View::Dashboard,
            show_help: false,
            input_mode: InputMode::Normal,
            command_input: String::new(),
            should_quit: false,

            daemon_status: None,
            module_stats: Vec::new(),

            modules: Vec::new(),
            module_list_index: None,
            module_detail: None,
            method_list_index: None,

            call_focus: CallFocus::Module,
            call_module_input: String::new(),
            call_method_input: String::new(),
            call_args_input: String::new(),
            call_executing: false,
            call_history: Vec::new(),
            call_dropdown_index: None,
            call_module_methods: Vec::new(),
            call_methods_module: String::new(),

            events_focus: EventsFocus::Module,
            events_module_input: String::new(),
            events_event_input: String::new(),
            event_log: Vec::new(),
            event_stream_active: false,

            last_error: None,
            status_message: None,

            logo_index,

            bg_receiver: rx,
            bg_sender: tx,
            last_refresh: Instant::now() - REFRESH_INTERVAL,
        }
    }

    pub fn tick(&mut self) {
        self.process_bg_messages();

        if self.last_refresh.elapsed() >= REFRESH_INTERVAL {
            self.refresh_data();
            self.last_refresh = Instant::now();
        }
    }

    fn process_bg_messages(&mut self) {
        while let Ok(msg) = self.bg_receiver.try_recv() {
            match msg {
                BgMessage::StatusResult(Ok(status)) => {
                    self.daemon_status = Some(status);
                    self.last_error = None;
                }
                BgMessage::StatusResult(Err(e)) => {
                    self.daemon_status = None;
                    self.last_error = Some(e.to_string());
                }
                BgMessage::ModulesResult(Ok(modules)) => {
                    self.modules = modules;
                    if self.module_list_index.is_some() && self.modules.is_empty() {
                        self.module_list_index = None;
                    } else if let Some(idx) = self.module_list_index {
                        if idx >= self.modules.len() {
                            self.module_list_index =
                                Some(self.modules.len().saturating_sub(1));
                        }
                    }
                }
                BgMessage::ModulesResult(Err(_)) => {}
                BgMessage::StatsResult(Ok(stats)) => {
                    self.module_stats = stats;
                }
                BgMessage::StatsResult(Err(_)) => {}
                BgMessage::ModuleInfoResult(Ok(detail)) => {
                    self.module_detail = Some(detail);
                    self.method_list_index = None;
                }
                BgMessage::ModuleInfoResult(Err(e)) => {
                    self.status_message = Some(format!("Error: {}", e));
                }
                BgMessage::LoadResult(name, Ok(_)) => {
                    self.status_message = Some(format!("Loaded: {}", name));
                    self.trigger_modules_refresh();
                }
                BgMessage::LoadResult(name, Err(e)) => {
                    self.status_message = Some(format!("Load {} failed: {}", name, e));
                }
                BgMessage::UnloadResult(name, Ok(_)) => {
                    self.status_message = Some(format!("Unloaded: {}", name));
                    self.module_detail = None;
                    self.trigger_modules_refresh();
                }
                BgMessage::UnloadResult(name, Err(e)) => {
                    self.status_message = Some(format!("Unload {} failed: {}", name, e));
                }
                BgMessage::ReloadResult(name, Ok(_)) => {
                    self.status_message = Some(format!("Reloaded: {}", name));
                    self.trigger_modules_refresh();
                }
                BgMessage::ReloadResult(name, Err(e)) => {
                    self.status_message = Some(format!("Reload {} failed: {}", name, e));
                }
                BgMessage::CallMethodsResult(module_name, Ok(detail)) => {
                    if self.call_module_input == module_name {
                        self.call_module_methods = detail.methods;
                        self.call_methods_module = module_name;
                    }
                }
                BgMessage::CallMethodsResult(_, Err(_)) => {}
                BgMessage::CallResult(module, method, args, result) => {
                    self.call_executing = false;
                    let (result_str, success) = match &result {
                        Ok(v) => (
                            serde_json::to_string_pretty(v).unwrap_or_else(|_| v.to_string()),
                            true,
                        ),
                        Err(e) => (e.to_string(), false),
                    };
                    self.call_history.push(CallHistoryEntry {
                        module,
                        method,
                        args,
                        result: result_str,
                        success,
                    });
                }
                BgMessage::EventLine(line) => {
                    self.event_log.push(line);
                    const MAX_LOG: usize = 1000;
                    if self.event_log.len() > MAX_LOG {
                        self.event_log.drain(0..self.event_log.len() - MAX_LOG);
                    }
                }
            }
        }
    }

    fn refresh_data(&mut self) {
        self.spawn_status_refresh();
        self.trigger_modules_refresh();
        self.spawn_stats_refresh();
    }

    fn spawn_status_refresh(&self) {
        let tx = self.bg_sender.clone();
        let client = LogoscoreClient::new();
        std::thread::spawn(move || {
            let result = client.status();
            let _ = tx.send(BgMessage::StatusResult(result));
        });
    }

    fn trigger_modules_refresh(&self) {
        let tx = self.bg_sender.clone();
        let client = LogoscoreClient::new();
        std::thread::spawn(move || {
            let result = client.list_modules(None);
            let _ = tx.send(BgMessage::ModulesResult(result));
        });
    }

    fn spawn_stats_refresh(&self) {
        let tx = self.bg_sender.clone();
        let client = LogoscoreClient::new();
        std::thread::spawn(move || {
            let result = client.stats();
            let _ = tx.send(BgMessage::StatsResult(result));
        });
    }

    // --- Input handling ---

    pub fn on_key(&mut self, key: crossterm::event::KeyEvent) {
        use crossterm::event::{KeyCode, KeyModifiers};

        if self.show_help {
            match key.code {
                KeyCode::Char('?') | KeyCode::Esc => self.show_help = false,
                _ => {}
            }
            return;
        }

        if self.input_mode == InputMode::Command {
            match key.code {
                KeyCode::Esc => {
                    self.input_mode = InputMode::Normal;
                    self.command_input.clear();
                }
                KeyCode::Enter => {
                    self.execute_command();
                    self.input_mode = InputMode::Normal;
                }
                KeyCode::Backspace => {
                    self.command_input.pop();
                }
                KeyCode::Char(c) => {
                    self.command_input.push(c);
                }
                _ => {}
            }
            return;
        }

        // View-specific text input handling
        match self.current_view {
            View::Call => {
                if self.handle_call_input(key) {
                    return;
                }
            }
            View::Events => {
                if self.handle_events_input(key) {
                    return;
                }
            }
            _ => {}
        }

        // Global keys
        match key.code {
            KeyCode::Char('q') => self.should_quit = true,
            KeyCode::Char('?') => self.show_help = true,
            KeyCode::Char(':') => {
                self.input_mode = InputMode::Command;
                self.command_input.clear();
            }
            KeyCode::Char('1') => self.current_view = View::Dashboard,
            KeyCode::Char('2') => self.current_view = View::Modules,
            KeyCode::Char('3') => self.current_view = View::Call,
            KeyCode::Char('4') => self.current_view = View::Events,
            KeyCode::Tab => {
                if key.modifiers.contains(KeyModifiers::SHIFT) {
                    self.current_view = self.current_view.prev();
                } else {
                    self.current_view = self.current_view.next();
                }
            }
            KeyCode::BackTab => {
                self.current_view = self.current_view.prev();
            }
            _ => {
                // View-specific non-text keys
                match self.current_view {
                    View::Modules => self.handle_modules_key(key),
                    _ => {}
                }
            }
        }
    }

    fn handle_modules_key(&mut self, key: crossterm::event::KeyEvent) {
        use crossterm::event::KeyCode;

        match key.code {
            KeyCode::Down | KeyCode::Char('j') => {
                if !self.modules.is_empty() {
                    if self.module_detail.is_some() && self.method_list_index.is_some() {
                        // Navigate methods
                        if let Some(detail) = &self.module_detail {
                            let max = detail.methods.len().saturating_sub(1);
                            self.method_list_index =
                                Some(self.method_list_index.unwrap_or(0).min(max).saturating_add(1).min(max));
                        }
                    } else {
                        let max = self.modules.len().saturating_sub(1);
                        let next = self.module_list_index.map(|i| (i + 1).min(max)).unwrap_or(0);
                        self.module_list_index = Some(next);
                    }
                }
            }
            KeyCode::Up | KeyCode::Char('k') => {
                if !self.modules.is_empty() {
                    if self.module_detail.is_some() && self.method_list_index.is_some() {
                        self.method_list_index =
                            Some(self.method_list_index.unwrap_or(0).saturating_sub(1));
                    } else {
                        let prev = self
                            .module_list_index
                            .map(|i| i.saturating_sub(1))
                            .unwrap_or(0);
                        self.module_list_index = Some(prev);
                    }
                }
            }
            KeyCode::Enter => {
                if let Some(idx) = self.module_list_index {
                    if let Some(m) = self.modules.get(idx) {
                        let name = m.name.clone();
                        let tx = self.bg_sender.clone();
                        let client = LogoscoreClient::new();
                        std::thread::spawn(move || {
                            let result = client.module_info(&name);
                            let _ = tx.send(BgMessage::ModuleInfoResult(result));
                        });
                    }
                }
            }
            KeyCode::Esc => {
                if self.method_list_index.is_some() {
                    self.method_list_index = None;
                } else {
                    self.module_detail = None;
                }
            }
            KeyCode::Char('l') => {
                if let Some(idx) = self.module_list_index {
                    if let Some(m) = self.modules.get(idx) {
                        let name = m.name.clone();
                        let tx = self.bg_sender.clone();
                        let client = LogoscoreClient::new();
                        std::thread::spawn(move || {
                            let result = client.load_module(&name);
                            let _ = tx.send(BgMessage::LoadResult(name, result));
                        });
                    }
                }
            }
            KeyCode::Char('u') => {
                if let Some(idx) = self.module_list_index {
                    if let Some(m) = self.modules.get(idx) {
                        let name = m.name.clone();
                        let tx = self.bg_sender.clone();
                        let client = LogoscoreClient::new();
                        std::thread::spawn(move || {
                            let result = client.unload_module(&name);
                            let _ = tx.send(BgMessage::UnloadResult(name, result));
                        });
                    }
                }
            }
            KeyCode::Char('r') => {
                if let Some(idx) = self.module_list_index {
                    if let Some(m) = self.modules.get(idx) {
                        let name = m.name.clone();
                        let tx = self.bg_sender.clone();
                        let client = LogoscoreClient::new();
                        std::thread::spawn(move || {
                            let result = client.reload_module(&name);
                            let _ = tx.send(BgMessage::ReloadResult(name, result));
                        });
                    }
                }
            }
            _ => {}
        }
    }

    pub fn module_suggestions(&self) -> Vec<String> {
        let names: Vec<String> = self.modules.iter().map(|m| m.name.clone()).collect();
        if self.call_module_input.is_empty() {
            return names;
        }
        let input = self.call_module_input.to_lowercase();
        if names.iter().any(|n| n.to_lowercase() == input) {
            return Vec::new();
        }
        names
            .into_iter()
            .filter(|n| fuzzy_match(&n.to_lowercase(), &input))
            .collect()
    }

    pub fn method_suggestions(&self) -> Vec<(String, String)> {
        if self.call_module_methods.is_empty() {
            return Vec::new();
        }
        let items: Vec<(String, String)> = self
            .call_module_methods
            .iter()
            .map(|m| {
                let params: Vec<String> = m
                    .parameters
                    .iter()
                    .map(|p| {
                        if p.param_type.is_empty() {
                            p.name.clone()
                        } else {
                            format!("{}: {}", p.name, p.param_type)
                        }
                    })
                    .collect();
                let ret = if m.return_type.is_empty() {
                    String::new()
                } else {
                    format!(" -> {}", m.return_type)
                };
                let display = format!("{}({}){}", m.name, params.join(", "), ret);
                (m.name.clone(), display)
            })
            .collect();

        if self.call_method_input.is_empty() {
            return items;
        }
        let input = self.call_method_input.to_lowercase();
        if items.iter().any(|(n, _)| n.to_lowercase() == input) {
            return Vec::new();
        }
        items
            .into_iter()
            .filter(|(n, _)| fuzzy_match(&n.to_lowercase(), &input))
            .collect()
    }

    fn accept_call_suggestion(&mut self) {
        if let Some(idx) = self.call_dropdown_index {
            match self.call_focus {
                CallFocus::Module => {
                    let suggestions = self.module_suggestions();
                    if let Some(name) = suggestions.get(idx) {
                        self.call_module_input = name.clone();
                    }
                }
                CallFocus::Method => {
                    let suggestions = self.method_suggestions();
                    if let Some((name, _)) = suggestions.get(idx) {
                        self.call_method_input = name.clone();
                    }
                }
                _ => {}
            }
            self.call_dropdown_index = None;
        }
    }

    fn call_suggestion_count(&self) -> usize {
        match self.call_focus {
            CallFocus::Module => self.module_suggestions().len(),
            CallFocus::Method => self.method_suggestions().len(),
            _ => 0,
        }
    }

    fn maybe_fetch_call_methods(&mut self) {
        let module_name = self.call_module_input.clone();
        if module_name.is_empty() {
            self.call_module_methods.clear();
            self.call_methods_module.clear();
            return;
        }
        if module_name == self.call_methods_module {
            return;
        }
        if self.modules.iter().any(|m| m.name == module_name) {
            self.call_methods_module = module_name.clone();
            let tx = self.bg_sender.clone();
            let client = LogoscoreClient::new();
            std::thread::spawn(move || {
                let result = client.module_info(&module_name);
                let _ = tx.send(BgMessage::CallMethodsResult(module_name, result));
            });
        }
    }

    fn handle_call_input(&mut self, key: crossterm::event::KeyEvent) -> bool {
        use crossterm::event::KeyCode;

        let is_text_focus = matches!(
            self.call_focus,
            CallFocus::Module | CallFocus::Method | CallFocus::Args
        );

        match key.code {
            KeyCode::Tab => {
                self.accept_call_suggestion();
                self.call_focus = self.call_focus.next();
                self.call_dropdown_index = None;
                self.maybe_fetch_call_methods();
                true
            }
            KeyCode::Down
                if matches!(self.call_focus, CallFocus::Module | CallFocus::Method) =>
            {
                let count = self.call_suggestion_count();
                if count > 0 {
                    self.call_dropdown_index = Some(
                        self.call_dropdown_index
                            .map(|i| (i + 1).min(count - 1))
                            .unwrap_or(0),
                    );
                }
                true
            }
            KeyCode::Up
                if matches!(self.call_focus, CallFocus::Module | CallFocus::Method) =>
            {
                if let Some(idx) = self.call_dropdown_index {
                    self.call_dropdown_index = if idx == 0 { None } else { Some(idx - 1) };
                }
                true
            }
            KeyCode::Enter => match self.call_focus {
                CallFocus::Execute => {
                    self.execute_call();
                    true
                }
                CallFocus::Module | CallFocus::Method | CallFocus::Args => {
                    self.accept_call_suggestion();
                    self.call_focus = self.call_focus.next();
                    self.call_dropdown_index = None;
                    self.maybe_fetch_call_methods();
                    true
                }
            },
            KeyCode::Backspace if is_text_focus => match self.call_focus {
                CallFocus::Module => {
                    self.call_module_input.pop();
                    self.call_dropdown_index = None;
                    if self.call_module_input != self.call_methods_module {
                        self.call_module_methods.clear();
                        self.call_methods_module.clear();
                    }
                    self.maybe_fetch_call_methods();
                    true
                }
                CallFocus::Method => {
                    self.call_method_input.pop();
                    self.call_dropdown_index = None;
                    true
                }
                CallFocus::Args => {
                    self.call_args_input.pop();
                    true
                }
                _ => false,
            },
            KeyCode::Char(c) if is_text_focus => {
                match self.call_focus {
                    CallFocus::Module | CallFocus::Method => {
                        if matches!(c, '1'..='4' | 'q' | '?' | ':') {
                            return false;
                        }
                        if self.call_focus == CallFocus::Module {
                            self.call_module_input.push(c);
                            self.call_dropdown_index = None;
                            self.maybe_fetch_call_methods();
                        } else {
                            self.call_method_input.push(c);
                            self.call_dropdown_index = None;
                        }
                        true
                    }
                    CallFocus::Args => {
                        self.call_args_input.push(c);
                        true
                    }
                    _ => false,
                }
            }
            _ => false,
        }
    }

    fn handle_events_input(&mut self, key: crossterm::event::KeyEvent) -> bool {
        use crossterm::event::KeyCode;

        match key.code {
            KeyCode::Tab => {
                self.events_focus = self.events_focus.next();
                true
            }
            KeyCode::Esc if self.event_stream_active => {
                self.event_stream_active = false;
                true
            }
            KeyCode::Enter => {
                if !self.event_stream_active
                    && !self.events_module_input.is_empty()
                    && !self.events_event_input.is_empty()
                {
                    self.start_watching();
                }
                true
            }
            KeyCode::Backspace => match self.events_focus {
                EventsFocus::Module if !self.event_stream_active => {
                    self.events_module_input.pop();
                    true
                }
                EventsFocus::Event if !self.event_stream_active => {
                    self.events_event_input.pop();
                    true
                }
                _ => false,
            },
            KeyCode::Char(c) if !self.event_stream_active => {
                if matches!(c, '1'..='4' | 'q' | '?' | ':') {
                    return false;
                }
                match self.events_focus {
                    EventsFocus::Module => {
                        self.events_module_input.push(c);
                        true
                    }
                    EventsFocus::Event => {
                        self.events_event_input.push(c);
                        true
                    }
                }
            }
            _ => false,
        }
    }

    fn execute_call(&mut self) {
        if self.call_module_input.is_empty() || self.call_method_input.is_empty() {
            return;
        }

        self.call_executing = true;
        let module = self.call_module_input.clone();
        let method = self.call_method_input.clone();
        let args_str = self.call_args_input.clone();
        let args: Vec<String> = if args_str.trim().is_empty() {
            Vec::new()
        } else {
            args_str
                .split_whitespace()
                .map(|s| s.to_string())
                .collect()
        };

        let tx = self.bg_sender.clone();
        let client = LogoscoreClient::new();
        std::thread::spawn(move || {
            let result = client.call_method(&module, &method, &args);
            let _ = tx.send(BgMessage::CallResult(
                module,
                method,
                args_str,
                result,
            ));
        });
    }

    fn start_watching(&mut self) {
        let module = self.events_module_input.clone();
        let event = self.events_event_input.clone();
        let tx = self.bg_sender.clone();
        let client = LogoscoreClient::new();

        match client.watch(&module, &event) {
            Ok(stream) => {
                self.event_stream_active = true;
                self.event_log
                    .push(format!("--- Watching {}.{} ---", module, event));

                std::thread::spawn(move || loop {
                    match stream.try_recv() {
                        Some(line) => {
                            if tx.send(BgMessage::EventLine(line)).is_err() {
                                break;
                            }
                        }
                        None => {
                            std::thread::sleep(Duration::from_millis(50));
                        }
                    }
                });
            }
            Err(e) => {
                self.status_message = Some(format!("Watch failed: {}", e));
            }
        }
    }

    fn execute_command(&mut self) {
        let cmd = self.command_input.trim().to_string();
        self.command_input.clear();

        if cmd.is_empty() {
            return;
        }

        let parts: Vec<&str> = cmd.split_whitespace().collect();
        match parts.first().copied() {
            Some("quit") | Some("q") => self.should_quit = true,
            Some("status") => self.spawn_status_refresh(),
            Some("refresh") => self.refresh_data(),
            Some("stop") => {
                let tx = self.bg_sender.clone();
                let client = LogoscoreClient::new();
                std::thread::spawn(move || {
                    let result = client.stop();
                    match result {
                        Ok(_) => {
                            let _ =
                                tx.send(BgMessage::StatusResult(Err(crate::logoscore::Error::NoDaemon(
                                    "Daemon stopped".into(),
                                ))));
                        }
                        Err(e) => {
                            let _ = tx.send(BgMessage::StatusResult(Err(e)));
                        }
                    }
                });
            }
            Some("load") if parts.len() > 1 => {
                let name = parts[1].to_string();
                let tx = self.bg_sender.clone();
                let client = LogoscoreClient::new();
                std::thread::spawn(move || {
                    let result = client.load_module(&name);
                    let _ = tx.send(BgMessage::LoadResult(name, result));
                });
            }
            Some("unload") if parts.len() > 1 => {
                let name = parts[1].to_string();
                let tx = self.bg_sender.clone();
                let client = LogoscoreClient::new();
                std::thread::spawn(move || {
                    let result = client.unload_module(&name);
                    let _ = tx.send(BgMessage::UnloadResult(name, result));
                });
            }
            _ => {
                self.status_message = Some(format!("Unknown command: {}", cmd));
            }
        }
    }
}

#[cfg(test)]
mod tests;
