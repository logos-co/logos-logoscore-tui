use serde::Deserialize;
use std::io::{BufRead, BufReader};
use std::path::PathBuf;
use std::process::{Child, Command, Stdio};
use std::sync::mpsc;

#[derive(Debug)]
pub enum Error {
    NoDaemon(String),
    ModuleError(String),
    MethodError(String),
    CommandFailed(String),
    ParseError(String),
}

impl std::fmt::Display for Error {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Error::NoDaemon(msg) => write!(f, "No daemon: {}", msg),
            Error::ModuleError(msg) => write!(f, "Module error: {}", msg),
            Error::MethodError(msg) => write!(f, "Method error: {}", msg),
            Error::CommandFailed(msg) => write!(f, "Command failed: {}", msg),
            Error::ParseError(msg) => write!(f, "Parse error: {}", msg),
        }
    }
}

pub type Result<T> = std::result::Result<T, Error>;

pub trait CommandRunner {
    fn run(&self, args: &[&str]) -> std::result::Result<(i32, String), String>;
}

pub struct SubprocessRunner {
    pub binary: PathBuf,
}

impl SubprocessRunner {
    pub fn new() -> Self {
        let binary = std::env::var("LOGOSCORE_BIN")
            .map(PathBuf::from)
            .unwrap_or_else(|_| PathBuf::from("logoscore"));
        Self { binary }
    }
}

impl CommandRunner for SubprocessRunner {
    fn run(&self, args: &[&str]) -> std::result::Result<(i32, String), String> {
        let output = Command::new(&self.binary)
            .args(args)
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .output()
            .map_err(|e| format!("Failed to run logoscore: {}", e))?;

        let code = output.status.code().unwrap_or(1);
        let stdout = String::from_utf8_lossy(&output.stdout).to_string();
        let stderr = String::from_utf8_lossy(&output.stderr).to_string();

        if stdout.is_empty() && !stderr.is_empty() {
            Ok((code, stderr))
        } else {
            Ok((code, stdout))
        }
    }
}

#[derive(Debug, Clone, Deserialize, Default)]
pub struct DaemonInfo {
    pub status: String,
    #[serde(default)]
    pub pid: Option<i64>,
    #[serde(default)]
    pub uptime_seconds: Option<i64>,
    #[serde(default)]
    pub version: Option<String>,
}

#[derive(Debug, Clone, Deserialize, Default)]
pub struct ModulesSummary {
    #[serde(default)]
    pub loaded: i64,
    #[serde(default)]
    pub crashed: i64,
    #[serde(default)]
    pub not_loaded: i64,
}

#[derive(Debug, Clone, Deserialize, Default)]
pub struct DaemonStatus {
    pub daemon: DaemonInfo,
    #[serde(default)]
    pub modules_summary: ModulesSummary,
    #[serde(default)]
    pub modules: Vec<ModuleInfo>,
}

#[derive(Debug, Clone, Deserialize, Default)]
pub struct ModuleInfo {
    pub name: String,
    #[serde(default)]
    pub version: Option<String>,
    #[serde(default)]
    pub status: String,
    #[serde(default)]
    pub uptime_seconds: Option<i64>,
}

#[derive(Debug, Clone, Deserialize, Default)]
pub struct MethodParam {
    pub name: String,
    #[serde(rename = "type", default)]
    pub param_type: String,
}

#[derive(Debug, Clone, Deserialize, Default)]
pub struct MethodInfo {
    pub name: String,
    #[serde(default)]
    pub parameters: Vec<MethodParam>,
    #[serde(rename = "returnType", default)]
    pub return_type: String,
    #[serde(default)]
    pub description: String,
}

#[derive(Debug, Clone, Deserialize, Default)]
pub struct ModuleDetail {
    pub name: String,
    #[serde(default)]
    pub version: Option<String>,
    #[serde(default)]
    pub status: String,
    #[serde(default)]
    pub pid: Option<i64>,
    #[serde(default)]
    pub uptime_seconds: Option<i64>,
    #[serde(default)]
    pub dependencies: Vec<String>,
    #[serde(default)]
    pub methods: Vec<MethodInfo>,
}

#[derive(Debug, Clone, Deserialize, Default)]
pub struct ModuleStats {
    pub name: String,
    #[serde(default)]
    pub pid: i64,
    #[serde(default)]
    pub cpu_percent: f64,
    #[serde(default)]
    pub memory_mb: f64,
}

#[derive(Debug, Clone, Deserialize)]
pub struct CommandResult {
    #[serde(default)]
    pub status: String,
    #[serde(default)]
    pub message: Option<String>,
    #[serde(default)]
    pub module: Option<String>,
    #[serde(default)]
    pub code: Option<String>,
}

pub struct EventStream {
    pub receiver: mpsc::Receiver<String>,
    _child: Child,
}

impl EventStream {
    pub fn try_recv(&self) -> Option<String> {
        self.receiver.try_recv().ok()
    }
}

impl Drop for EventStream {
    fn drop(&mut self) {
        let _ = self._child.kill();
    }
}

pub struct LogoscoreClient<R: CommandRunner> {
    runner: R,
}

impl LogoscoreClient<SubprocessRunner> {
    pub fn new() -> Self {
        Self {
            runner: SubprocessRunner::new(),
        }
    }
}

impl<R: CommandRunner> LogoscoreClient<R> {
    pub fn with_runner(runner: R) -> Self {
        Self { runner }
    }

    fn run_json(&self, args: &[&str]) -> Result<serde_json::Value> {
        let mut full_args: Vec<&str> = args.to_vec();
        full_args.push("--json");

        let (code, output) = self
            .runner
            .run(&full_args)
            .map_err(|e| Error::CommandFailed(e))?;

        if output.trim().is_empty() {
            return Err(Error::CommandFailed(format!(
                "Empty response (exit code {})",
                code
            )));
        }

        let value: serde_json::Value =
            serde_json::from_str(output.trim()).map_err(|e| Error::ParseError(e.to_string()))?;

        if code == 2 {
            let msg = value
                .get("message")
                .and_then(|v| v.as_str())
                .unwrap_or("No running logoscore daemon")
                .to_string();
            return Err(Error::NoDaemon(msg));
        }

        if let Some(status) = value.get("status").and_then(|v| v.as_str()) {
            if status == "error" {
                let error_code = value
                    .get("code")
                    .and_then(|v| v.as_str())
                    .unwrap_or("UNKNOWN");
                let msg = value
                    .get("message")
                    .and_then(|v| v.as_str())
                    .unwrap_or("Unknown error")
                    .to_string();
                return match code {
                    3 => Err(Error::ModuleError(msg)),
                    4 => Err(Error::MethodError(msg)),
                    _ => match error_code {
                        "MODULE_NOT_FOUND" | "MODULE_NOT_LOADED" | "MODULE_LOAD_FAILED" => {
                            Err(Error::ModuleError(msg))
                        }
                        "METHOD_NOT_FOUND" | "METHOD_CALL_FAILED" => {
                            Err(Error::MethodError(msg))
                        }
                        "NO_DAEMON" => Err(Error::NoDaemon(msg)),
                        _ => Err(Error::CommandFailed(msg)),
                    },
                };
            }
        }

        Ok(value)
    }

    pub fn status(&self) -> Result<DaemonStatus> {
        let value = self.run_json(&["status"])?;
        serde_json::from_value(value).map_err(|e| Error::ParseError(e.to_string()))
    }

    pub fn list_modules(&self, filter: Option<&str>) -> Result<Vec<ModuleInfo>> {
        let args = match filter {
            Some("loaded") => vec!["list-modules", "--loaded"],
            _ => vec!["list-modules"],
        };
        let value = self.run_json(&args)?;
        serde_json::from_value(value).map_err(|e| Error::ParseError(e.to_string()))
    }

    pub fn module_info(&self, name: &str) -> Result<ModuleDetail> {
        let value = self.run_json(&["module-info", name])?;
        serde_json::from_value(value).map_err(|e| Error::ParseError(e.to_string()))
    }

    pub fn load_module(&self, name: &str) -> Result<CommandResult> {
        let value = self.run_json(&["load-module", name])?;
        serde_json::from_value(value).map_err(|e| Error::ParseError(e.to_string()))
    }

    pub fn unload_module(&self, name: &str) -> Result<CommandResult> {
        let value = self.run_json(&["unload-module", name])?;
        serde_json::from_value(value).map_err(|e| Error::ParseError(e.to_string()))
    }

    pub fn reload_module(&self, name: &str) -> Result<CommandResult> {
        let value = self.run_json(&["reload-module", name])?;
        serde_json::from_value(value).map_err(|e| Error::ParseError(e.to_string()))
    }

    pub fn call_method(
        &self,
        module: &str,
        method: &str,
        args: &[String],
    ) -> Result<serde_json::Value> {
        let mut cmd_args = vec!["call", module, method];
        let arg_refs: Vec<&str> = args.iter().map(|s| s.as_str()).collect();
        cmd_args.extend(arg_refs);
        self.run_json(&cmd_args)
    }

    pub fn stats(&self) -> Result<Vec<ModuleStats>> {
        let value = self.run_json(&["stats"])?;
        serde_json::from_value(value).map_err(|e| Error::ParseError(e.to_string()))
    }

    pub fn stop(&self) -> Result<CommandResult> {
        let value = self.run_json(&["stop"])?;
        serde_json::from_value(value).map_err(|e| Error::ParseError(e.to_string()))
    }
}

impl LogoscoreClient<SubprocessRunner> {
    pub fn watch(&self, module: &str, event: &str) -> std::result::Result<EventStream, String> {
        let mut child = Command::new(&self.runner.binary)
            .args(["watch", module, "--event", event, "--json"])
            .stdout(Stdio::piped())
            .stderr(Stdio::null())
            .spawn()
            .map_err(|e| format!("Failed to spawn watch: {}", e))?;

        let stdout = child.stdout.take().ok_or("No stdout")?;
        let (tx, rx) = mpsc::channel();

        std::thread::spawn(move || {
            let reader = BufReader::new(stdout);
            for line in reader.lines() {
                match line {
                    Ok(l) if !l.trim().is_empty() => {
                        if tx.send(l).is_err() {
                            break;
                        }
                    }
                    Err(_) => break,
                    _ => {}
                }
            }
        });

        Ok(EventStream {
            receiver: rx,
            _child: child,
        })
    }
}

#[cfg(test)]
mod tests;
