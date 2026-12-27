# DeepSea · Windows toolbar and packet grid review

[Reviewed source](https://github.com/unraveltao/DeepSea/commit/32fcc6935f3e857832d94de35cc0a639e1c8e06d) · Rust 1.101.0 · GPUI 0.3.0 · Wireshark 5.0.1 · 2026-12-27 UTC

**Scoped result — passed for the tested packet grid and toolbar cases. Overall design acceptance and Wireshark parity remain open.** The screenshots below are captures of the Windows x64 GPUI executable extracted from the portable archive. They use the bundled local `engine/sharkd.exe`. No private capture, performance run, driver installation or network listener was used.

## Same packet in six native views

| Toolbar state | Light | Dark | Complete packet rows |
| --- | --- | --- | ---: |
| Simple, one row by default | [Porcelain](simple-light.png) | [Obsidian](simple-dark.png) | 13 |
| Simple with Extended Toolbar checked | [Porcelain](extended-light.png) | [Obsidian](extended-dark.png) | 12 |
| Focus, one compact row | [Porcelain](focus-light.png) | [Obsidian](focus-dark.png) | 13 |

Each image shows a 1320 × 820 logical client area on a 144 DPI display (1980 × 1230 physical pixels), English UI, layout A, 26 px rows. The Window capture targeted the GPUI app alone. The test used window-scoped Windows mouse, wheel, text and key messages. These are real app interactions, with no synthetic packets or substitute UI. They do not validate the physical input device or all platform integrations.

## Reproduce

1. Use the [exact upstream sample](../../../../../test/captures/dns-mdns.pcap). SHA256 `4627bc7d6b0ae25c5d2f97ad317f1b53a7b050dd13d4c1d8e4a7b2b47f508f32`. Extract the full Windows preview to a writable folder. Run `Open-Sample.cmd` for the included copy. For a specific appearance run `Start-DeepSea.cmd --theme=light --mode=simple --layout=a --density=compact samples\dns-mdns.pcap`. Use `--theme=dark`, `--extended-toolbar` or `--mode=focus` for other views.
2. Filter for `dns` and press Enter. Expect 64 matches out of 587 total, including ICMP errors containing DNS. Select row 5, packet **496**. Inspect the DNS query name by clicking the matching byte and then the field. Expected name `1.pool.ntp.org`, offset `0x0036` through `0x0045`, length 16. Upstream Windows TShark `-n -r <sample> -Y "frame.number == 496" -T pdml` independently confirmed the range and bytes `013104706f6f6c036e7470036f726700`.
3. Open the right toolbar **…**, select **Extended Toolbar** and check its mark. Reverse it. Repeat from **View**, enter Focus and return to Simple. The filter, selected packet, field and data range should persist. Escape, repeated click and outside click should dismiss the popover. A click on packet 497 should both dismiss and select it. Reopen with saved settings and no command-line toolbar override.
4. Scroll down two notches and back. With Extended Toolbar on, use Go to frame for 546. Switch back to Simple and go to 587. Inspect first and last visible rows. Repeat at different window sizes and densities.

## Results and limits

| Area | Result | Observation |
| --- | --- | --- |
| Build and tests | Passed | MSVC x64 Release and Linux offline builds. 49 app + 14 core + 8 real sharkd tests on each system. Same 71 test names, zero failed or ignored. Existing unused-code and manifest warnings remain. [Test evidence](tests.txt). |
| Package | Passed on the build machine | All 1,638 files matched after extraction. PE32+ AMD64 executable. Both launchers ran. Without an engine override the child process path resolved to the extracted package. No clean-machine or signature test. |
| Toolbar | Passed in tested states | Simple 44, Extended 80, Focus 40 logical px. Extended moves the header down 54 physical px. View toggle, overflow, Escape, repeat, outside click, remembered option and one old Professional profile checked. Old Professional opens Simple with Extended Toolbar on. Sidebar hidden or expanded remains independent. |
| Filtering and selection | Passed in tested states | Apply, Enter, pin, history, Clear, invalid expression, error tooltip and recovery. Select 496 and inspect linked bytes. Switching density or mode independently is distinct from changing pane layout. |
| Packet grid | Passed in tested states | 31 captures and 373 visible row observations, including repeat views. No partial DNS or ICMP badges. All seven visible text anchors within 1 physical pixel of their header anchor, badge center error 0. [Measurements](geometry.csv). This measures rendered ink edges, not whole-window design equivalence. |
| Scrolling and jumps | Passed in tested states | [Two wheel notches](wheel.png) left 13 complete rows. Scrolling back restored an identical PNG hash. [Jump to 546](goto-546.png) left 12 complete rows in Extended. [Frame 587](last-587.png) reachable. Observed logical row pitches 26/30/34. Touchpad and other DPI settings remain unverified. |
| Window size | Partial | At 960 × 680 the list shows 10/9 full rows in Simple/Extended. A tooltip exposes clipped Info content. At 1500 × 900 Extended shows 14. [Narrow ASCII](narrow.png) clips on the right. A partial tree row can appear under the heading in Focus. |
| Design parity | Open | Top-right layout/sidebar/mode controls, menu presentation, sidebar dimensions, detail-tree columns and status bar still differ. The requested 22/26/30 density set does not match the current 26/30/34. Adjustable packet columns, independent text size and splitters still need work. |
| Wider parity | Blocked or unverified | Live capture, some save/restart/zoom actions and many advanced commands are unavailable. No Npcap run, performance comparison, 100/125% DPI test, physical touchpad, native Snap, accessibility audit or complete upstream action-by-action acceptance. Keep the [parity register](../../FEATURE-PARITY.md) open. |

## Build and artifact identity

Build the reviewed revision in `gpui/` with the locked Rust toolchain, cached dependencies, a separate `CARGO_TARGET_DIR`, an empty review profile and `DEEPSEA_SHARKD` pointing to the matching 5.0.1 executable. Run both commands in a configured x64 MSVC shell on Windows. Reject any skipped real-engine test.

```
cargo test --release --offline --locked --workspace -j 1 -- --nocapture --test-threads=1
cargo build --release --offline --locked -p deepsea-app -j 1
```

The Linux test run used the locked offline workspace test profile and the real engine, followed by both development and release builds. Use the [test log extract](tests.txt) for exact host-specific results. The ZIP includes runtime DLLs, Wireshark tools and data, license notices and the sample. The preview is unsigned. No public stable release or default-branch merge is implied.

| File | SHA256 |
| --- | --- |
| DeepSea-GPUI-Windows-x64-32fcc69.zip | `f8be45bc10f2da27b95a1da3c0171a79708b0c2aabe8238c5dcd67d5727af988` |
| DeepSea.exe | `cb86916b9dae5550acd213d5a1c5dd59f334aba034514e4e8f4676e7f9413a3b` |
| engine/sharkd.exe | `e384e05d9e72697dc7236f6b7f96c4ab64467f0bdb541725d8f20bcd961ac04c` |
| DeepSea-32fcc69-demo.mp4 | `c5b4526fb642301abf380eba80b1cc77b470dff4ab607566e4fe93bdab3b8623` |

Keep the upstream GPL notices and attribution with all copies. The original Qt UI is a separate reference build.
