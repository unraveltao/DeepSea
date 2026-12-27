//! Supervised local `sharkd -` child process adapter.
//!
//! The engine is communicated with through newline-delimited JSON-RPC 2.0 on the child's
//! standard input/output. No network listener is ever opened, stderr is drained on its own
//! thread, and every request has a bounded timeout that kills and reaps a stuck child.

use std::collections::VecDeque;
use std::io::{BufRead, BufReader, Write};
use std::path::{Path, PathBuf};
use std::process::{Child, ChildStdin, Command, Stdio};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{self, Receiver, RecvTimeoutError};
use std::sync::{Arc, Mutex};
use std::thread::{self, JoinHandle};
use std::time::Duration;

use base64::Engine as _;
use serde_json::{json, Value};

use crate::model::*;

/// Maximum accepted output line from the engine (128 MiB).
pub const MAX_MESSAGE_BYTES: usize = 128 * 1024 * 1024;
/// Maximum number of stderr lines retained for diagnostics.
pub const STDERR_HISTORY: usize = 200;
/// Default per-request timeout.
pub const DEFAULT_TIMEOUT: Duration = Duration::from_secs(30);

/// Typed engine errors. Every failure mode has a distinct variant so the UI can show an
/// actionable message instead of a blank view.
#[derive(Debug, Clone, PartialEq)]
pub enum EngineError {
    Spawn(String),
    Io(String),
    Timeout { method: String, millis: u64 },
    Closed { method: String, detail: String },
    Protocol { method: String, detail: String },
    Rpc { method: String, code: i64, message: String },
    InvalidInput(String),
    NotRunning,
}

impl std::fmt::Display for EngineError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            EngineError::Spawn(m) => write!(f, "Could not start capture engine: {m}"),
            EngineError::Io(m) => write!(f, "Engine I/O error: {m}"),
            EngineError::Timeout { method, millis } => {
                write!(f, "Engine request '{method}' timed out after {millis} ms")
            }
            EngineError::Closed { method, detail } => {
                write!(f, "Engine closed during '{method}': {detail}")
            }
            EngineError::Protocol { method, detail } => {
                write!(f, "Invalid engine response for '{method}': {detail}")
            }
            EngineError::Rpc { code, message, .. } => {
                write!(f, "Engine error {code}: {message}")
            }
            EngineError::InvalidInput(m) => write!(f, "Invalid input: {m}"),
            EngineError::NotRunning => write!(f, "Engine is not running"),
        }
    }
}

impl std::error::Error for EngineError {}

/// Pure state-level interface used by the session model and by tests with mock engines.
pub trait Engine {
    fn load(&mut self, file: &Path) -> Result<(), EngineError>;
    fn status(&mut self) -> Result<Status, EngineError>;
    fn analyse(&mut self) -> Result<Analyse, EngineError>;
    fn frames(&mut self, skip: usize, limit: usize, filter: &str) -> Result<Vec<FrameRow>, EngineError>;
    fn frame(&mut self, frame: u32) -> Result<FrameDetail, EngineError>;
    fn check_filter(&mut self, filter: &str) -> Result<CheckResult, EngineError>;
    fn info(&mut self) -> Result<Info, EngineError>;
    fn follow(&mut self, follow: &str, filter: &str, sub_stream: Option<u32>) -> Result<FollowResult, EngineError>;
    fn tap(&mut self, taps: &[String], filter: &str) -> Result<Value, EngineError>;
    fn iograph(&mut self, params: Value) -> Result<Value, EngineError>;
    fn intervals(&mut self, interval: Option<u32>, filter: &str) -> Result<Value, EngineError>;
    fn complete(&mut self, field: Option<&str>, pref: Option<&str>) -> Result<Value, EngineError>;
    fn set_comment(&mut self, frame: u32, comment: &str) -> Result<(), EngineError>;

    /// Whether the engine process is still usable. Mock engines stay running.
    fn is_running(&mut self) -> bool {
        true
    }
}

struct Pending {
    method: String,
    timeout: Duration,
}

/// A supervised `sharkd -` child process.
pub struct SharkdClient {
    child: Option<Child>,
    stdin: Option<ChildStdin>,
    stdout_rx: Option<Receiver<Result<String, String>>>,
    reader_thread: Option<JoinHandle<()>>,
    stderr_thread: Option<JoinHandle<()>>,
    stderr_buf: Arc<Mutex<VecDeque<String>>>,
    next_id: u64,
    program: PathBuf,
    config_profile: Option<String>,
    shutdown: Arc<AtomicBool>,
}

impl SharkdClient {
    /// Spawn `sharkd -` with the given executable path.
    pub fn spawn(program: impl Into<PathBuf>) -> Result<Self, EngineError> {
        Self::spawn_with_profile(program, None)
    }

    /// Spawn `sharkd -` using an isolated configuration profile name.
    pub fn spawn_with_profile(
        program: impl Into<PathBuf>,
        config_profile: Option<&str>,
    ) -> Result<Self, EngineError> {
        let program = program.into();
        if !program.exists() {
            // On Windows a bare name may resolve through PATH; allow that case.
            if program.components().count() > 1 {
                return Err(EngineError::Spawn(format!(
                    "executable not found: {}",
                    program.display()
                )));
            }
        }
        let mut cmd = Command::new(&program);
        cmd.arg("-");
        if let Some(profile) = config_profile {
            cmd.arg("-C").arg(profile);
        }
        cmd.stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped());
        #[cfg(windows)]
        {
            use std::os::windows::process::CommandExt;
            const CREATE_NO_WINDOW: u32 = 0x0800_0000;
            cmd.creation_flags(CREATE_NO_WINDOW);
        }
        let mut child = cmd
            .spawn()
            .map_err(|e| EngineError::Spawn(format!("{}: {e}", program.display())))?;

        let stdin = child.stdin.take().ok_or_else(|| EngineError::Spawn("missing stdin".into()))?;
        let stdout = child.stdout.take().ok_or_else(|| EngineError::Spawn("missing stdout".into()))?;
        let stderr = child.stderr.take().ok_or_else(|| EngineError::Spawn("missing stderr".into()))?;

        let (tx, rx) = mpsc::channel::<Result<String, String>>();
        let shutdown = Arc::new(AtomicBool::new(false));
        let reader_shutdown = shutdown.clone();
        let reader_thread = thread::Builder::new()
            .name("sharkd-stdout".into())
            .spawn(move || {
                let mut reader = BufReader::new(stdout);
                loop {
                    if reader_shutdown.load(Ordering::Relaxed) {
                        break;
                    }
                    let mut line = String::new();
                    match reader.read_line(&mut line) {
                        Ok(0) => {
                            let _ = tx.send(Err("engine closed stdout".into()));
                            break;
                        }
                        Ok(n) if n > MAX_MESSAGE_BYTES => {
                            let _ = tx.send(Err(format!(
                                "engine message exceeds {MAX_MESSAGE_BYTES} bytes"
                            )));
                            break;
                        }
                        Ok(_) => {
                            if tx.send(Ok(line)).is_err() {
                                break;
                            }
                        }
                        Err(e) => {
                            let _ = tx.send(Err(format!("read error: {e}")));
                            break;
                        }
                    }
                }
            })
            .map_err(|e| EngineError::Spawn(format!("reader thread: {e}")))?;

        let stderr_buf = Arc::new(Mutex::new(VecDeque::new()));
        let stderr_buf_thread = stderr_buf.clone();
        let stderr_thread = thread::Builder::new()
            .name("sharkd-stderr".into())
            .spawn(move || {
                let reader = BufReader::new(stderr);
                for line in reader.lines() {
                    match line {
                        Ok(line) => {
                            if let Ok(mut buf) = stderr_buf_thread.lock() {
                                if buf.len() >= STDERR_HISTORY {
                                    buf.pop_front();
                                }
                                buf.push_back(line);
                            }
                        }
                        Err(_) => break,
                    }
                }
            })
            .ok();

        Ok(Self {
            child: Some(child),
            stdin: Some(stdin),
            stdout_rx: Some(rx),
            reader_thread: Some(reader_thread),
            stderr_thread,
            stderr_buf,
            next_id: 0,
            program,
            config_profile: config_profile.map(str::to_string),
            shutdown,
        })
    }

    pub fn program(&self) -> &Path {
        &self.program
    }

    pub fn is_running(&mut self) -> bool {
        match self.child.as_mut() {
            Some(child) => matches!(child.try_wait(), Ok(None)),
            None => false,
        }
    }

    /// Recent stderr lines from the child, for diagnostics.
    pub fn stderr_tail(&self) -> Vec<String> {
        self.stderr_buf
            .lock()
            .map(|b| b.iter().cloned().collect())
            .unwrap_or_default()
    }

    /// Send one JSON-RPC request with a timeout. On timeout or broken pipe the child is
    /// killed and reaped so a subsequent call reports `NotRunning` deterministically.
    pub fn request(
        &mut self,
        method: &str,
        params: Value,
        timeout: Duration,
    ) -> Result<Value, EngineError> {
        if self.stdin.is_none() || self.stdout_rx.is_none() {
            return Err(EngineError::NotRunning);
        }
        if !self.is_running() {
            self.kill();
            return Err(EngineError::Closed {
                method: method.to_string(),
                detail: "engine process exited".into(),
            });
        }
        self.next_id += 1;
        let id = self.next_id;
        let mut body = json!({
            "jsonrpc": "2.0",
            "id": id,
            "method": method,
        });
        if !params.is_null() {
            body["params"] = params;
        }
        let mut line = serde_json::to_vec(&body)
            .map_err(|e| EngineError::Protocol { method: method.into(), detail: e.to_string() })?;
        line.push(b'\n');

        {
            let stdin = self.stdin.as_mut().ok_or(EngineError::NotRunning)?;
            if let Err(e) = stdin.write_all(&line).and_then(|_| stdin.flush()) {
                self.kill();
                return Err(EngineError::Closed {
                    method: method.to_string(),
                    detail: e.to_string(),
                });
            }
        }

        let pending = Pending { method: method.to_string(), timeout };
        let started = std::time::Instant::now();
        loop {
            let remaining = pending.timeout.saturating_sub(started.elapsed());
            if remaining.is_zero() {
                self.kill();
                return Err(EngineError::Timeout {
                    method: pending.method,
                    millis: pending.timeout.as_millis() as u64,
                });
            }
            let rx = self.stdout_rx.as_ref().ok_or(EngineError::NotRunning)?;
            match rx.recv_timeout(remaining) {
                Ok(Ok(line)) => {
                    let trimmed = line.trim();
                    if trimmed.is_empty() {
                        continue;
                    }
                    let value: Value = serde_json::from_str(trimmed).map_err(|e| {
                        EngineError::Protocol {
                            method: pending.method.clone(),
                            detail: format!("{e}: {}", truncate(trimmed, 200)),
                        }
                    })?;
                    let response_id = value.get("id").and_then(Value::as_u64);
                    if response_id != Some(id) {
                        return Err(EngineError::Protocol {
                            method: pending.method.clone(),
                            detail: format!(
                                "response id {:?} does not match request id {id}",
                                response_id
                            ),
                        });
                    }
                    if let Some(error) = value.get("error") {
                        let code = error.get("code").and_then(Value::as_i64).unwrap_or(0);
                        let message = error
                            .get("message")
                            .and_then(Value::as_str)
                            .unwrap_or("unknown engine error")
                            .to_string();
                        return Err(EngineError::Rpc {
                            method: pending.method,
                            code,
                            message,
                        });
                    }
                    if let Some(warning) = value.get("warning") {
                        let _ = warning;
                    }
                    return Ok(value.get("result").cloned().unwrap_or(Value::Null));
                }
                Ok(Err(detail)) => {
                    self.kill();
                    return Err(EngineError::Closed { method: pending.method, detail });
                }
                Err(RecvTimeoutError::Timeout) => {
                    self.kill();
                    return Err(EngineError::Timeout {
                        method: pending.method,
                        millis: pending.timeout.as_millis() as u64,
                    });
                }
                Err(RecvTimeoutError::Disconnected) => {
                    self.kill();
                    return Err(EngineError::Closed {
                        method: pending.method,
                        detail: "engine output closed".into(),
                    });
                }
            }
        }
    }

    fn expect_result<T: serde::de::DeserializeOwned>(
        &self,
        method: &str,
        value: Value,
    ) -> Result<T, EngineError> {
        serde_json::from_value(value).map_err(|e| EngineError::Protocol {
            method: method.to_string(),
            detail: e.to_string(),
        })
    }

    /// Load a capture file. Returns an error if the engine reports a load failure.
    pub fn load_file(&mut self, file: &Path) -> Result<(), EngineError> {
        let path = file
            .to_str()
            .ok_or_else(|| EngineError::InvalidInput("path is not valid UTF-8".into()))?;
        if path.is_empty() {
            return Err(EngineError::InvalidInput("empty capture path".into()));
        }
        let result = self.request("load", json!({ "file": path }), Duration::from_secs(120))?;
        if result.get("status").and_then(Value::as_str) == Some("OK") {
            return Ok(());
        }
        if let Some(status) = result.get("status").and_then(Value::as_str) {
            return Err(EngineError::Rpc {
                method: "load".into(),
                code: result.get("err").and_then(Value::as_i64).unwrap_or(-1),
                message: format!("Unable to open the file: {status}"),
            });
        }
        Err(EngineError::Rpc {
            method: "load".into(),
            code: result.get("err").and_then(Value::as_i64).unwrap_or(-1),
            message: "Unable to open the file".into(),
        })
    }

    pub fn status(&mut self) -> Result<Status, EngineError> {
        let value = self.request("status", json!({}), DEFAULT_TIMEOUT)?;
        self.expect_result("status", value)
    }

    pub fn analyse(&mut self) -> Result<Analyse, EngineError> {
        let value = self.request("analyse", json!({}), Duration::from_secs(120))?;
        self.expect_result("analyse", value)
    }

    pub fn frames(
        &mut self,
        skip: usize,
        limit: usize,
        filter: &str,
    ) -> Result<Vec<FrameRow>, EngineError> {
        let mut params = json!({ "limit": limit });
        if skip > 0 {
            params["skip"] = json!(skip);
        }
        if !filter.is_empty() {
            params["filter"] = json!(filter);
        }
        let value = self.request("frames", params, Duration::from_secs(60))?;
        self.expect_result("frames", value)
    }

    pub fn frame(&mut self, frame: u32) -> Result<FrameDetail, EngineError> {
        if frame == 0 {
            return Err(EngineError::InvalidInput("frame numbers start at 1".into()));
        }
        let value = self.request(
            "frame",
            json!({
                "frame": frame,
                "proto": true,
                "bytes": true,
                "columns": true,
                "color": true
            }),
            Duration::from_secs(60),
        )?;
        let mut detail: FrameDetail = self.expect_result("frame", value.clone())?;
        if let Some(encoded) = value.get("bytes").and_then(Value::as_str) {
            let decoded = base64::engine::general_purpose::STANDARD
                .decode(encoded)
                .map_err(|e| EngineError::Protocol {
                    method: "frame".into(),
                    detail: format!("invalid base64 frame bytes: {e}"),
                })?;
            detail.bytes = decoded;
        }
        if let Some(arr) = value.get("fol").and_then(Value::as_array) {
            detail.fol = arr
                .iter()
                .filter_map(|pair| {
                    let a = pair.get(0)?.as_str()?.to_string();
                    let b = pair.get(1)?.as_str()?.to_string();
                    Some((a, b))
                })
                .collect();
        }
        if let Some(comments) = value.get("comment").and_then(Value::as_array) {
            detail.comments = comments
                .iter()
                .filter_map(Value::as_str)
                .map(str::to_string)
                .collect();
            detail.comment = detail.comments.first().cloned();
        }
        detail.frame = frame;
        Ok(detail)
    }

    pub fn check_filter(&mut self, filter: &str) -> Result<CheckResult, EngineError> {
        if filter.trim().is_empty() {
            return Ok(CheckResult::Ok { warning: None });
        }
        match self.request("check", json!({ "filter": filter }), DEFAULT_TIMEOUT) {
            Ok(value) => {
                if let Some(warning) = value.get("warning").and_then(Value::as_str) {
                    Ok(CheckResult::Ok { warning: Some(warning.to_string()) })
                } else {
                    Ok(CheckResult::Ok { warning: None })
                }
            }
            Err(EngineError::Rpc { code: -5001, message, .. }) => {
                let cleaned = message
                    .strip_prefix("Filter invalid - ")
                    .unwrap_or(&message)
                    .to_string();
                Ok(CheckResult::Invalid(cleaned))
            }
            Err(e) => Err(e),
        }
    }

    pub fn info(&mut self) -> Result<Info, EngineError> {
        let value = self.request("info", json!({}), Duration::from_secs(60))?;
        self.expect_result("info", value)
    }

    pub fn follow(
        &mut self,
        follow: &str,
        filter: &str,
        sub_stream: Option<u32>,
    ) -> Result<FollowResult, EngineError> {
        let mut params = json!({ "follow": follow, "filter": filter });
        if let Some(sub) = sub_stream {
            params["sub_stream"] = json!(sub);
        }
        let value = self.request("follow", params, Duration::from_secs(60))?;
        let str_field = |key: &str| {
            value
                .get(key)
                .and_then(Value::as_str)
                .unwrap_or_default()
                .to_string()
        };
        let num_field = |key: &str| {
            value
                .get(key)
                .and_then(|v| {
                    v.as_u64()
                        .or_else(|| v.as_str().and_then(|s| s.parse::<u64>().ok()))
                })
                .unwrap_or(0)
        };
        let mut payloads = Vec::new();
        if let Some(items) = value.get("payloads").and_then(Value::as_array) {
            for item in items {
                let encoded = item.get("d").and_then(Value::as_str).unwrap_or("");
                let data = base64::engine::general_purpose::STANDARD
                    .decode(encoded)
                    .unwrap_or_default();
                payloads.push(FollowPayload {
                    n: item.get("n").and_then(Value::as_u64).unwrap_or(0) as u32,
                    data,
                    server: item
                        .get("s")
                        .map(|s| s.as_bool().unwrap_or_else(|| s.as_i64() == Some(1)))
                        .unwrap_or(false),
                });
            }
        }
        Ok(FollowResult {
            shost: str_field("shost"),
            sport: str_field("sport"),
            sbytes: num_field("sbytes"),
            chost: str_field("chost"),
            cport: str_field("cport"),
            cbytes: num_field("cbytes"),
            payloads,
        })
    }

    pub fn tap(&mut self, taps: &[String], filter: &str) -> Result<Value, EngineError> {
        let mut params = serde_json::Map::new();
        for (i, tap) in taps.iter().enumerate() {
            params.insert(format!("tap{i}"), json!(tap));
            if i >= 15 {
                break;
            }
        }
        if !filter.is_empty() {
            params.insert("filter".into(), json!(filter));
        }
        self.request("tap", Value::Object(params), Duration::from_secs(120))
    }

    pub fn iograph(&mut self, params: Value) -> Result<Value, EngineError> {
        self.request("iograph", params, Duration::from_secs(120))
    }

    pub fn intervals(&mut self, interval: Option<u32>, filter: &str) -> Result<Value, EngineError> {
        let mut params = json!({});
        if let Some(i) = interval {
            params["interval"] = json!(i);
        }
        if !filter.is_empty() {
            params["filter"] = json!(filter);
        }
        self.request("intervals", params, Duration::from_secs(120))
    }

    pub fn complete(&mut self, field: Option<&str>, pref: Option<&str>) -> Result<Value, EngineError> {
        let mut params = json!({});
        if let Some(f) = field {
            params["field"] = json!(f);
        }
        if let Some(p) = pref {
            params["pref"] = json!(p);
        }
        self.request("complete", params, DEFAULT_TIMEOUT)
    }

    pub fn set_comment(&mut self, frame: u32, comment: &str) -> Result<(), EngineError> {
        self.request(
            "setcomment",
            json!({ "frame": frame, "comment": comment }),
            DEFAULT_TIMEOUT,
        )?;
        Ok(())
    }

    /// Ask the child to exit and reap it. Never blocks longer than `timeout`.
    pub fn bye(&mut self) -> Result<(), EngineError> {
        match self.request("bye", json!({}), Duration::from_secs(5)) {
            Ok(_) => {
                self.shutdown.store(true, Ordering::Relaxed);
                self.reap();
                Ok(())
            }
            Err(e) => {
                self.kill();
                Err(e)
            }
        }
    }

    fn reap(&mut self) {
        self.stdin.take();
        self.stdout_rx.take();
        self.shutdown.store(true, Ordering::Relaxed);
        if let Some(mut child) = self.child.take() {
            let deadline = std::time::Instant::now() + Duration::from_secs(2);
            loop {
                match child.try_wait() {
                    Ok(Some(_)) => break,
                    Ok(None) if std::time::Instant::now() < deadline => {
                        thread::sleep(Duration::from_millis(10))
                    }
                    _ => {
                        let _ = child.kill();
                        let _ = child.wait();
                        break;
                    }
                }
            }
        }
        if let Some(handle) = self.reader_thread.take() {
            let _ = handle.join();
        }
        if let Some(handle) = self.stderr_thread.take() {
            let _ = handle.join();
        }
    }

    fn kill(&mut self) {
        self.stdin.take();
        self.stdout_rx.take();
        self.shutdown.store(true, Ordering::Relaxed);
        if let Some(mut child) = self.child.take() {
            let _ = child.kill();
            let _ = child.wait();
        }
        if let Some(handle) = self.reader_thread.take() {
            let _ = handle.join();
        }
        if let Some(handle) = self.stderr_thread.take() {
            let _ = handle.join();
        }
    }
}

impl Drop for SharkdClient {
    fn drop(&mut self) {
        self.kill();
    }
}

fn truncate(s: &str, max: usize) -> String {
    if s.len() <= max {
        s.to_string()
    } else {
        let mut end = max;
        while !s.is_char_boundary(end) {
            end -= 1;
        }
        format!("{}…", &s[..end])
    }
}

impl Engine for SharkdClient {
    fn load(&mut self, file: &Path) -> Result<(), EngineError> {
        self.load_file(file)
    }

    fn status(&mut self) -> Result<Status, EngineError> {
        SharkdClient::status(self)
    }

    fn analyse(&mut self) -> Result<Analyse, EngineError> {
        SharkdClient::analyse(self)
    }

    fn frames(&mut self, skip: usize, limit: usize, filter: &str) -> Result<Vec<FrameRow>, EngineError> {
        SharkdClient::frames(self, skip, limit, filter)
    }

    fn frame(&mut self, frame: u32) -> Result<FrameDetail, EngineError> {
        SharkdClient::frame(self, frame)
    }

    fn check_filter(&mut self, filter: &str) -> Result<CheckResult, EngineError> {
        SharkdClient::check_filter(self, filter)
    }

    fn info(&mut self) -> Result<Info, EngineError> {
        SharkdClient::info(self)
    }

    fn follow(&mut self, follow: &str, filter: &str, sub_stream: Option<u32>) -> Result<FollowResult, EngineError> {
        SharkdClient::follow(self, follow, filter, sub_stream)
    }

    fn tap(&mut self, taps: &[String], filter: &str) -> Result<Value, EngineError> {
        SharkdClient::tap(self, taps, filter)
    }

    fn iograph(&mut self, params: Value) -> Result<Value, EngineError> {
        SharkdClient::iograph(self, params)
    }

    fn intervals(&mut self, interval: Option<u32>, filter: &str) -> Result<Value, EngineError> {
        SharkdClient::intervals(self, interval, filter)
    }

    fn complete(&mut self, field: Option<&str>, pref: Option<&str>) -> Result<Value, EngineError> {
        SharkdClient::complete(self, field, pref)
    }

    fn set_comment(&mut self, frame: u32, comment: &str) -> Result<(), EngineError> {
        SharkdClient::set_comment(self, frame, comment)
    }

    fn is_running(&mut self) -> bool {
        SharkdClient::is_running(self)
    }
}
