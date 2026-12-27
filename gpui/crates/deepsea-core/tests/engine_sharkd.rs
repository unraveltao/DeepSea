//! Integration tests against the real Wireshark `sharkd -` engine.
//!
//! The engine executable is resolved from `DEEPSEA_SHARKD` or `PATH`; if neither is
//! available the tests skip cleanly so the crate still builds and tests without an engine.

use std::path::{Path, PathBuf};

use deepsea_core::{CheckResult, Engine, SharkdClient};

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
    assert_eq!(udp.filter, "udp.stream eq 129");
    assert_eq!(udp.stream, 129);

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
fn bye_reaps_child() {
    let mut engine = engine!();
    engine.load_file(&fixture("dns-mdns.pcap")).expect("load");
    engine.bye().expect("bye");
    assert!(!engine.is_running());
}
