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
