//! Background engine worker. Owns the single `sharkd -` child through `deepsea_core::Session`
//! and answers typed requests. UI code never blocks on engine I/O.

use std::path::PathBuf;
use std::sync::mpsc::{Receiver, Sender};
use std::thread;

use deepsea_core::{
    Analyse, FollowResult, Info, Session, SharkdClient, WorkbenchState,
};

/// A request from the UI. Its single reply is delivered on the worker's event channel.
pub struct Job {
    pub request: Request,
}

#[derive(Debug)]
pub enum Request {
    Open {
        generation: u64,
        path: String,
    },
    Filter {
        generation: u64,
        filter: String,
    },
    ClearFilter {
        generation: u64,
    },
    Page {
        generation: u64,
        offset: usize,
    },
    GoToFrame {
        generation: u64,
        frame: u32,
    },
    Frame {
        generation: u64,
        frame: u32,
    },
    SelectTreePath {
        generation: u64,
        path: Vec<usize>,
    },
    SelectByte {
        generation: u64,
        offset: u32,
    },
    ToggleExpanded {
        generation: u64,
        path: Vec<usize>,
    },
    ExpandAll {
        generation: u64,
    },
    CollapseAll {
        generation: u64,
    },
    Analyse {
        generation: u64,
    },
    Info {
        generation: u64,
    },
    Follow {
        generation: u64,
        follow: String,
        filter: String,
    },
    Check {
        generation: u64,
        filter: String,
    },
    Complete {
        generation: u64,
        query: String,
    },
    /// Field-name completion for the display filter (name + title).
    CompleteFilter {
        generation: u64,
        query: String,
    },
    /// Append a packet comment through sharkd `setcomment`.
    SetComment {
        generation: u64,
        frame: u32,
        comment: String,
    },
}

/// One field-name suggestion returned by sharkd `complete`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FieldSuggestion {
    pub name: String,
    pub title: String,
}

/// What caused a `State` snapshot, so the UI knows which local input to refresh.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Origin {
    Open,
    Filter,
    ClearFilter,
    Page,
    GoToFrame,
    Frame,
    Tree,
    Byte,
    Comment,
}

#[derive(Debug)]
pub enum Event {
    /// The session state after a state-changing request (open/filter/page/frame/tree).
    State {
        generation: u64,
        origin: Origin,
        state: WorkbenchState,
    },
    Analyse {
        generation: u64,
        result: Result<Analyse, String>,
    },
    Info {
        generation: u64,
        result: Result<Info, String>,
    },
    Follow {
        generation: u64,
        result: Result<FollowResult, String>,
    },
    FilterCheck {
        generation: u64,
        filter: String,
        result: Result<deepsea_core::CheckResult, String>,
    },
    Completions {
        generation: u64,
        query: String,
        items: Vec<String>,
    },
    FilterCompletions {
        generation: u64,
        query: String,
        items: Vec<FieldSuggestion>,
    },
    /// The engine could not be started.
    Fatal(String),
}

/// Resolve the `sharkd` executable without hard-coded machine paths:
/// 1. `DEEPSEA_SHARKD` environment variable,
/// 2. a bundled binary next to the running executable (`sharkd`, `sharkd.exe`,
///    or in an `engine/` subdirectory),
/// 3. `sharkd` / `sharkd.exe` from `PATH`.
pub fn resolve_engine_program() -> PathBuf {
    if let Some(value) = std::env::var_os("DEEPSEA_SHARKD") {
        if !value.is_empty() {
            return PathBuf::from(value);
        }
    }
    let names: &[&str] = if cfg!(windows) {
        &["sharkd.exe"]
    } else {
        &["sharkd"]
    };
    if let Ok(exe) = std::env::current_exe() {
        if let Some(dir) = exe.parent() {
            for name in names {
                let direct = dir.join(name);
                if direct.is_file() {
                    return direct;
                }
                let bundled = dir.join("engine").join(name);
                if bundled.is_file() {
                    return bundled;
                }
            }
        }
    }
    PathBuf::from(names[0])
}

/// Start the worker thread. The thread exits when the request channel is dropped,
/// which also kills and reaps the engine child through `SharkdClient`'s `Drop`.
pub fn spawn_worker() -> (Sender<Job>, async_channel::Receiver<Event>) {
    let (tx, rx) = std::sync::mpsc::channel::<Job>();
    let (event_tx, event_rx) = async_channel::unbounded::<Event>();
    let _ = thread::Builder::new()
        .name("deepsea-engine".into())
        .spawn(move || run(rx, event_tx));
    (tx, event_rx)
}

fn run(rx: Receiver<Job>, event_tx: async_channel::Sender<Event>) {
    let program = resolve_engine_program();
    let mut session: Option<Session> = None;

    while let Ok(job) = rx.recv() {
        if session.is_none() {
            match SharkdClient::spawn(program.clone()) {
                Ok(client) => {
                    session = Some(Session::new(Box::new(client)));
                }
                Err(e) => {
                    let _ = event_tx
                        .send_blocking(Event::Fatal(format!("Could not start capture engine: {e}")));
                    continue;
                }
            }
        }
        let active = session.as_mut().expect("session initialized above");
        let event = handle(active, job.request);
        if !active.engine().is_running() {
            // Drop the dead session; the next request spawns a fresh child.
            session = None;
        }
        if event_tx.send_blocking(event).is_err() {
            // The UI closed its event channel; stop serving and reap the engine.
            break;
        }
    }
    drop(session);
}

fn state_event(generation: u64, origin: Origin, session: &Session) -> Event {
    Event::State {
        generation,
        origin,
        state: session.state.clone(),
    }
}

fn handle(session: &mut Session, request: Request) -> Event {
    match request {
        Request::Open { generation, path } => {
            let _ = session.open_file(&path);
            state_event(generation, Origin::Open, session)
        }
        Request::Filter { generation, filter } => {
            session.set_filter_text(&filter);
            let _ = session.apply_filter(&filter);
            state_event(generation, Origin::Filter, session)
        }
        Request::ClearFilter { generation } => {
            let _ = session.clear_filter();
            state_event(generation, Origin::ClearFilter, session)
        }
        Request::Page { generation, offset } => {
            let _ = session.go_to_page(offset);
            state_event(generation, Origin::Page, session)
        }
        Request::GoToFrame { generation, frame } => {
            let limit = session.state.page.limit.max(1);
            let offset = (frame.saturating_sub(1) as usize / limit) * limit;
            if offset != session.state.page.offset {
                let _ = session.go_to_page(offset);
            }
            let _ = session.select_frame(frame);
            state_event(generation, Origin::GoToFrame, session)
        }
        Request::Frame { generation, frame } => {
            let _ = session.select_frame(frame);
            state_event(generation, Origin::Frame, session)
        }
        Request::SelectTreePath { generation, path } => {
            session.select_tree_path(&path);
            state_event(generation, Origin::Tree, session)
        }
        Request::SelectByte { generation, offset } => {
            session.select_byte(offset);
            state_event(generation, Origin::Byte, session)
        }
        Request::ToggleExpanded { generation, path } => {
            session.toggle_expanded(&path);
            state_event(generation, Origin::Tree, session)
        }
        Request::ExpandAll { generation } => {
            session.expand_all();
            state_event(generation, Origin::Tree, session)
        }
        Request::CollapseAll { generation } => {
            session.collapse_all();
            state_event(generation, Origin::Tree, session)
        }
        Request::Analyse { generation } => Event::Analyse {
            generation,
            result: session.engine().analyse().map_err(|e| e.to_string()),
        },
        Request::Info { generation } => Event::Info {
            generation,
            result: session.engine().info().map_err(|e| e.to_string()),
        },
        Request::Follow {
            generation,
            follow,
            filter,
        } => Event::Follow {
            generation,
            result: session
                .engine()
                .follow(&follow, &filter, None)
                .map_err(|e| e.to_string()),
        },
        Request::Check {
            generation,
            filter,
        } => Event::FilterCheck {
            generation,
            filter: filter.clone(),
            result: session.engine().check_filter(&filter).map_err(|e| e.to_string()),
        },
        Request::Complete { generation, query } => Event::Completions {
            generation,
            items: complete_fields(session.engine(), &query),
            query,
        },
        Request::CompleteFilter { generation, query } => Event::FilterCompletions {
            generation,
            items: complete_filter_fields(session.engine(), &query),
            query,
        },
        Request::SetComment {
            generation,
            frame,
            comment,
        } => {
            let _ = session.add_frame_comment(frame, &comment);
            state_event(generation, Origin::Comment, session)
        }
    }
}

/// Field-name suggestions for the display filter, ordered so that an exact
/// match comes first, then shorter (more general) field names.
fn complete_filter_fields(engine: &mut dyn deepsea_core::Engine, query: &str) -> Vec<FieldSuggestion> {
    let query = query.trim();
    if query.is_empty() {
        return Vec::new();
    }
    let value = engine
        .complete(Some(query), None)
        .unwrap_or(serde_json::Value::Null);
    parse_field_suggestions(&value, query)
}

/// Parse a sharkd `complete` result into field-name suggestions.
fn parse_field_suggestions(value: &serde_json::Value, query: &str) -> Vec<FieldSuggestion> {
    let query = query.trim();
    if query.is_empty() {
        return Vec::new();
    }
    let mut out: Vec<FieldSuggestion> = Vec::new();
    if let Some(items) = value.get("field").and_then(|v| v.as_array()) {
        for item in items {
            let Some(name) = item.get("f").and_then(|f| f.as_str()) else {
                continue;
            };
            if !name.starts_with(query) || out.iter().any(|s| s.name == name) {
                continue;
            }
            let title = item
                .get("n")
                .and_then(|n| n.as_str())
                .unwrap_or("")
                .to_string();
            out.push(FieldSuggestion {
                name: name.to_string(),
                title,
            });
        }
    }
    out.sort_by(|a, b| {
        let a_exact = a.name == query;
        let b_exact = b.name == query;
        b_exact
            .cmp(&a_exact)
            .then(a.name.len().cmp(&b.name.len()))
            .then(a.name.cmp(&b.name))
    });
    out.truncate(8);
    out
}

fn complete_fields(engine: &mut dyn deepsea_core::Engine, query: &str) -> Vec<String> {
    let query = query.trim();
    if query.is_empty() {
        return Vec::new();
    }
    // Complete both field names and preference names; sharkd returns whichever matched.
    let value = engine.complete(Some(query), Some(query)).unwrap_or(serde_json::Value::Null);
    let mut out = Vec::new();
    for key in ["field", "pref"] {
        if let Some(items) = value.get(key).and_then(|v| v.as_array()) {
            for item in items.iter().take(40) {
                if let Some(name) = item.get("f").and_then(|f| f.as_str()) {
                    if !out.iter().any(|existing| existing == name) {
                        out.push(name.to_string());
                    }
                }
            }
        }
    }
    out.truncate(12);
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn field_suggestions_order_exact_then_shorter_and_dedupe() {
        let value = serde_json::json!({
            "field": [
                {"f": "tcp.options.mss", "n": "TCP Option - Maximum segment size"},
                {"f": "tcp", "n": "Transmission Control Protocol"},
                {"f": "tcp", "n": "duplicate"},
                {"f": "tcpencap", "n": "TCP Encapsulation of IPsec Packets"},
                {"f": "udp", "n": "User Datagram Protocol"},
                {"f": "tcp.port", "n": "TCP Port"}
            ]
        });
        let items = parse_field_suggestions(&value, "tcp");
        let names: Vec<&str> = items.iter().map(|s| s.name.as_str()).collect();
        assert_eq!(names, vec!["tcp", "tcp.port", "tcpencap", "tcp.options.mss"]);
        assert_eq!(items[0].title, "Transmission Control Protocol");
        assert!(parse_field_suggestions(&value, "   ").is_empty());
        assert!(parse_field_suggestions(&serde_json::json!({}), "dns").is_empty());
    }
}
