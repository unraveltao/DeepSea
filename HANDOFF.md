# DeepSea 深海 · UI development handoff

Paused 2026-12-26. The development branch is `deepsea/ui-v0.1`, based on Wireshark v5.0.1 at `a9589dc5ca5dbe3c524ebb524f58e861b0afe4fc`. This checkpoint is **unfinished and unverified as a complete build**. The original and the earlier palette experiment ran. There is no completed Windows build or final desktop screenshot.

## What to keep

- Keep Wireshark's C/C++ core and Qt 6 desktop workflow. Preserve protocol parsing, capture, filters, packet formats, profiles, plugins, menus, context actions, shortcuts, configurable panes, accessibility, licensing and attribution. Leave existing settings intact.
- Use the [editable Pencil export](doc/deepsea/deepsea-ui-export.pen) with 14 screens per theme. [Black](doc/deepsea/capture-dark.png) and [white](doc/deepsea/capture-light.png) are design renders. Neutral surfaces, a restrained marine-blue fin, muted green and red cues, compact readable tables. Respect user coloring rules and the classic view.
- Review the [task list](tasks/todo.md), [design gaps](doc/deepsea/design-coverage.md), [static inventory](doc/deepsea/baseline/feature-list.md), [measured baseline](doc/deepsea/build-baseline.md) and [check summaries](doc/deepsea/baseline/upstream-checks.json).

## First work on the server

1. Check the exact handoff revision, available disk, memory and Qt dependencies. Keep a separate working directory and leave other workloads alone. Use the branch source. Earlier build copies do not include the last edits.
2. Review the Qt changes in `ui/qt/deepsea_workspace.*`, `deepsea_commands.cpp`, main-window layout, welcome header, application theme selection, packet list and coloring helpers. Check CMake/QRC registration and theme switching. Preserve Ctrl+K for capture options. The new command search uses Ctrl+Shift+K.
3. Build with constrained parallelism where resources allow. Compare pristine and candidate builds with identical flags on the same platform. Capture first compiler diagnostics, resolve real regressions in small steps, then verify light, dark and original theme with the Qt probe. Keep its plugin outside the product.
4. Check toolbar overflow, keyboard focus, pane resizing, field-to-byte selection, command state, marked/ignored packets, custom coloring and existing versus fresh profiles. Match all pre-existing commands including conditionally registered ones. Record differences and screenshots. Do not silently discard failed comparisons.
5. Complete the dynamic feature map and work through DS-020–037. Preserve upstream handlers. Windows native capture and installer decisions stay separate. Do not install drivers, capture user traffic, publish, merge or change global settings as part of this handoff.

## Reproduction

A clean copy can be obtained with `git clone --depth 1 --single-branch --branch deepsea/ui-v0.1 https://github.com/unraveltao/DeepSea.git`. Obtain a separate copy of tag `v5.0.1` to reproduce the baseline. Verify its commit against the hash above. See [build and test notes](doc/deepsea/build-baseline.md) for commands and known failures. Keep raw logs, captures, configuration files and screenshots containing private information outside the repository.
