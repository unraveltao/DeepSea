# DeepSea GPUI status

Updated: 2026-12-27. Branch: `deepsea/gpui-development`. Reviewed code frozen
at `32fcc6935f3e857832d94de35cc0a639e1c8e06d`.

The Linux sections below record checks that ran on the Linux host for earlier
builds; each keeps its commit and evidence directory. The Windows x64
acceptance record for `32fcc69` is
[acceptance/32fcc69/README.md](acceptance/32fcc69/README.md), with its
`SHA256SUMS.txt`, test log extract, geometry measurements and ten
public-fixture screenshots. It is a scoped pass: overall design acceptance and
Wireshark parity remain open.

## Commits in this increment

| Commit | Summary |
|---|---|
| `b1d718f` | Load real packets, auto-select, filter reset and list sizing |
| `0a9ece1` | Quick filters, capture-unavailable controls, TLS follower null fix |
| `dd9a2ca` | Scroll tree to byte-linked field and report appendix ranges |
| `8b424d9` | Workspace sidebar with quick command, groups and theme toggle |
| `fc580ed` | Byte selection footer with hex/ASCII copy and protocol badges |
| `2f96eba` | Integrated titlebar, three modes, layouts and persisted preferences (UI-02, UI-03) |
| `514f561` | Select filtered frames in place instead of jumping to a raw page |
| `fec8cc2` | Display-filter field completion, applied-filter history and pinned favorites |
| `9758a85` | Docs for the UI-04 filter increment |
| `d926346` | Engine packet flags in the list and packet comments through sharkd `setcomment` |
| `6717ec5`..`32fcc69` | Independent Extended Toolbar and sidebar rail, shared packet grid geometry, single-row Focus toolbar and row-aligned scrolling |

The tracked frontend lives in `gpui/` (workspace, crates, assets, `Cargo.lock`,
`rust-toolchain.toml`). Repo-local Git identity:
`DeepSea GPUI Bot <deepsea-gpui@users.noreply.github.com>`.

## Windows x64 acceptance at 32fcc69 (scoped)

Evidence: [acceptance/32fcc69/README.md](acceptance/32fcc69/README.md) (14 files;
`sha256sum -c SHA256SUMS.txt` passes). Host: Windows x64, Rust 1.101.0, GPUI
0.3.0, Wireshark 5.0.1 bundled `engine/sharkd.exe`, 144 DPI (150% scaling),
1320 × 820 logical client area (1980 × 1230 physical pixels), English UI,
layout A, 26 px rows.

| Check | Result |
|---|---|
| Build and tests | PASS — MSVC x64 Release and Linux offline builds; 49 app + 14 core + 8 real-sharkd tests on each OS; same 71 test names, zero failed or ignored. Existing unused-code and manifest warnings remain. |
| Screens | PASS in tested states — Simple one 44 px row by default, Simple with the independent Extended Toolbar checkbox at 80 px (two rows), Focus at 40 px, each light (Porcelain) and dark (Obsidian). A legacy Professional profile opens Simple with Extended Toolbar on. |
| Filtering and selection | PASS in tested states — filter `dns` gives 64/587; frame 496 byte/field linkage shows `1.pool.ntp.org` at `0x0036`–`0x0045` (16 bytes). |
| Packet grid | PASS in tested states — 31 captures and 373 visible row observations; no partial protocol badges; visible text anchors within 1 physical px of header anchors; observed logical row pitches 26/30/34. |
| Scrolling and jumps | PASS in tested states — two wheel notches leave 13 complete rows, scrolling back restores the identical PNG hash, Go to 546 leaves 12 complete rows in Extended, frame 587 reachable. |
| Window size | PARTIAL — 960 × 680 shows 10/9 full rows in Simple/Extended and a tooltip exposes clipped Info content; 1500 × 900 Extended shows 14; narrow ASCII clips on the right; a partial tree row can appear under the heading in Focus. |
| Design parity | OPEN — top-right layout/sidebar/mode controls, menu presentation, sidebar dimensions, detail-tree columns and status bar differ; the requested 22/26/30 density set does not match the current 26/30/34; adjustable packet columns, independent text size and splitters still need work. |
| Wider parity | BLOCKED / UNVERIFIED — live capture, some save/restart/zoom actions and many advanced commands are unavailable; no Npcap run, performance comparison, 100/125% DPI test, physical touchpad, native Snap, accessibility audit or complete upstream action-by-action acceptance. Per-action CSV statuses remain unverified. |

The package passed on the build machine (all 1,638 files matched after
extraction, PE32+ AMD64, both launchers ran); it is unsigned, with no
clean-machine or signature test. The matching portable Windows x64 ZIP is
prepared for private owner review as a draft, not a public release.

## Verified on Linux (earlier build, historical)

These checks ran on the Linux host at `d926346` and earlier commits; they are
kept as history and do not describe `32fcc69`.

- `cargo check --workspace --all-targets --offline` — PASS (warnings only).
- `cargo build -p deepsea-app --offline` — PASS.
- `DEEPSEA_SHARKD=/work/build/upstream/run/sharkd CARGO_BUILD_JOBS=1 cargo test --workspace --offline`
  — PASS: 24 `deepsea-app` unit tests + 14 `deepsea-core` unit tests + 8
  real-sharkd integration tests = **46 tests**.
  Fixtures: `test/captures/dns-mdns.pcap` (587 frames), upstream v5.0.1 engine
  at `/work/build/upstream/run/sharkd`.
- Toolchain: Rust 1.101.0, GPUI 0.3.0 and matching platform crates, one compiler
  job, external target dir `/work/build/cargo-target`. `rustfmt` and `clippy`
  are not installed on this host.

## UI-02 / UI-03 (issues #3 and #4) — earlier Linux build (historical)

Screenshots captured with the real engine and a real capture on Xvfb
(`1400x900x24`, X11): `doc/deepsea/gpui/screenshots/` (copy of
`/work/evidence/gpui-workbench-514f561/`).

| Check | Result |
|---|---|
| Compact, Professional and Focus modes in Obsidian (dark) and Porcelain (light) | PASS — `compact-dark/light.png`, `professional-dark/light.png`, `focus-dark/light.png` |
| Integrated single titlebar: ring-shark mark, DeepSea, hamburger/full menus, centered file name | PASS on Linux; Windows custom titlebar **pending** |
| Linux fallback keeps the native titlebar and renders no fake window buttons | PASS — controls are compiled only under `cfg!(target_os = "windows")` |
| Windows `TitlebarOptions { appears_transparent: true, .. }` + `window_control_area` Drag/Min/Max/Close | **pending** (no Windows host; API checked against GPUI 0.3.0 source) |
| Hamburger overflow opens all 11 original menus with state-aware entries | PASS — `overflow-menu.png` |
| F10 opens the same full menu | PASS — `f10-menu.png` |
| Bare Alt opens the menu (GPUI `ModifiersChanged`) | PASS on X11 after the test harness sets keyboard focus with `XSetInputFocus` (`alt-menu.png`); under Xvfb without a window manager no FocusIn was sent, so a plain XTest Alt press is dropped by GPUI's `keyboard_focused_window` check. Windows Alt **pending** |
| Ctrl+Shift+K command palette; Ctrl+K stays Capture Options | PASS — `command-palette.png`, `/work/evidence/gpui-workbench-514f561/ctrl-k-capture-options.png` |
| Mode switch keeps the real capture, applied filter, selection and details | PASS — `state-dns-selected.png` → `state-mode-switched.png` |
| Filtered frame selection stays on the filtered page | PASS — unit test `filtered_page_membership_uses_visible_rows`; screenshot state |
| Layouts A/B/C/D | PASS — `layout-b/c/d-dark.png` (A is the default screenshots) |
| Density compact / standard / comfortable row heights | PASS — `density-standard/comfortable-dark.png` in the evidence dir |
| Preferences view shows theme, mode, density and layout controls | PASS — `preferences-dark.png` |
| Preferences persist independently (theme, mode, density, layout, view) and survive relaunch | PASS — `prefs-after-mode-switch.json`, `relaunch-restores-mode.png`; unit tests cover round-trip, malformed and partial files, save/load |
| CLI `--theme/--mode/--density/--layout` override for the session only | PASS — unit test `startup_args_mode_density_layout_override` |
| Unavailable capture actions show accurate disabled state, no fake rows | PASS — Start/Stop/Options disabled with "capture unavailable"; Focus shows Stop disabled and capture state |

## UI-04 (issue #5) — filter completion, history and favorites — earlier Linux build (historical)

Screenshots with the real engine on Xvfb (`1400x900x24`):
`/work/evidence/gpui-ui04-fec8cc2/` and
`doc/deepsea/gpui/screenshots/filter-completion.png`, `filter-history.png`.

| Check | Result |
|---|---|
| Field-name completion for the trailing filter token from sharkd `complete` | PASS — `01-filter-completion.png` (`dns` → `dns — Domain Name System`, `dnsserver — DNS Server`); ordering/dedupe unit test `field_suggestions_order_exact_then_shorter_and_dedupe` |
| Tab or click accepts the suggestion and appends a space | PASS — `02-filter-completion-accepted.png`; unit tests `completion_query_takes_trailing_field_token`, `accept_completion_replaces_only_the_trailing_token` |
| Applied non-empty filters recorded newest first, de-duplicated, capped at 20, saved to preferences | PASS — `/tmp` prefs after UI run held `["tcp","dns"]`; unit tests `filter_history_records_newest_first_without_duplicates`, `filter_history_and_favorites_roundtrip_in_json` |
| Up/Down walks persisted history and returns to the live draft | PASS — `05-filter-history-navigate.png`; unit test `history_step_walks_recent_entries_and_returns_to_draft` |
| Pin/unpin favorites from the filter bar; favorites shown in history panel and Professional chips | PASS — `04-filter-history-panel.png` (`★ dns`, Recent `tcp dns`, status "Pinned filter: dns"); unit test `filter_favorites_toggle_and_persist` |
| Stale completion replies ignored (generation + trailing token check) | PASS — guarded in `worker::Event::FilterCompletions` handler |

Still open in UI-04: configurable columns, sorting, setting marks/ignore,
custom coloring rules, virtual scrolling for large captures, 100k/1M performance.

## UI-04 (issue #5) — packet comments and engine flags — earlier Linux build (historical)

Screenshots with the real engine on Xvfb (`1400x900x24`):
`/work/evidence/gpui-ui04-d926346/` and
`doc/deepsea/gpui/screenshots/packet-comments.png`, `packet-comment-dialog.png`.

| Check | Result |
|---|---|
| Packet list shows engine-reported comment / marked / ignored state in a trailing Flags column | PASS — `06-comment-appended.png` (✎ on frame 2 only); unit tests `frame_row_deserializes_engine_flags_and_comments`, `frame_row_comment_text_ignores_blank_comments` |
| Comment text from the engine appears next to the protocol details | PASS — `06-comment-appended.png` (`✎ first note; second note`) |
| "Add packet comment…" (Edit menu, command palette) opens a dialog for the selected frame | PASS — `02-palette-comment-command.png`, `03-comment-dialog.png`; with no frame selected the action only shows a message (guard in `open_packet_comment`, not exercised in a screenshot) |
| Dialog lists the comments the frame already has and states that comments are appended, not edited | PASS — `05-comment-dialog-existing.png` |
| Blank comments rejected before reaching the engine | PASS — unit test `packet_comment_validation_trims_and_rejects_blank` |
| Comments are appended by sharkd `setcomment`, then the page and the selected frame are re-read from the engine | PASS — real-sharkd test `packet_comments_are_appended_and_reported`; unit tests `test_add_frame_comment_updates_rows_and_detail`, `test_add_frame_comment_rejects_out_of_range` |
| Adding a comment keeps the expanded tree and the selected field | PASS — unit test `test_add_frame_comment_updates_rows_and_detail` |
| `frame.comment` still completes in the filter field after commenting | PASS — `07-filter-comment-completion.png` |
| Setting marks or ignoring packets from the UI | **Not implemented** — sharkd 5.0.1 has no method to set them; flags are only displayed when the engine reports them |
| Editing or deleting an existing comment | **Not implemented** — sharkd `setcomment` only appends; the dialog says so instead of offering edit/delete |

## Windows checks still pending after 32fcc69

- Windows titlebar: drag, double-click maximize/restore, Snap layouts, system
  menu, resize borders, multi-DPI (100/125% and other values), and
  keyboard/assistive access.
- Top-right layout/sidebar/mode controls, menu presentation, sidebar dimensions,
  detail-tree columns and status bar design parity.
- Npcap live capture and dumpcap lifecycle.
- Clean-machine package check and Authenticode signature.
- 28-screen Qt comparison, 100k/1M performance and complete per-action parity.

## Known gaps (not implemented yet)

- Live capture (dumpcap), capture options, interfaces, extcap.
- Packet list column configuration/sorting, setting marks/ignore, editing or
  deleting comments, custom coloring rules; virtual scrolling and 100k/1M
  performance.
- Expert info browser, telephony, wireless, tools, I/O graphs: placeholder views.
- Tap output tables (Statistics/Conversations): engine tap list only.
- Full Qt menu/action parity: see [FEATURE-PARITY.md](FEATURE-PARITY.md).
