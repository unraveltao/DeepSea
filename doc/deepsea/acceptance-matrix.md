# DeepSea UI acceptance matrix

Updated: 2026-12-26
Branch: `deepsea/server-development`
Current commit: `16fab71` (base checkpoint `89800dd`; upstream Wireshark v5.0.1 `a9589dc`)
Approved design: `doc/deepsea/deepsea-ui-export.pen`, 14 views in each of
Obsidian (dark) and Porcelain (light), 28 frames total.

This matrix is an honest status record, not a claim of visual or functional
equivalence. "Matched" requires both pixel-level inspection of a real Qt
screenshot against the approved frame and the listed behavior checks.
"Partial" means the real Qt component exists and/or theme styling is applied but
layout, density, typography, navigation or dialog hierarchy still differs from
the approved design. "Not started" means no dedicated implementation exists and
only the original upstream screen/dialog is reachable.

## Baseline evidence (before this matrix)

Qt probe (fresh profiles, offscreen, `tools/deepsea-check-ui.py`):

- Reference upstream v5.0.1 `/work/evidence/qt-base-final`: 5/5 groups pass,
  111 checks (idle 3, workbench 29, details 11, custom 11, dialogs 57; 26 dialog
  classes).
- Candidate DeepSea light `/work/evidence/qt-final-deepsea-light`: 5/5 groups,
  169 checks pass; parity 0 missing actions, 0 shortcut collisions, menus /
  context menus / 26 dialogs identical, fixture field/count/color identical.
- Candidate DeepSea dark `/work/evidence/qt-final-deepsea-dark`: 5/5 groups,
  169 checks pass, same parity.
- Candidate Wireshark theme `/work/evidence/qt-final-wireshark-light`: 5/5
  groups, 111 checks pass, exact 563/553 action parity (0 extra actions).
- Re-run after badge accents (`16fab71`): `/work/evidence/qt-badge-deepsea-light`,
  `qt-badge-deepsea-dark`, `qt-badge-wireshark-light`, all 5/5 groups pass,
  169/169/111 checks with identical parity.

pytest (unset `WIRESHARK_CONFIG_DIR`, `-n 0 -q`):

- Upstream core (`suite_theme.py`, `suite_dfilter`, `suite_fileformats.py`):
  3,172 passed, 157 skipped, 0 failed
  (`/work/evidence/pytest-upstream-core.log`).
- Candidate core: 3,386 passed, 175 skipped, 0 failed
  (`/work/evidence/pytest-candidate-core.log`,
  `pytest-candidate-core-badges.log` after badge commit). The extra 214 passes
  and 18 skips are DeepSea theme parameterization.
- Upstream extended (coloring_rules, profile_inherit, follow*, outputformats,
  io, mergecap, text2pcap, dissection, wslua): 497 passed, 0 failed
  (`pytest-upstream-extended.log`).
- Candidate extended: 497 passed, 0 failed (`pytest-candidate-extended.log`).
- Explicit skips in core: suite_theme.py 943 (50 light cards not lifted /
  36 skip on candidate), 952 (50 dark cards lifted / 36 candidate), 966
  (36 separator pinned / 28 candidate), 1146 (12 candidate: no highlight pin /
  11 no highlightedText pin / 13 no busyText pin), 1967
  (`WS_THEME_EXTRA_DIR is not set`), suite_fileformats.py 466 and 475
  (`strato has not been enabled via --enable-stratoshark`).
- The 38 extended failures in the original handoff baseline came from a
  globally set `WIRESHARK_CONFIG_DIR`; with it unset both builds pass.

Core probe (`tools/deepsea-check-core.py`):

- Upstream `/work/evidence/core-base`: 37 checks, 35 valid; pre-existing
  failures `encapsulations` (editcap -T output) and `pcap-bytes` (round-trip
  byte compare).
- Candidate `/work/evidence/core-candidate`: same two pre-existing failures,
  `matches: true`; three non-semantic `matches: false` rows (`defaultprefs`
  temp dir path, `fields` hash-order multiset, `export-pdml` 1-byte build path
  comment). Registry counts unchanged: 3,250 protocols, 3,039 dissectors,
  30 plugins.

## Per-view status

Screenshot names below are relative to the evidence root. `light` refers to
`qt-badge-deepsea-light` and `dark` to `qt-badge-deepsea-dark` (final
screenshots after this matrix are written to `/work/evidence/night-final` and
cross-referenced in `doc/deepsea/server-validation.md`).

### 1. Packets

| Theme | Actual component / entry | Behavior to preserve | Expected design | Observed status | Remaining work | Test | Screenshot |
|---|---|---|---|---|---|---|---|
| Dark | `WiresharkMainWindow` main stack, `PacketList`, `ProtoTree`, `DataSourceTab`, `deepsea_workspace.cpp` sidebar/panes/filters | Full column set/customization, sorting, coloring rules, field-to-byte sync, mark/ignore, context menus, all shortcuts | Narrow 202 px sidebar, 56 px session header, Start/Stop/Options, filter bar + quick chips, protocol badges, 2-line details/bytes headers | Partial | Column header text/order (`No.` vs `#`, extra Delta), row density, selection accent, header metadata, badge alignment, byte pane offset line, monochrome toolbar icons | `qt-badge-deepsea-dark` 67 workbench checks; `workbench.png`, `details.png`, `details-details.png` | `workbench.png`, `details.png`, `details-details.png` |
| Light | same | same | Porcelain variant of the same layout | Partial | same as dark; separate light typography/spacing/selection checks | `qt-badge-deepsea-light` 67 workbench checks | `workbench.png`, `details.png`, `details-details.png` |

### 2. Start capture

| Theme | Actual component / entry | Behavior to preserve | Expected design | Observed status | Remaining work | Test | Screenshot |
|---|---|---|---|---|---|---|---|
| Dark | Upstream `WelcomePage` / capture interface page; sidebar "Capture"/"Capture options"; `CaptureOptionsDialog` | Interface list, capture filter (BPF), promiscuous/snaplen/buffer/output/ring buffer/auto-stop, extcap/remote, start/stop, Ctrl+K options | Dedicated "Capture setup" workspace: filter header, interface table with activity/link/promiscuous/snaplen/buffer, output/ring/auto-stop panels | Not started | New capture setup view built from real interface/capture option models, not mock data; preserve all capture options and legacy welcome page | Dialogs probe `actionCaptureOptions`; no dedicated view test yet | `dialogs-actionCaptureOptions.png` only (old welcome page `idle.png`, not design) |
| Light | same | same | Porcelain variant | Not started | same as dark | same | `dialogs-actionCaptureOptions.png` only |

### 3. Follow stream

| Theme | Actual component / entry | Behavior to preserve | Expected design | Observed status | Remaining work | Test | Screenshot |
|---|---|---|---|---|---|---|---|
| Dark | Upstream Follow Stream dialog (`actionAnalyzeFollowTcpStream`/UDP/TLS) | Stream filter, ASCII/hex/raw, reassembly, save, find, previous/next, apply filter, playback controls | Full-window "Follow stream" layout with stream header, conversation controls, client/server colored transcript, footer stream stats | Not started | Reskin/re-layout using real FollowStreamDialog model while keeping all modes/actions; dialog styling only | Not in 26-dialog probe; need focused probe | none yet |
| Light | same | same | Porcelain variant | Not started | same | same | none yet |

### 4. Statistics

| Theme | Actual component / entry | Behavior to preserve | Expected design | Observed status | Remaining work | Test | Screenshot |
|---|---|---|---|---|---|---|---|
| Dark | Upstream Statistics dialogs (Protocol Hierarchy, Capture File Properties, Packet Lengths, etc.) | All statistics taps, CSV/export, filter application, tree sorting | Statistics workspace summary with overview cards, traffic-over-time chart, protocol hierarchy table | Partial | No statistics workspace; dialogs exist and receive theme QSS; need combined summary view using real tap data | `dialogs-actionStatisticsProtocolHierarchy`, `PacketLengths`, `CaptureFileProperties` in dialogs probe | `dialogs-actionStatisticsProtocolHierarchy.png`, `dialogs-actionStatisticsCaptureFileProperties.png` |
| Light | same | same | Porcelain variant | Partial | same | same | same filenames (light set) |

### 5. Expert info

| Theme | Actual component / entry | Behavior to preserve | Expected design | Observed status | Remaining work | Test | Screenshot |
|---|---|---|---|---|---|---|---|
| Dark | `ExpertInfoDialog` via sidebar "Expert info" / Analyze menu | Severity counts, group by, filter/search, apply as filter, go to packet, export | Full-window expert table with summary cards, severity/group columns, selected-event detail panel | Partial | Original dialog opens and is styled; workspace layout/selection detail not implemented | `actionAnalyzeExpertInfo` dialogs probe | `dialogs-actionAnalyzeExpertInfo.png` |
| Light | same | same | Porcelain variant | Partial | same | same | `dialogs-actionAnalyzeExpertInfo.png` |

### 6. Preferences

| Theme | Actual component / entry | Behavior to preserve | Expected design | Observed status | Remaining work | Test | Screenshot |
|---|---|---|---|---|---|---|---|
| Dark | `PreferencesDialog` (all preference panes), sidebar "Preferences" | Every existing preference page/parameter, profiles, name resolution, TLS keys, plugins, advanced, apply/reset | Two-pane preferences: category list + appearance with theme cards, density, coloring, split position, font size | Partial | Dialog styled with `deepsea-dialogs.qss`; no design summary pane or theme cards; keep all upstream pages | `actionEditPreferences` dialogs probe; `suite_theme` | `dialogs-actionEditPreferences.png` |
| Light | same | same | Porcelain variant | Partial | same | same | `dialogs-actionEditPreferences.png` |

### 7. Advanced tools

| Theme | Actual component / entry | Behavior to preserve | Expected design | Observed status | Remaining work | Test | Screenshot |
|---|---|---|---|---|---|---|---|
| Dark | Menus/sidebar (Analyze, Statistics, Telephony, Wireless, Tools); individual original dialogs | All tools reachable with original actions/shortcuts | Searchable tool launcher grouped Analyze / Statistics / Telephony / Wireless & tools | Not started | Build tool launcher using existing QActions, no mock UI | No dedicated test | none yet |
| Light | same | same | Porcelain variant | Not started | same | same | none yet |

### 8. Command menu

| Theme | Actual component / entry | Behavior to preserve | Expected design | Observed status | Remaining work | Test | Screenshot |
|---|---|---|---|---|---|---|---|
| Dark | `CommandDialog` in `deepsea_commands.cpp`, Ctrl+Shift+K, quick-command button | Search/execute all original QActions, disabled state, dynamic menus, Ctrl+K remains Capture Options | Centered command palette with context section for selected packet, grouped actions, keyboard footer | Partial | Real search works and opens dialogs; layout is plain 3-column tree, no selected-packet context group/footer styling | DS-013 checks in workbench probe (`command_shortcut`, `command_executes_original`, `capture_options_shortcut`) | `workbench-commands.png` |
| Light | same | same | Porcelain variant | Partial | same | same | `workbench-commands.png` |

### 9. Home & files

| Theme | Actual component / entry | Behavior to preserve | Expected design | Observed status | Remaining work | Test | Screenshot |
|---|---|---|---|---|---|---|---|
| Dark | Upstream `WelcomePage` (open/recent/capture interfaces), `WelcomeHeaderWidget` | Open file, recent files, interfaces, capture startup, extcap, update/news | "Welcome to Wireshark / Start a capture or open an existing file", open/new buttons, interface table with addresses, recent captures table | Not started | Old welcome page still shows "DeepSea · Based on Wireshark" header, legacy interface list and sponsor/learn panel; redesign with real models | `idle` probe checks (`welcome_visible`, `file_open_available`) | `idle.png` |
| Light | same | same | Porcelain variant | Not started | same | same | `idle.png` |

### 10. Conversations & endpoints

| Theme | Actual component / entry | Behavior to preserve | Expected design | Observed status | Remaining work | Test | Screenshot |
|---|---|---|---|---|---|---|---|
| Dark | `ConversationDialog`, `EndpointDialog` (Statistics menu/sidebar) | All protocol tabs, limit to filter, name resolution, follow stream, apply filter, copy/export | Full-window conversations + endpoint summary split with direction/duration columns | Partial | Original dialogs open/styled; combined design workspace not implemented | `actionStatisticsConversations`, `actionStatisticsEndpoints` dialogs probe | `dialogs-actionStatisticsConversations.png`, `dialogs-actionStatisticsEndpoints.png` |
| Light | same | same | Porcelain variant | Partial | same | same | same filenames (light set) |

### 11. I/O graphs

| Theme | Actual component / entry | Behavior to preserve | Expected design | Observed status | Remaining work | Test | Screenshot |
|---|---|---|---|---|---|---|---|
| Dark | `IOGraphDialog`, Plot/Flow/TCP graph dialogs | Graph list, filters, styles, Y axis/fields, interval, zoom, export/copy | Full-window I/O graphs with header actions, chart, graph table, add/remove | Partial | Original dialogs styled; no design layout | `actionStatisticsIOGraph`, `actionStatisticsPlot`, `actionStatisticsFlowGraph` dialogs probe | `dialogs-actionStatisticsIOGraph.png`, `dialogs-actionStatisticsPlot.png`, `dialogs-actionStatisticsFlowGraph.png` |
| Light | same | same | Porcelain variant | Partial | same | same | same filenames (light set) |

### 12. Filters & coloring

| Theme | Actual component / entry | Behavior to preserve | Expected design | Observed status | Remaining work | Test | Screenshot |
|---|---|---|---|---|---|---|---|
| Dark | `FilterDialog` (display/capture/macros), `ColoringRulesDialog`, `EnabledProtocolsDialog`, `DisplayFilterExpressionDialog`, compact-color toggle | User coloring rules, filter semantics, profile scoping, enable/disable protocols, macros | Combined filters & coloring workspace with rule table/editor and profile scope | Partial | Original dialogs styled; compact badge coloring added (`16fab71`); combined workspace not implemented; custom rule #41697f preserved | dialogs probe + `custom` probe + `actionDeepSeaColors` checks | `dialogs-actionViewColoringRules.png`, `dialogs-actionAnalyzeDisplayFilters.png`, `custom.png` |
| Light | same | same | Porcelain variant | Partial | same | same | same filenames (light set) |

### 13. Telephony & wireless

| Theme | Actual component / entry | Behavior to preserve | Expected design | Observed status | Remaining work | Test | Screenshot |
|---|---|---|---|---|---|---|---|
| Dark | Telephony/Wireless menu actions (`VoipCallsDialog`, `RtpStreamDialog`, `WlanStatisticsDialog`, etc.) | All VoIP/SIP/RTP/WLAN/Bluetooth dialogs, playback, flow sequence, export | Combined telephony & wireless dashboard with RTP stream table and actions | Partial | Original dialogs open/styled; design dashboard not implemented | `actionTelephonyVoipCalls`, `RtpStreams`, `SipFlows`, `WirelessWlanStatistics` dialogs probe | `dialogs-actionTelephonyVoipCalls.png`, `dialogs-actionTelephonyRtpStreams.png`, `dialogs-actionWirelessWlanStatistics.png` |
| Light | same | same | Porcelain variant | Partial | same | same | same filenames (light set) |

### 14. Export & properties

| Theme | Actual component / entry | Behavior to preserve | Expected design | Observed status | Remaining work | Test | Screenshot |
|---|---|---|---|---|---|---|---|
| Dark | File export actions, `CaptureFilePropertiesDialog`, Export Objects / TLS keys | All export formats, export specified/displayed/marked packets, object export, properties, file compatibility | Capture file properties panel with metadata table and export target list | Partial | Original dialogs styled; design properties/export workspace not implemented | `actionStatisticsCaptureFileProperties` dialogs probe | `dialogs-actionStatisticsCaptureFileProperties.png` |
| Light | same | same | Porcelain variant | Partial | same | same | `dialogs-actionStatisticsCaptureFileProperties.png` |

## Open gaps and constraints

- No approved view is visually "matched" yet; only real Qt parity/behavior is
  verified by the probes above.
- Required preservation list: full packet-list columns/customization, packet
  tree/bytes sync, sorting, custom filters/colors, all QAction shortcuts and
  conditional actions, file compatibility, profiles/plugins, advanced analysis.
- Windows x64 portable EXE, MSVC 2019 + Qt 6.7.3 build and Npcap validation are
  separate acceptance gates; this Linux work does not claim them. Reproducible
  Windows instructions are recorded in `doc/deepsea/server-validation.md`.
- Only synthetic/upstream fixtures are used; no captures, profiles, tokens or
  raw logs are committed.
