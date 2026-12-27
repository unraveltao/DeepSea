//! Integration tests against the real Wireshark `sharkd -` engine.
//!
//! The engine executable is resolved from `DEEPSEA_SHARKD` or `PATH`; if neither is
//! available the tests skip cleanly so the crate still builds and tests without an engine.

use std::path::{Path, PathBuf};

use deepsea_core::{CheckResult, SharkdClient};

fn engine_program() -> Option<PathBuf> {
    if let Some(value) = std::env::var_os("DEEPSEA_SHARKD") {
        if !value.is_empty() {
            return Some(PathBuf::from(value));
        }
    }
    let name = if cfg!(windows) { "sharkd.exe" } else { "sharkd" };
    std::env::var_os("PATH").and_then(|paths| {
        std::env::split_paths(&paths)
            .map(|dir| dir.join(name))
            .find(|candidate| candidate.is_file())
    })
}

fn fixture(name: &str) -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../../test/captures")
        .join(name)
}

fn client() -> Option<SharkdClient> {
    let program = engine_program()?;
    match SharkdClient::spawn(program) {
        Ok(client) => Some(client),
        Err(error) => {
            eprintln!("skipping real-engine test: {error}");
            None
        }
    }
}

macro_rules! engine {
    () => {
        match client() {
            Some(client) => client,
            None => return,
        }
    };
}

#[test]
fn status_and_paging_match_fixture() {
    let mut engine = engine!();
    let path = fixture("dns-mdns.pcap");
    assert!(path.is_file(), "fixture missing: {}", path.display());
    engine.load_file(&path).expect("load dns-mdns.pcap");

    let status = engine.status().expect("status");
    assert_eq!(status.frames, 587);
    assert_eq!(status.filename.as_deref(), Some("dns-mdns.pcap"));
    assert_eq!(status.columns.len(), 8);

    let first_page = engine.frames(0, 100, "").expect("first page");
    assert_eq!(first_page.len(), 100);
    assert_eq!(first_page[0].num, 1);
    assert_eq!(first_page[99].num, 100);

    let last_page = engine.frames(500, 100, "").expect("last page");
    assert_eq!(last_page.len(), 87);
    assert_eq!(last_page.last().unwrap().num, 587);
}

#[test]
fn frame_detail_has_tree_bytes_and_followers() {
    let mut engine = engine!();
    engine.load_file(&fixture("dns-mdns.pcap")).expect("load");

    let detail = engine.frame(479).expect("frame 479");
    assert_eq!(detail.frame, 479);
    assert!(!detail.tree.is_empty());
    assert!(!detail.bytes.is_empty());
    assert_eq!(detail.col.get(0).map(String::as_str), Some("479"));
    let udp = detail
        .followers
        .iter()
        .find(|f| f.protocol == "UDP")
        .expect("UDP follower");
    assert_eq!(udp.filter.as_deref(), Some("udp.stream eq 129"));
    assert_eq!(udp.stream, 129);

    let detail = engine.frame(485).expect("frame 485 (TLS with null follower filter)");
    assert_eq!(detail.frame, 485);
    assert!(!detail.tree.is_empty());
    assert!(!detail.bytes.is_empty());
    let tls = detail
        .followers
        .iter()
        .find(|f| f.protocol == "TLS")
        .expect("TLS follower");
    assert_eq!(tls.filter, None);

    let out_of_range = engine.frame(999_999).expect_err("out of range frame");
    assert!(out_of_range.to_string().contains("-8003"), "{out_of_range}");
}

#[test]
fn filter_check_and_filtered_frames() {
    let mut engine = engine!();
    engine.load_file(&fixture("dns-mdns.pcap")).expect("load");

    assert_eq!(
        engine.check_filter("dns").expect("check dns"),
        CheckResult::Ok { warning: None }
    );
    match engine.check_filter("dns.qry.name ==").expect("check invalid") {
        CheckResult::Invalid(message) => assert!(!message.is_empty()),
        other => panic!("expected invalid filter, got {other:?}"),
    }

    let dns_rows = engine.frames(0, 1000, "dns").expect("filtered frames");
    assert_eq!(dns_rows.len(), 64, "tshark -Y dns reports 64 frames");
    assert_eq!(dns_rows[0].num, 479);
    let protocols: std::collections::BTreeSet<&str> = dns_rows
        .iter()
        .filter_map(|row| row.c.get(5).map(String::as_str))
        .collect();
    assert!(protocols.contains("DNS"), "{protocols:?}");

    let page_two = engine.frames(50, 100, "dns").expect("filtered page 2");
    assert_eq!(page_two.len(), 14);
}

#[test]
fn info_complete_and_follow() {
    let mut engine = engine!();
    engine.load_file(&fixture("dns-mdns.pcap")).expect("load");

    let info = engine.info().expect("info");
    assert!(!info.version.is_empty());
    assert!(!info.follow.is_empty());

    let completions = engine.complete(Some("dns.qry."), None).expect("complete");
    let fields: Vec<&str> = completions
        .get("field")
        .and_then(|v| v.as_array())
        .map(|items| {
            items
                .iter()
                .filter_map(|item| item.get("f").and_then(|f| f.as_str()))
                .collect()
        })
        .unwrap_or_default();
    assert!(fields.contains(&"dns.qry.name"), "{fields:?}");

    // sharkd's follow tap only records stream index 0 (upstream sharkd does not set
    // follow_info_t.stream_id), so a bare protocol filter is used here.
    let follow = engine.follow("UDP", "udp", None).expect("follow UDP");
    assert_eq!(follow.payloads.len(), 2);
    assert!(!follow.chost.is_empty());
    assert_eq!(follow.cbytes, 48);
}

#[test]
fn load_missing_file_is_a_typed_error() {
    let mut engine = engine!();
    let error = engine
        .load_file(&fixture("does-not-exist.pcap"))
        .expect_err("missing file must fail");
    let message = error.to_string();
    assert!(
        message.to_lowercase().contains("unable to open")
            || message.to_lowercase().contains("no such file"),
        "{message}"
    );
}

#[test]
fn session_workbench_open_filter_clear_with_real_engine() {
    let client = engine!();
    let path = fixture("dns-mdns.pcap");
    let mut session = deepsea_core::Session::new(Box::new(client));
    let path_str = path.to_string_lossy().to_string();

    session.open_file(&path_str).expect("open dns-mdns.pcap");
    assert_eq!(session.state.view, deepsea_core::View::Packets);
    assert_eq!(session.state.total_frames(), 587);
    assert_eq!(session.state.page.rows.len(), 100);
    assert_eq!(session.state.page.rows[0].num, 1);
    assert!(session.state.page.rows[0].c.iter().any(|c| c.contains("TCP")), "{:?}", session.state.page.rows[0].c);
    assert_eq!(session.state.selection.frame, Some(1));
    let detail = session.state.selection.detail.as_ref().expect("first frame detail");
    assert!(!detail.tree.is_empty());
    assert!(!detail.bytes.is_empty());

    // Field selection and byte-range highlights link the protocol tree to the hex view.
    let rows = session.state.visible_tree();
    let (path_parts, start, len) = rows
        .iter()
        .find_map(|row| {
            let (start, len) = row.range?;
            if len > 0 && (start + len) as usize <= detail.bytes.len() {
                Some((row.path.clone(), start, len))
            } else {
                None
            }
        })
        .expect("a visible tree field with a byte range");
    assert!(session.select_tree_path(&path_parts));
    assert_eq!(session.state.byte_highlights(), vec![(start, len)]);
    assert!(session.select_byte(start + len - 1));
    let linked = session.state.selection.selected_field.as_ref().expect("byte-linked field");
    let (ls, ll) = linked.range.expect("byte-linked field has a range");
    assert!(start + len - 1 >= ls && start + len - 1 < ls + ll);

    // A byte click inside the IPv4 destination address selects that field (offset 30, 4 bytes).
    assert!(session.select_byte(33));
    let dst = session.state.selection.selected_field.as_ref().expect("byte 33 field");
    assert_eq!(dst.label, "Destination Address: 192.168.100.158");
    assert_eq!(dst.range, Some((30, 4)));
    assert_eq!(session.state.byte_highlights(), vec![(30, 4)]);

    // Valid filter uses the engine's actual filtered rows and selects the first match.
    match session.apply_filter("dns").expect("apply dns filter") {
        deepsea_core::FilterOutcome::Applied { .. } => {}
        other => panic!("expected applied filter, got {other:?}"),
    }
    assert_eq!(session.state.applied_filter, "dns");
    assert!(matches!(session.state.filter_state, deepsea_core::FilterState::Valid));
    assert_eq!(session.state.page.rows.len(), 64);
    assert_eq!(session.state.page.rows[0].num, 479);
    assert!(!session.state.page.has_more);
    assert_eq!(session.state.selection.frame, Some(479));

    // Invalid filter is rejected with an actionable message and leaves rows intact.
    let outcome = session.apply_filter("dns.qry.name ==").expect("invalid filter check");
    match outcome {
        deepsea_core::FilterOutcome::Invalid(message) => assert!(!message.is_empty()),
        other => panic!("expected invalid filter, got {other:?}"),
    }
    assert!(session.state.filter_state.is_invalid());
    assert!(matches!(session.state.error, Some(deepsea_core::UiError::InvalidFilter(_))));
    assert_eq!(session.state.applied_filter, "dns");
    assert_eq!(session.state.page.rows.len(), 64);
    assert_eq!(session.state.selection.frame, Some(479));

    // Clear resets the filter, returns to page 1 and selects the first actual row.
    session.clear_filter().expect("clear filter");
    assert_eq!(session.state.applied_filter, "");
    assert_eq!(session.state.page.offset, 0);
    assert_eq!(session.state.page.rows.len(), 100);
    assert_eq!(session.state.page.rows[0].num, 1);
    assert!(session.state.page.has_more);
    assert_eq!(session.state.selection.frame, Some(1));
    assert!(session.state.error.is_none());

    // TLS frames carry followers with a null filter in sharkd's response; selection
    // must still load the real protocol tree and bytes.
    match session.apply_filter("tls").expect("apply tls filter") {
        deepsea_core::FilterOutcome::Applied { .. } => {}
        other => panic!("expected applied tls filter, got {other:?}"),
    }
    assert_eq!(session.state.page.rows.len(), 9);
    assert_eq!(session.state.selection.frame, Some(485));
    let detail = session.state.selection.detail.as_ref().expect("TLS detail");
    assert!(!detail.tree.is_empty());
    assert!(!detail.bytes.is_empty());
    assert!(session.state.error.is_none());
}

#[test]
fn bye_reaps_child() {
    let mut engine = engine!();
    engine.load_file(&fixture("dns-mdns.pcap")).expect("load");
    engine.bye().expect("bye");
    assert!(!engine.is_running());
}

#[test]
fn packet_comments_are_appended_and_reported() {
    let mut engine = engine!();
    let path = fixture("dns-mdns.pcap");
    engine.load_file(&path).expect("load dns-mdns.pcap");

    let before = engine.frames(0, 1, "").expect("frames");
    assert!(!before[0].has_comment(), "fixture frame 1 starts without a comment");

    engine.set_comment(1, "first note").expect("setcomment 1");
    engine.set_comment(1, "second note").expect("setcomment 2");

    let rows = engine.frames(0, 1, "").expect("frames after comment");
    assert!(rows[0].ct);
    assert_eq!(
        rows[0].comments,
        vec!["first note".to_string(), "second note".to_string()]
    );
    assert_eq!(rows[0].comment_text().as_deref(), Some("first note; second note"));

    let detail = engine.frame(1).expect("frame 1");
    assert_eq!(detail.comments, rows[0].comments);
    assert_eq!(detail.comment.as_deref(), Some("first note"));

    let other = engine.frames(1, 1, "").expect("frames frame 2");
    assert!(!other[0].has_comment(), "comments are per frame");
}
