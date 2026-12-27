# DeepSea project instructions

DeepSea derives from Wireshark v5.0.1. Use `deepsea/gpui-development` for Rust GPUI frontend work.
Keep the upstream engine, GPL notices, dissectors, wiretap formats, capture behavior, profiles,
plugins, menus and shortcuts compatible. Qt checkpoints remain available as references.
The approved architecture and dependency constraints are in
[ADR-001](doc/deepsea/gpui/ADR-001.md) and the [task book](tasks/gpui-todo.md).
Use official GPUI and matching platform crate versions, lock dependencies and keep native code
cross-platform. Put GUI code in a clearly scoped Rust project; avoid changing upstream engine
when sharkd or existing utilities suffice.

Build in a project-local external build/target directory, run actual Rust/cargo tests and
same-fixture engine comparisons. Preserve independent pristine upstream binaries. Use one compiler
job on the resource-constrained server. Do not access host services, user traffic, private
credentials or unrelated projects. No analysis network listeners, driver installation or privileged GUI.
Use only public fixture or isolated controlled traffic. Root documentation must report completed,
failed, blocked and unverified checks. Update the row-based feature matrix on behavioral changes.
Reviewed UI acceptance evidence belongs under `doc/deepsea/gpui/acceptance/<short-sha>/` with a
verified `SHA256SUMS.txt`; it is the evidence gate for the matching documentation.
Review diffs and make small coherent local commits; transfer only public-safe code/evidence to
the user's development branch after review. Do not merge or formally release without instruction.
