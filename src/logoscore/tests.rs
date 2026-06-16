use super::*;
use std::cell::RefCell;

struct MockRunner {
    responses: RefCell<std::collections::VecDeque<(i32, String)>>,
}

impl MockRunner {
    fn new(responses: Vec<(i32, &str)>) -> Self {
        Self {
            responses: RefCell::new(
                responses
                    .into_iter()
                    .map(|(code, s)| (code, s.to_string()))
                    .collect(),
            ),
        }
    }

    fn single(code: i32, json: &str) -> Self {
        Self::new(vec![(code, json)])
    }
}

impl CommandRunner for MockRunner {
    fn run(&self, _args: &[&str]) -> std::result::Result<(i32, String), String> {
        match self.responses.borrow_mut().pop_front() {
            Some(resp) => Ok(resp),
            None => Err("No more mock responses".into()),
        }
    }
}

#[test]
fn test_status_parses_running_daemon() {
    let json = r#"{
        "daemon": {"status": "running", "pid": 12345, "uptime_seconds": 3600, "version": "1.0"},
        "modules_summary": {"loaded": 2, "crashed": 0, "not_loaded": 1},
        "modules": [
            {"name": "waku", "status": "loaded"},
            {"name": "chat", "status": "loaded"},
            {"name": "delivery", "status": "not_loaded"}
        ]
    }"#;

    let client = LogoscoreClient::with_runner(MockRunner::single(0, json));
    let status = client.status().unwrap();

    assert_eq!(status.daemon.status, "running");
    assert_eq!(status.daemon.pid, Some(12345));
    assert_eq!(status.daemon.uptime_seconds, Some(3600));
    assert_eq!(status.modules_summary.loaded, 2);
    assert_eq!(status.modules_summary.crashed, 0);
    assert_eq!(status.modules_summary.not_loaded, 1);
    assert_eq!(status.modules.len(), 3);
}

#[test]
fn test_list_modules_parses_array() {
    let json = r#"[
        {"name": "waku", "version": "0.1.0", "status": "loaded", "uptime_seconds": 8040},
        {"name": "chat", "version": "0.2.0", "status": "crashed"}
    ]"#;

    let client = LogoscoreClient::with_runner(MockRunner::single(0, json));
    let modules = client.list_modules(None).unwrap();

    assert_eq!(modules.len(), 2);
    assert_eq!(modules[0].name, "waku");
    assert_eq!(modules[0].version.as_deref(), Some("0.1.0"));
    assert_eq!(modules[0].status, "loaded");
    assert_eq!(modules[0].uptime_seconds, Some(8040));
    assert_eq!(modules[1].name, "chat");
    assert_eq!(modules[1].status, "crashed");
    assert_eq!(modules[1].uptime_seconds, None);
}

#[test]
fn test_module_info_with_methods() {
    // Schema as emitted by current logoscore-cli `module-info` (post-#37):
    // each method carries `parameters`/`returnType`/`description`, plus
    // `signature`/`isInvokable` which the TUI does not model and must ignore.
    let json = r#"{
        "name": "chat",
        "version": "0.2.0",
        "status": "loaded",
        "pid": 23457,
        "uptime_seconds": 8040,
        "dependencies": ["waku", "store"],
        "methods": [
            {
                "name": "send_message",
                "signature": "send_message(QString)",
                "returnType": "QString",
                "isInvokable": true,
                "description": "Sends a chat message to the active channel.",
                "parameters": [{"name": "text", "type": "QString"}]
            },
            {
                "name": "get_history",
                "signature": "get_history()",
                "returnType": "QVariantList",
                "isInvokable": true,
                "parameters": []
            }
        ]
    }"#;

    let client = LogoscoreClient::with_runner(MockRunner::single(0, json));
    let detail = client.module_info("chat").unwrap();

    assert_eq!(detail.name, "chat");
    assert_eq!(detail.version.as_deref(), Some("0.2.0"));
    assert_eq!(detail.status, "loaded");
    assert_eq!(detail.pid, Some(23457));
    assert_eq!(detail.dependencies, vec!["waku", "store"]);
    assert_eq!(detail.methods.len(), 2);
    assert_eq!(detail.methods[0].name, "send_message");
    assert_eq!(detail.methods[0].parameters.len(), 1);
    assert_eq!(detail.methods[0].parameters[0].name, "text");
    assert_eq!(detail.methods[0].parameters[0].param_type, "QString");
    assert_eq!(detail.methods[0].return_type, "QString");
    assert_eq!(
        detail.methods[0].description,
        "Sends a chat message to the active channel."
    );
    // Undocumented method: description defaults to empty.
    assert_eq!(detail.methods[1].return_type, "QVariantList");
    assert!(detail.methods[1].description.is_empty());
}

#[test]
fn test_stats_parses_array() {
    let json = r#"[
        {"name": "waku", "pid": 23456, "cpu_percent": 2.1, "memory_mb": 48.3},
        {"name": "chat", "pid": 23457, "cpu_percent": 0.4, "memory_mb": 22.1}
    ]"#;

    let client = LogoscoreClient::with_runner(MockRunner::single(0, json));
    let stats = client.stats().unwrap();

    assert_eq!(stats.len(), 2);
    assert_eq!(stats[0].name, "waku");
    assert_eq!(stats[0].pid, 23456);
    assert!((stats[0].cpu_percent - 2.1).abs() < 0.01);
    assert!((stats[0].memory_mb - 48.3).abs() < 0.01);
}

#[test]
fn test_load_module_success() {
    let json = r#"{"status": "ok", "module": "waku", "version": "0.1.0"}"#;

    let client = LogoscoreClient::with_runner(MockRunner::single(0, json));
    let result = client.load_module("waku").unwrap();

    assert_eq!(result.status, "ok");
    assert_eq!(result.module.as_deref(), Some("waku"));
}

#[test]
fn test_load_module_not_found() {
    let json = r#"{"status": "error", "code": "MODULE_NOT_FOUND", "message": "Module 'nonexistent' not found."}"#;

    let client = LogoscoreClient::with_runner(MockRunner::single(3, json));
    let result = client.load_module("nonexistent");

    assert!(result.is_err());
    match result.unwrap_err() {
        Error::ModuleError(msg) => assert!(msg.contains("not found")),
        other => panic!("Expected ModuleError, got {:?}", other),
    }
}

#[test]
fn test_no_daemon_error() {
    let json = r#"{"status": "error", "code": "NO_DAEMON", "message": "No running logoscore daemon. Start one with: logoscore -D"}"#;

    let client = LogoscoreClient::with_runner(MockRunner::single(2, json));
    let result = client.status();

    assert!(result.is_err());
    match result.unwrap_err() {
        Error::NoDaemon(msg) => assert!(msg.contains("No running")),
        other => panic!("Expected NoDaemon, got {:?}", other),
    }
}

#[test]
fn test_call_method_success() {
    let json = r#"{"status": "ok", "module": "chat", "method": "send_message", "result": "message sent (id: msg_123)"}"#;

    let client = LogoscoreClient::with_runner(MockRunner::single(0, json));
    let result = client
        .call_method("chat", "send_message", &["hello".to_string()])
        .unwrap();

    assert_eq!(result["status"], "ok");
    assert_eq!(result["result"], "message sent (id: msg_123)");
}

#[test]
fn test_call_method_not_found() {
    let json = r#"{"status": "error", "code": "METHOD_NOT_FOUND", "message": "Method 'bad' not found on module 'chat'."}"#;

    let client = LogoscoreClient::with_runner(MockRunner::single(4, json));
    let result = client.call_method("chat", "bad", &[]);

    assert!(result.is_err());
    match result.unwrap_err() {
        Error::MethodError(msg) => assert!(msg.contains("not found")),
        other => panic!("Expected MethodError, got {:?}", other),
    }
}

#[test]
fn test_call_method_module_not_loaded() {
    let json = r#"{"status": "error", "code": "MODULE_NOT_LOADED", "message": "Module 'delivery' is not loaded."}"#;

    let client = LogoscoreClient::with_runner(MockRunner::single(3, json));
    let result = client.call_method("delivery", "send_package", &[]);

    assert!(result.is_err());
    match result.unwrap_err() {
        Error::ModuleError(msg) => assert!(msg.contains("not loaded")),
        other => panic!("Expected ModuleError, got {:?}", other),
    }
}

#[test]
fn test_unload_module_success() {
    let json = r#"{"status": "ok", "module": "waku"}"#;

    let client = LogoscoreClient::with_runner(MockRunner::single(0, json));
    let result = client.unload_module("waku").unwrap();

    assert_eq!(result.status, "ok");
}

#[test]
fn test_reload_module_success() {
    let json = r#"{"action": "reload", "module": "chat", "version": "0.2.0", "status": "loaded", "pid": 51203}"#;

    let client = LogoscoreClient::with_runner(MockRunner::single(0, json));
    let result = client.reload_module("chat").unwrap();

    assert_eq!(result.module.as_deref(), Some("chat"));
}

#[test]
fn test_stop_success() {
    let json = r#"{"status": "ok", "message": "Daemon shutting down."}"#;

    let client = LogoscoreClient::with_runner(MockRunner::single(0, json));
    let result = client.stop().unwrap();

    assert_eq!(result.status, "ok");
    assert_eq!(result.message.as_deref(), Some("Daemon shutting down."));
}

#[test]
fn test_empty_response_error() {
    let client = LogoscoreClient::with_runner(MockRunner::single(1, ""));
    let result = client.status();

    assert!(result.is_err());
    match result.unwrap_err() {
        Error::CommandFailed(msg) => assert!(msg.contains("Empty response")),
        other => panic!("Expected CommandFailed, got {:?}", other),
    }
}

#[test]
fn test_malformed_json_error() {
    let client = LogoscoreClient::with_runner(MockRunner::single(0, "not json {{{"));
    let result = client.status();

    assert!(result.is_err());
    match result.unwrap_err() {
        Error::ParseError(_) => {}
        other => panic!("Expected ParseError, got {:?}", other),
    }
}

#[test]
fn test_status_not_running() {
    let json = r#"{
        "daemon": {"status": "not_running"},
        "modules_summary": {"loaded": 0, "crashed": 0, "not_loaded": 0},
        "modules": []
    }"#;

    let client = LogoscoreClient::with_runner(MockRunner::single(0, json));
    let status = client.status().unwrap();

    assert_eq!(status.daemon.status, "not_running");
    assert_eq!(status.daemon.pid, None);
    assert_eq!(status.modules.len(), 0);
}
