# DeepSea GPUI status

Updated: 2026-12-27. Branch: `deepsea/gpui-development`.

This file records only checks that actually ran on the Linux host. Windows
checks stay **pending** until a Windows host runs them.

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

The tracked frontend lives in `gpui/` (workspace, crates, assets, `Cargo.lock`,
`rust-toolchain.toml`). Repo-local Git identity:
`DeepSea GPUI Bot <deepsea-gpui@users.noreply.github.com>`.

## Verified on Linux (this host)

- `cargo check --workspace --all-targets --offline` — PASS (warnings only).
- `cargo build -p deepsea-app --offline` — PASS.
- `DEEPSEA_SHARKD=/work/build/upstream/run/sharkd CARGO_BUILD_JOBS=1 cargo test --workspace --offline`
  — PASS: 16 `deepsea-app` unit tests + 10 `deepsea-core` unit tests + 7
  real-sharkd integration tests = **33 tests**.
  Fixtures: `test/captures/dns-mdns.pcap` (587 frames), upstream v5.0.1 engine
  at `/work/build/upstream/run/sharkd`.
- Toolchain: Rust 1.101.0, GPUI 0.3.0 and matching platform crates, one compiler
  job, external target dir `/work/build/cargo-target`. `rustfmt` and `clippy`
  are not installed on this host.

## UI-02 / UI-03 (issues #3 and #4)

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

## Windows checks still pending

- Native x86_64-pc-windows-msvc build, PE x64 and portable package.
- Six native Windows mode/theme screenshots with the real engine.
- Windows titlebar: drag, double-click maximize/restore, Snap layouts, system
  menu, resize borders, multi-DPI and keyboard/assistive access.
- Npcap live capture and dumpcap lifecycle.

## Known gaps (not implemented yet)

- Live capture (dumpcap), capture options, interfaces, extcap.
- Packet list column configuration/sorting, marks/ignore/comments, custom
  coloring rules; filter completion/history beyond quick filters.
- Expert info browser, telephony, wireless, tools, I/O graphs: placeholder views.
- Tap output tables (Statistics/Conversations): engine tap list only.
- Full Qt menu/action parity: see [FEATURE-PARITY.md](FEATURE-PARITY.md).
