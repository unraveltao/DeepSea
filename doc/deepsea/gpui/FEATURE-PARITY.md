# GPUI parity register

Source: Wireshark v5.0.1 and verified Qt reference. Counts are source/observation scopes,
not counts of independently implemented features. Every row starts as **not_verified**
for GPUI. Each newly implemented entry must identify the actual new action, tested
states, engine method or C ABI extension with evidence, and an independently reproducible check.

- actions.csv: 621 Qt Designer action declarations, including duplicates across forms.
- forms.csv: 114 Designer forms.
- action-references.csv: 295 action placements.
- dynamic-sites.csv: 1,195 conditional registration/action source candidates, must be reviewed;
  mark resolved with implementation or documented evidence that a candidate is not a user feature.
- runtime-actions.csv: 563 idle + 553 loaded observation records; preserve state and duplicate identity.
- runtime-menus.csv: full observed hierarchy and states in two profiles including conditional entries.
- Existing [design coverage](../acceptance-matrix.md) is the 14-per-theme Qt checkpoint map,
  not actual GPUI implementation. Update a separate GPUI 28-view table during implementation.
- Protocol/dissector/registered fields, plugins and traffic statistics must be compared on matched builds.
  Record platform-specific skips and optional feature differences, including Windows Npcap.
- Preserve all original shortcut meanings, per-state enablement, contextual actions, profile
  and file formats, dynamic registration, optional capabilities and help/docs access.

Do not change a row to passed merely because a menu opens. Link behavioral evidence for its
full relevant workflow. Record unsupported sharkd API gaps, proposed fallback and test. Report
partial and failed cases separately. Use source line or action ID plus actual fixture and evidence hash.

## GPUI incremental rows

Rows below describe what the Rust/GPUI frontend actually implements and how it was
checked. Everything not listed remains **not_verified** / **not implemented** in GPUI.
Evidence commits are on `deepsea/gpui-development`; screenshots are in
[`screenshots/`](screenshots/) and the check log in [STATUS.md](STATUS.md).

| ID | Scope | Implementation | Evidence | Status |
|---|---|---|---|---|
| UI-01 | sharkd stdio adapter, paging, typed requests, stale-result generation, process reap | `deepsea-core` engine/session, `worker.rs`; real `sharkd` integration tests | 7 real-sharkd tests on `test/captures/dns-mdns.pcap`; commits `2295fcf`..`514f561` | Linux passed; Windows engine pending |
| UI-02 | Integrated titlebar, branding, themes, modes, window controls | `ui.rs` `render_titlebar`, `logo.rs`, `theme.rs`; Windows `appears_transparent` + `window_control_area`; Linux native fallback | `screenshots/compact-dark.png`, `professional-dark.png`, `focus-dark.png` and light variants; `overflow-menu.png`, `alt-menu.png`, `f10-menu.png`; unit tests | Linux passed; Windows titlebar/Snap/DPI **pending** |
| UI-03 | Layouts A/B/C/D, density, compact/professional/focus, persisted preferences | `panes.rs` layouts, `preferences.rs`, `--theme/--mode/--density/--layout` | `layout-b/c/d-dark.png`, `preferences-dark.png`, `state-dns-selected.png` → `state-mode-switched.png`, `relaunch-restores-mode.png`; preference unit tests | Linux passed; Windows **pending** |
| UI-04 | Packet list paging, real rows, display filter check/apply/clear, field completion, history and pinned favorites, quick filters, command palette, filtered-frame selection, engine comment/mark/ignore flags, appending packet comments | `panes.rs` list/pager/filter bar/flags, `ui.rs` filter bar/history panel/comment dialog, `worker.rs` `CompleteFilter`/`SetComment`, `filter_util.rs`, `preferences.rs`, `session.rs` filter check and `add_frame_comment` | real 587-frame capture; `filter-completion.png`, `filter-history.png`, `packet-comments.png`, `packet-comment-dialog.png`; `filtered_page_membership_uses_visible_rows`; filter/history/favorite/comment unit tests; real-sharkd `packet_comments_are_appended_and_reported` | Partial — configurable columns/sort, setting marks/ignore, editing or deleting comments, coloring rules and virtual scrolling not implemented |
| UI-05 | Protocol tree, hex/ASCII, byte↔field linkage, copy hex/ASCII, protocol badges | `panes.rs` tree/bytes, `session.rs` field/byte selection | `fc580ed` byte footer tests; earlier `dark-field-selected.png`, `dark-byte-linked.png` in `/work/evidence` | Partial — packet diagram, field search, context menus not implemented |
| UI-06 | Capture home, interfaces, live capture, options | placeholder view + accurate disabled controls | `compact-dark.png` Start/Stop/Options disabled, "capture unavailable"; Focus Stop disabled | **Blocked / not implemented** (no dumpcap backend) |
| UI-07–UI-11 | Follow stream, Decode As, statistics, telephony, wireless, preferences, file/export/tools | Follow stream and analyse use real engine; most others placeholder | earlier evidence in `/work/evidence/gpui-workbench-*` | Mostly **not implemented**; see task book |
| UI-12 | Docs, matrix, screenshots, performance, Windows package | README, STATUS, this register, evidence screenshots | commits in this increment | Partial; Windows package and 100k/1M performance **not run** |
