//! Application shell: menu bar, session header, display-filter bar, sidebar,
//! status bar and modal dialogs. Packet/tree/bytes panes live in `panes.rs`.

use gpui::{
    App, Context, CursorStyle, Entity, Focusable, FontWeight, IntoElement, Rgba, SharedString,
    Window, div, prelude::*, px, svg,
};
use deepsea_core::{FilterState, Theme, View};

use crate::{CommandId, DeepSeaApp, FocusTarget, Modal, PaletteItem};
use crate::text_input::TextInput;
use crate::theme;

const MENU_H: f32 = 28.;
const HEADER_H: f32 = 44.;
const FILTER_H: f32 = 62.;
const SIDEBAR_W: f32 = 202.;
const STATUS_H: f32 = 24.;

const QUICK_FILTERS: [(&str, &str); 8] = [
    ("All", ""),
    ("TCP", "tcp"),
    ("TLS", "tls"),
    ("DNS", "dns"),
    ("HTTP", "http"),
    ("UDP", "udp"),
    ("ARP", "arp"),
    ("Errors", "_ws.malformed"),
];

pub(crate) fn builtin_commands() -> Vec<PaletteItem> {
    let cmd = |label: &str, hint: &str, action: CommandId| PaletteItem::Command {
        label: label.to_string(),
        hint: hint.to_string(),
        action,
    };
    vec![
        cmd("Open capture file…", "Ctrl+O", CommandId::OpenFile),
        cmd("Go to frame…", "Ctrl+G", CommandId::GoToFrame),
        cmd("Focus display filter", "Ctrl+F", CommandId::ApplyFilter),
        cmd("Clear display filter", "Ctrl+Shift+F", CommandId::ClearFilter),
        cmd("Toggle light/dark theme", "Ctrl+T", CommandId::ToggleTheme),
        cmd("Next frame", "↓", CommandId::NextFrame),
        cmd("Previous frame", "↑", CommandId::PrevFrame),
        cmd("First frame", "Home", CommandId::FirstFrame),
        cmd("Last frame", "End", CommandId::LastFrame),
        cmd("Expand all protocol details", "", CommandId::ExpandAll),
        cmd("Collapse all protocol details", "", CommandId::CollapseAll),
        cmd("Follow first stream of selected frame", "", CommandId::FollowFirst),
        cmd("Start capture…", "Ctrl+K", CommandId::OpenCaptureOptions),
        cmd("Show packets", "", CommandId::View(View::Packets)),
        cmd("Show capture files", "", CommandId::View(View::Files)),
        cmd("Show analysis", "", CommandId::View(View::Analyze)),
        cmd("Show statistics", "", CommandId::View(View::Statistics)),
        cmd("Show conversations", "", CommandId::View(View::Conversations)),
        cmd("Show expert info", "", CommandId::View(View::ExpertInfo)),
        cmd("Show follow stream", "", CommandId::View(View::FollowStream)),
        cmd("Show filters & coloring", "", CommandId::View(View::Filters)),
        cmd("Show preferences", "", CommandId::View(View::Preferences)),
        cmd("About DeepSea", "", CommandId::About),
        cmd("Quit", "Ctrl+Q", CommandId::Quit),
    ]
}

pub(crate) fn palette_items(
    input: &Entity<TextInput>,
    completion: &[String],
    cx: &App,
) -> Vec<PaletteItem> {
    let query = input.read(cx).content().trim().to_lowercase();
    let mut items: Vec<PaletteItem> = builtin_commands()
        .into_iter()
        .filter(|item| match item {
            PaletteItem::Command { label, .. } => {
                query.is_empty() || label.to_lowercase().contains(&query)
            }
            PaletteItem::Field(_) => true,
        })
        .collect();
    if !query.is_empty() {
        for field in completion {
            items.push(PaletteItem::Field(field.clone()));
        }
    }
    items
}

/// A menu entry: label, shortcut hint, and the command it runs.
struct MenuEntry {
    label: &'static str,
    hint: &'static str,
    command: Option<CommandId>,
}

fn menu_spec(name: &'static str) -> Vec<MenuEntry> {
    let e = |label, hint, command| MenuEntry { label, hint, command };
    match name {
        "File" => vec![
            e("Open capture…", "Ctrl+O", Some(CommandId::OpenFile)),
            e("Capture files", "", Some(CommandId::View(View::Files))),
            e("Quit", "Ctrl+Q", Some(CommandId::Quit)),
        ],
        "Edit" => vec![
            e("Focus display filter", "Ctrl+F", Some(CommandId::ApplyFilter)),
            e("Clear display filter", "Ctrl+Shift+F", Some(CommandId::ClearFilter)),
            e("Command palette…", "Ctrl+Shift+K", Some(CommandId::About)),
        ],
        "View" => vec![
            e("Packets", "", Some(CommandId::View(View::Packets))),
            e("Toggle theme", "Ctrl+T", Some(CommandId::ToggleTheme)),
            e("Expand all", "", Some(CommandId::ExpandAll)),
            e("Collapse all", "", Some(CommandId::CollapseAll)),
            e("Follow stream", "", Some(CommandId::View(View::FollowStream))),
        ],
        "Go" => vec![
            e("Go to frame…", "Ctrl+G", Some(CommandId::GoToFrame)),
            e("Next frame", "↓", Some(CommandId::NextFrame)),
            e("Previous frame", "↑", Some(CommandId::PrevFrame)),
            e("First frame", "Home", Some(CommandId::FirstFrame)),
            e("Last frame", "End", Some(CommandId::LastFrame)),
        ],
        "Capture" => vec![
            e("Start capture…", "Ctrl+K", Some(CommandId::OpenCaptureOptions)),
            e("Capture files", "", Some(CommandId::View(View::Files))),
        ],
        "Analyze" => vec![
            e("Analyze", "", Some(CommandId::View(View::Analyze))),
            e("Statistics", "", Some(CommandId::View(View::Statistics))),
            e("Conversations", "", Some(CommandId::View(View::Conversations))),
            e("Expert info", "", Some(CommandId::View(View::ExpertInfo))),
        ],
        "Statistics" => vec![e("Statistics", "", Some(CommandId::View(View::Statistics)))],
        "Telephony" => vec![e("Telephony", "", Some(CommandId::View(View::Telephony)))],
        "Wireless" => vec![e("Wireless", "", Some(CommandId::View(View::Wireless)))],
        "Tools" => vec![
            e("Tools", "", Some(CommandId::View(View::Tools))),
            e("Preferences", "", Some(CommandId::View(View::Preferences))),
            e("I/O graphs", "", Some(CommandId::View(View::IoGraph))),
        ],
        "Help" => vec![e("About DeepSea", "", Some(CommandId::About))],
        _ => Vec::new(),
    }
}

const MENUS: [&str; 11] = [
    "File", "Edit", "View", "Go", "Capture", "Analyze", "Statistics", "Telephony", "Wireless",
    "Tools", "Help",
];

fn section_label(label: &'static str, p: &theme::Palette) -> impl IntoElement {
    div()
        .px(px(8.))
        .py(px(4.))
        .text_size(px(10.))
        .font_weight(FontWeight::SEMIBOLD)
        .text_color(theme::c(p.text_faint))
        .child(label)
}

pub(crate) fn icon_el(kind: &str, color: u32, size: f32) -> impl IntoElement {
    let data = crate::icons::icon_svg(kind, color);
    svg()
        .data(&data)
        .text_color(theme::c(color))
        .w(px(size))
        .h(px(size))
}

impl DeepSeaApp {
    pub(crate) fn render_root(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        if let Some(target) = self.pending_focus.take() {
            let filter = self.filter_input.clone();
            let open = self.open_input.clone();
            let goto = self.goto_input.clone();
            let command = self.command_input.clone();
            let root = self.focus_handle.clone();
            cx.defer_in(window, move |_app, window, cx| {
                let handle = match target {
                    FocusTarget::FilterInput => filter.read(cx).focus_handle(cx),
                    FocusTarget::OpenInput => open.read(cx).focus_handle(cx),
                    FocusTarget::GotoInput => goto.read(cx).focus_handle(cx),
                    FocusTarget::CommandInput => command.read(cx).focus_handle(cx),
                    FocusTarget::Root => root.clone(),
                };
                window.focus(&handle, cx);
            });
        }

        let p = self.palette;
        let menu = self.render_menu(cx);
        let header = self.render_header(cx);
        let filter_bar = self.render_filter_bar(cx);
        let body = self.render_body(cx);
        let status = self.render_status_bar(cx);
        let modal = self.render_modal(cx);
        let sidebar = self.render_sidebar(cx);

        div()
            .key_context("Main")
            .track_focus(&self.focus_handle)
            .size_full()
            .flex()
            .flex_col()
            .relative()
            .bg(theme::c(p.bg))
            .text_color(theme::c(p.text))
            .font_family(theme::ui_font())
            .text_size(px(12.))
            .on_action(cx.listener(Self::on_open_file))
            .on_action(cx.listener(Self::on_go_to_frame))
            .on_action(cx.listener(Self::on_command_palette))
            .on_action(cx.listener(Self::on_focus_filter))
            .on_action(cx.listener(Self::on_apply_filter))
            .on_action(cx.listener(Self::on_clear_filter))
            .on_action(cx.listener(Self::on_toggle_theme))
            .on_action(cx.listener(Self::on_next_frame))
            .on_action(cx.listener(Self::on_prev_frame))
            .on_action(cx.listener(Self::on_next_page))
            .on_action(cx.listener(Self::on_prev_page))
            .on_action(cx.listener(Self::on_expand_all))
            .on_action(cx.listener(Self::on_collapse_all))
            .on_action(cx.listener(Self::on_open_capture_options))
            .on_action(cx.listener(Self::on_quit))
            .on_mouse_down(
                gpui::MouseButton::Left,
                cx.listener(|this, _: &gpui::MouseDownEvent, _window, cx| {
                    if this.menu.is_some() {
                        this.menu = None;
                        cx.notify();
                    }
                }),
            )
            .child(
                div()
                    .flex()
                    .flex_row()
                    .flex_1()
                    .min_h(px(0.))
                    .w_full()
                    .child(sidebar)
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .flex_1()
                            .min_w(px(0.))
                            .min_h(px(0.))
                            .child(menu)
                            .child(header)
                            .child(filter_bar)
                            .child(body)
                            .child(status),
                    ),
            )
            .children(modal)
    }

    fn render_menu(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let p = self.palette;
        let mut bar = div()
            .id("menu-bar")
            .relative()
            .flex()
            .flex_row()
            .items_center()
            .h(px(MENU_H))
            .flex_shrink_0()
            .px(px(6.))
            .gap(px(2.))
            .bg(theme::c(p.header_bg))
            .border_b_1()
            .border_color(theme::c(p.border));
        for name in MENUS {
            let active = self.menu == Some(name);
            bar = bar.child(
                div()
                    .id(SharedString::from(format!("menu-{name}")))
                    .px(px(8.))
                    .py(px(3.))
                    .rounded(px(4.))
                    .cursor_pointer()
                    .text_color(theme::c(if active { p.accent } else { p.text_muted }))
                    .when(active, |d| d.bg(theme::c(p.accent_bg)))
                    .hover(|s| s.bg(theme::c(p.button_hover)))
                    .child(name)
                    .on_click(cx.listener(move |this, _: &gpui::ClickEvent, _window, cx| {
                        this.menu = if this.menu == Some(name) { None } else { Some(name) };
                        cx.stop_propagation();
                        cx.notify();
                    })),
            );
        }
        if let Some(name) = self.menu {
            let entries = menu_spec(name);
            let mut panel = div()
                .absolute()
                .top(px(MENU_H))
                .left(px(8.))
                .w(px(260.))
                .flex()
                .flex_col()
                .p(px(4.))
                .gap(px(1.))
                .rounded(px(6.))
                .bg(theme::c(p.panel))
                .border_1()
                .border_color(theme::c(p.border))
                .shadow_lg()
                .occlude();
            for entry in entries {
                let command = entry.command;
                let enabled = command.is_some();
                let text_color = if enabled { p.text } else { p.text_faint };
                panel = panel.child(
                    div()
                        .id(SharedString::from(format!("menu-item-{name}-{}", entry.label)))
                        .flex()
                        .flex_row()
                        .items_center()
                        .justify_between()
                        .px(px(8.))
                        .py(px(4.))
                        .rounded(px(4.))
                        .when(enabled, |d| d.cursor_pointer().hover(|s| s.bg(theme::c(p.button_hover))))
                        .on_click(cx.listener(move |this, _: &gpui::ClickEvent, _window, cx| {
                            if let Some(command) = command {
                                this.menu = None;
                                this.run_palette_item(
                                    PaletteItem::Command {
                                        label: String::new(),
                                        hint: String::new(),
                                        action: command,
                                    },
                                    cx,
                                );
                            }
                        }))
                        .child(div().text_color(theme::c(text_color)).child(entry.label))
                        .child(
                            div()
                                .text_color(theme::c(p.text_faint))
                                .text_size(px(11.))
                                .child(entry.hint),
                        ),
                );
            }
            bar = bar.child(panel);
        }
        bar
    }

    fn render_header(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let p = self.palette;
        let file_name = self
            .state
            .file_name
            .clone()
            .unwrap_or_else(|| "No capture open".into());
        let frame_count = self.state.total_frames();
        let subtitle = if self.state.loading_file {
            "Loading…".to_string()
        } else if self.state.file_path.is_some() {
            format!("{frame_count} frames · Default profile")
        } else {
            "Open a capture file to inspect packets".to_string()
        };

        div()
            .flex()
            .flex_row()
            .items_center()
            .h(px(HEADER_H))
            .flex_shrink_0()
            .px(px(12.))
            .gap(px(10.))
            .bg(theme::c(p.header_bg))
            .border_b_1()
            .border_color(theme::c(p.border))
            .child(
                div()
                    .flex()
                    .flex_col()
                    .flex_1()
                    .min_w(px(0.))
                    .child(
                        div()
                            .font_weight(FontWeight::SEMIBOLD)
                            .text_size(px(15.))
                            .whitespace_nowrap()
                            .text_ellipsis()
                            .child(SharedString::from(file_name)),
                    )
                    .child(
                        div()
                            .text_color(theme::c(p.text_muted))
                            .text_size(px(11.))
                            .whitespace_nowrap()
                            .text_ellipsis()
                            .child(SharedString::from(subtitle)),
                    ),
            )
            .child(disabled_capture_button("capture-start", "Start", p, cx))
            .child(disabled_capture_button("capture-stop", "Stop", p, cx))
            .child(disabled_capture_button("capture-options", "Options", p, cx))
            .child(
                div()
                    .text_color(theme::c(p.text_faint))
                    .text_size(px(10.))
                    .whitespace_nowrap()
                    .child("capture unavailable"),
            )
            .child(
                div()
                    .id("open-button")
                    .flex()
                    .flex_row()
                    .items_center()
                    .gap(px(6.))
                    .px(px(10.))
                    .py(px(5.))
                    .rounded(px(5.))
                    .bg(theme::c(p.button_bg))
                    .border_1()
                    .border_color(theme::c(p.border))
                    .cursor_pointer()
                    .hover(|s| s.bg(theme::c(p.button_hover)))
                    .on_click(cx.listener(|this, _: &gpui::ClickEvent, _window, cx| {
                        this.open_modal(Modal::OpenFile, cx);
                    }))
                    .child(icon_el("files", p.text_muted, 14.))
                    .child("Open capture"),
            )
    }

    fn render_filter_bar(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let p = self.palette;
        let (state_color, state_text) = match &self.state.filter_state {
            FilterState::Idle => (p.text_faint, "Ready".to_string()),
            FilterState::Valid => (p.green, "Valid filter".to_string()),
            FilterState::Warning(w) => (p.amber, format!("Warning: {w}")),
            FilterState::Invalid(m) => (p.red, format!("Invalid: {m}")),
        };
        let border_color = match &self.state.filter_state {
            FilterState::Invalid(_) => p.red,
            FilterState::Warning(_) => p.amber,
            _ => p.border,
        };
        let applied = if self.state.applied_filter.is_empty() {
            "All packets".to_string()
        } else {
            format!("Filter: {}", self.state.applied_filter)
        };

        let mut chips = div()
            .flex()
            .flex_row()
            .items_center()
            .gap(px(4.))
            .h(px(24.))
            .child(
                div()
                    .text_color(theme::c(p.text_faint))
                    .text_size(px(10.))
                    .mr(px(4.))
                    .child("Saved filters"),
            );
        for (label, filter) in QUICK_FILTERS {
            let active = self.state.applied_filter == filter;
            chips = chips.child(
                div()
                    .id(SharedString::from(format!("quick-filter-{label}")))
                    .px(px(7.))
                    .py(px(2.))
                    .rounded(px(4.))
                    .text_size(px(11.))
                    .cursor_pointer()
                    .bg(theme::c(if active { p.accent_bg } else { p.button_bg }))
                    .text_color(theme::c(if active { p.accent_text } else { p.text_muted }))
                    .border_1()
                    .border_color(theme::c(if active { p.accent } else { p.border_soft }))
                    .hover(|s| s.bg(theme::c(p.button_hover)))
                    .on_click(cx.listener(move |this, _: &gpui::ClickEvent, _window, cx| {
                        if filter.is_empty() {
                            this.clear_filter(cx);
                        } else {
                            this.apply_filter_text(filter.to_string(), cx);
                        }
                    }))
                    .child(label),
            );
        }
        chips = chips
            .child(div().flex_1())
            .child(
                div()
                    .flex()
                    .flex_row()
                    .items_center()
                    .gap(px(4.))
                    .text_color(theme::c(p.green))
                    .text_size(px(11.))
                    .child("● Normal"),
            )
            .child(
                div()
                    .flex()
                    .flex_row()
                    .items_center()
                    .gap(px(4.))
                    .text_color(theme::c(p.red))
                    .text_size(px(11.))
                    .child("● Anomaly"),
            );

        div()
            .flex()
            .flex_col()
            .h(px(FILTER_H))
            .flex_shrink_0()
            .px(px(12.))
            .py(px(5.))
            .gap(px(4.))
            .bg(theme::c(p.panel))
            .border_b_1()
            .border_color(theme::c(p.border))
            .child(
                div()
                    .flex()
                    .flex_row()
                    .items_center()
                    .gap(px(8.))
                    .h(px(28.))
                    .child(icon_el("search", p.text_muted, 14.))
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .flex_1()
                            .min_w(px(0.))
                            .h(px(28.))
                            .px(px(8.))
                            .rounded(px(5.))
                            .bg(theme::c(p.input_bg))
                            .border_1()
                            .border_color(theme::c(border_color))
                            .child(self.filter_input.clone()),
                    )
                    .child(
                        div()
                            .id("apply-filter")
                            .px(px(10.))
                            .py(px(4.))
                            .rounded(px(5.))
                            .bg(theme::c(p.accent_bg))
                            .text_color(theme::c(p.accent_text))
                            .cursor_pointer()
                            .hover(|s| s.bg(theme::c(p.button_hover)))
                            .on_click(cx.listener(|this, _: &gpui::ClickEvent, _window, cx| {
                                let text = this.filter_input.read(cx).content().to_string();
                                this.apply_filter_text(text, cx);
                            }))
                            .child("Apply"),
                    )
                    .child(
                        div()
                            .id("clear-filter")
                            .px(px(10.))
                            .py(px(4.))
                            .rounded(px(5.))
                            .bg(theme::c(p.button_bg))
                            .border_1()
                            .border_color(theme::c(p.border))
                            .cursor_pointer()
                            .hover(|s| s.bg(theme::c(p.button_hover)))
                            .on_click(cx.listener(|this, _: &gpui::ClickEvent, _window, cx| {
                                this.clear_filter(cx);
                            }))
                            .child("Clear"),
                    )
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .items_end()
                            .max_w(px(300.))
                            .child(
                                div()
                                    .text_color(theme::c(state_color))
                                    .text_size(px(11.))
                                    .whitespace_nowrap()
                                    .text_ellipsis()
                                    .child(SharedString::from(state_text)),
                            )
                            .child(
                                div()
                                    .text_color(theme::c(p.text_faint))
                                    .text_size(px(10.))
                                    .whitespace_nowrap()
                                    .text_ellipsis()
                                    .child(SharedString::from(applied)),
                            ),
                    ),
            )
            .child(chips)
    }

    pub(crate) fn render_sidebar(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let p = self.palette;
        let theme_icon = match self.state.theme {
            Theme::Dark => "sun",
            Theme::Light => "moon",
        };
        let logo_data = self.logo.clone();
        let mut col = div()
            .flex()
            .flex_col()
            .w(px(SIDEBAR_W))
            .flex_shrink_0()
            .h_full()
            .px(px(8.))
            .pt(px(8.))
            .pb(px(8.))
            .gap(px(2.))
            .bg(theme::c(p.sidebar))
            .border_r_1()
            .border_color(theme::c(p.border))
            .child(
                div()
                    .flex()
                    .flex_row()
                    .items_center()
                    .gap(px(8.))
                    .px(px(4.))
                    .h(px(36.))
                    .child(
                        svg()
                            .data(&logo_data)
                            .text_color(theme::c(p.accent))
                            .w(px(24.))
                            .h(px(24.))
                            .flex_shrink_0(),
                    )
                    .child(
                        div()
                            .font_weight(FontWeight::SEMIBOLD)
                            .text_size(px(15.))
                            .child("DeepSea"),
                    ),
            )
            .child(
                div()
                    .id("quick-command")
                    .flex()
                    .flex_row()
                    .items_center()
                    .gap(px(6.))
                    .h(px(30.))
                    .px(px(8.))
                    .mb(px(10.))
                    .rounded(px(6.))
                    .bg(theme::c(p.input_bg))
                    .border_1()
                    .border_color(theme::c(p.border))
                    .cursor_pointer()
                    .hover(|s| s.bg(theme::c(p.button_hover)))
                    .on_click(cx.listener(|this, _: &gpui::ClickEvent, _window, cx| {
                        this.open_modal(Modal::CommandPalette, cx);
                    }))
                    .child(icon_el("search", p.text_muted, 13.))
                    .child(
                        div()
                            .flex_1()
                            .text_color(theme::c(p.text_muted))
                            .text_size(px(11.))
                            .child("Quick command"),
                    )
                    .child(
                        div()
                            .text_color(theme::c(p.text_faint))
                            .text_size(px(10.))
                            .child("Ctrl+Shift+K"),
                    ),
            )
            .child(section_label("WORKSPACE", &p));
        for view in View::sidebar() {
            if *view == View::Preferences {
                continue;
            }
            let active = self.state.view == *view;
            let kind = match view {
                View::Packets => "packets",
                View::StartCapture => "capture",
                View::Files => "files",
                View::Analyze => "analyze",
                View::Statistics => "statistics",
                View::Conversations => "conversations",
                View::ExpertInfo => "expert",
                View::Telephony => "telephony",
                View::Wireless => "wireless",
                View::Tools => "tools",
                View::Preferences => "preferences",
                View::FollowStream => "follow",
                View::IoGraph => "statistics",
                View::Filters => "search",
            };
            let icon_color = if active { p.accent } else { p.text_muted };
            col = col.child(
                div()
                    .id(SharedString::from(format!("nav-{}", view.label())))
                    .flex()
                    .flex_row()
                    .items_center()
                    .gap(px(8.))
                    .px(px(8.))
                    .py(px(6.))
                    .rounded(px(5.))
                    .cursor_pointer()
                    .text_color(theme::c(if active { p.accent } else { p.text }))
                    .when(active, |d| d.bg(theme::c(p.accent_bg)))
                    .hover(|s| s.bg(theme::c(p.button_hover)))
                    .on_click(cx.listener(move |this, _: &gpui::ClickEvent, _window, cx| {
                        this.state.view = *view;
                        this.menu = None;
                        this.on_view_entered(*view, cx);
                    }))
                    .child(icon_el(kind, icon_color, 15.))
                    .child(div().text_size(px(12.)).child(view.label())),
            );
        }
        col = col
            .child(div().h(px(10.)))
            .child(section_label("INTERFACES", &p))
            .child(
                div()
                    .flex()
                    .flex_row()
                    .items_center()
                    .gap(px(8.))
                    .px(px(8.))
                    .py(px(6.))
                    .text_color(theme::c(p.text_faint))
                    .text_size(px(11.))
                    .child(icon_el("wireless", p.text_faint, 15.))
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .min_w(px(0.))
                            .child("No capture interfaces")
                            .child(
                                div()
                                    .text_size(px(10.))
                                    .child("Capture backend not implemented"),
                            ),
                    ),
            )
            .child(div().flex_1())
            .child(
                div()
                    .flex()
                    .flex_row()
                    .items_center()
                    .gap(px(2.))
                    .child(
                        div()
                            .id("nav-preferences-bottom")
                            .flex()
                            .flex_row()
                            .items_center()
                            .gap(px(8.))
                            .flex_1()
                            .px(px(8.))
                            .py(px(6.))
                            .rounded(px(5.))
                            .cursor_pointer()
                            .text_color(theme::c(if self.state.view == View::Preferences {
                                p.accent
                            } else {
                                p.text
                            }))
                            .when(self.state.view == View::Preferences, |d| {
                                d.bg(theme::c(p.accent_bg))
                            })
                            .hover(|s| s.bg(theme::c(p.button_hover)))
                            .on_click(cx.listener(|this, _: &gpui::ClickEvent, _window, cx| {
                                this.state.view = View::Preferences;
                                this.menu = None;
                                this.on_view_entered(View::Preferences, cx);
                            }))
                            .child(icon_el(
                                "preferences",
                                if self.state.view == View::Preferences {
                                    p.accent
                                } else {
                                    p.text_muted
                                },
                                15.,
                            ))
                            .child(div().text_size(px(12.)).child("Preferences")),
                    )
                    .child(
                        div()
                            .id("sidebar-theme-toggle")
                            .flex()
                            .items_center()
                            .justify_center()
                            .w(px(26.))
                            .h(px(26.))
                            .rounded(px(5.))
                            .cursor_pointer()
                            .hover(|s| s.bg(theme::c(p.button_hover)))
                            .on_click(cx.listener(|this, _: &gpui::ClickEvent, _window, cx| {
                                this.toggle_theme(cx);
                            }))
                            .child(icon_el(theme_icon, p.text_muted, 14.)),
                    ),
            );
        col
    }

    fn render_status_bar(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let p = self.palette;
        let total = self.state.total_frames();
        let page = &self.state.page;
        let filtered = !self.state.applied_filter.is_empty();
        let page_no = if page.limit == 0 { 1 } else { page.offset / page.limit + 1 };
        let pages = if page.limit == 0 { 1 } else { (total as usize + page.limit - 1) / page.limit.max(1) };
        let range = format!(
            "{}–{}",
            if page.rows.is_empty() { 0 } else { page.offset + 1 },
            page.offset + page.rows.len()
        );
        let page_label = if filtered && !page.has_more {
            format!("Matches {range} of {} ({total} in capture)", page.offset + page.rows.len())
        } else if filtered {
            format!("Matches {range} ({total} in capture)")
        } else {
            format!("Page {page_no}/{pages} ({range})")
        };
        let selected = self
            .state
            .selection
            .frame
            .map(|f| format!("Frame {f}"))
            .unwrap_or_else(|| "No frame selected".into());
        let error = self
            .state
            .error
            .as_ref()
            .map(|e| e.to_string())
            .or_else(|| self.toast.as_ref().filter(|(m, _)| !m.is_empty()).map(|(m, _)| m.clone()));
        let is_error = self.state.error.is_some()
            || self.toast.as_ref().map(|(_, e)| *e).unwrap_or(false);
        let message = error.unwrap_or_else(|| self.state.status_message.clone());

        div()
            .flex()
            .flex_row()
            .items_center()
            .h(px(STATUS_H))
            .flex_shrink_0()
            .px(px(10.))
            .gap(px(12.))
            .bg(theme::c(p.header_bg))
            .border_t_1()
            .border_color(theme::c(p.border))
            .text_size(px(11.))
            .text_color(theme::c(p.text_muted))
            .child(SharedString::from(format!("{total} frames")))
            .child(SharedString::from(page_label))
            .child(SharedString::from(selected))
            .child(
                div()
                    .flex_1()
                    .min_w(px(0.))
                    .whitespace_nowrap()
                    .text_ellipsis()
                    .text_color(theme::c(if is_error { p.red } else { p.text_muted }))
                    .child(SharedString::from(message)),
            )
            .child(
                div()
                    .id("status-command-hint")
                    .cursor_pointer()
                    .on_click(cx.listener(|this, _: &gpui::ClickEvent, _window, cx| {
                        this.open_modal(Modal::CommandPalette, cx);
                    }))
                    .child("Ctrl+Shift+K commands"),
            )
    }
}

pub(crate) fn modal_card(
    p: &theme::Palette,
    width: f32,
    title: &'static str,
    body: impl IntoElement,
    footer: impl IntoElement,
) -> impl IntoElement {
    div()
        .flex()
        .flex_col()
        .w(px(width))
        .max_h(px(520.))
        .rounded(px(8.))
        .bg(theme::c(p.panel))
        .border_1()
        .border_color(theme::c(p.border))
        .shadow_lg()
        .occlude()
        .on_mouse_down(gpui::MouseButton::Left, |_, _, cx| cx.stop_propagation())
        .child(
            div()
                .flex()
                .items_center()
                .justify_between()
                .px(px(14.))
                .py(px(10.))
                .border_b_1()
                .border_color(theme::c(p.border))
                .child(div().font_weight(FontWeight::SEMIBOLD).child(title)),
        )
        .child(div().flex().flex_col().flex_1().min_h(px(0.)).p(px(14.)).gap(px(10.)).child(body))
        .child(
            div()
                .px(px(14.))
                .py(px(8.))
                .border_t_1()
                .border_color(theme::c(p.border))
                .text_size(px(11.))
                .text_color(theme::c(p.text_faint))
                .child(footer),
        )
}

pub(crate) fn overlay(child: impl IntoElement) -> impl IntoElement {
    div()
        .absolute()
        .top(px(0.))
        .left(px(0.))
        .w_full()
        .h_full()
        .flex()
        .items_center()
        .justify_center()
        .bg(gpui::rgba(0x00000080))
        .occlude()
        .child(child)
}

pub(crate) fn input_box(
    p: &theme::Palette,
    input: Entity<TextInput>,
    height: f32,
) -> impl IntoElement {
    div()
        .flex()
        .items_center()
        .h(px(height))
        .px(px(8.))
        .rounded(px(5.))
        .bg(theme::c(p.input_bg))
        .border_1()
        .border_color(theme::c(p.border))
        .child(input)
}

fn disabled_capture_button(
    id: &'static str,
    label: &'static str,
    p: theme::Palette,
    cx: &mut Context<DeepSeaApp>,
) -> impl IntoElement {
    div()
        .id(id)
        .px(px(10.))
        .py(px(5.))
        .rounded(px(5.))
        .bg(theme::c(p.button_bg))
        .text_color(theme::c(p.text_faint))
        .border_1()
        .border_color(theme::c(p.border_soft))
        .cursor_pointer()
        .on_click(cx.listener(move |this, _: &gpui::ClickEvent, _window, cx| {
            let message = "Live capture is unavailable: the dumpcap capture backend is not implemented in this GPUI preview";
            this.state.status_message = message.into();
            this.set_toast(message, false);
            cx.notify();
        }))
        .child(label)
}

pub(crate) fn button(
    p: &theme::Palette,
    id: &'static str,
    label: &'static str,
    primary: bool,
    cx: &mut Context<DeepSeaApp>,
    on_click: impl Fn(&mut DeepSeaApp, &mut Context<DeepSeaApp>) + 'static,
) -> impl IntoElement {
    let (bg, fg) = if primary {
        (p.accent, p.overlay)
    } else {
        (p.button_bg, p.text)
    };
    div()
        .id(id)
        .px(px(12.))
        .py(px(5.))
        .rounded(px(5.))
        .bg(theme::c(bg))
        .text_color(theme::c(fg))
        .border_1()
        .border_color(theme::c(if primary { p.accent } else { p.border }))
        .cursor_pointer()
        .hover(|s| s.opacity(0.9))
        .on_click(cx.listener(move |this, _: &gpui::ClickEvent, _window, cx| on_click(this, cx)))
        .child(label)
}

impl DeepSeaApp {
    pub(crate) fn render_modal(&self, cx: &mut Context<Self>) -> Option<impl IntoElement> {
        let modal = self.modal?;
        let p = self.palette;
        let content: gpui::AnyElement = match modal {
            Modal::OpenFile => {
                let mut recent = div().flex().flex_col().gap(px(4.));
                if self.state.recent_files.is_empty() {
                    recent = recent.child(
                        div()
                            .text_color(theme::c(p.text_faint))
                            .child("No recent captures yet."),
                    );
                }
                for (i, path) in self.state.recent_files.iter().enumerate() {
                    let path_owned = path.clone();
                    recent = recent.child(
                        div()
                            .id(SharedString::from(format!("recent-{i}")))
                            .px(px(8.))
                            .py(px(5.))
                            .rounded(px(4.))
                            .cursor_pointer()
                            .hover(|s| s.bg(theme::c(p.button_hover)))
                            .text_color(theme::c(p.accent_text))
                            .whitespace_nowrap()
                            .text_ellipsis()
                            .on_click(cx.listener(move |this, _: &gpui::ClickEvent, _window, cx| {
                                this.submit_open(path_owned.clone(), cx);
                            }))
                            .child(SharedString::from(path.clone())),
                    );
                }
                let body = div()
                    .flex()
                    .flex_col()
                    .gap(px(8.))
                    .child(
                        div()
                            .text_color(theme::c(p.text_muted))
                            .child("Enter the path to a capture file (.pcap, .pcapng, …):"),
                    )
                    .child(input_box(&p, self.open_input.clone(), 30.))
                    .child(
                        div()
                            .text_color(theme::c(p.text_faint))
                            .text_size(px(11.))
                            .child("Enter opens · Esc cancels"),
                    )
                    .child(div().font_weight(FontWeight::SEMIBOLD).child("Recent files"))
                    .child(recent);
                let footer = div()
                    .flex()
                    .flex_row()
                    .items_center()
                    .justify_end()
                    .gap(px(8.))
                    .child(button(&p, "open-cancel", "Cancel", false, cx, |this, cx| {
                        this.close_modal(cx);
                    }))
                    .child(button(&p, "open-confirm", "Open", true, cx, |this, cx| {
                        let text = this.open_input.read(cx).content().to_string();
                        this.submit_open(text, cx);
                    }));
                modal_card(&p, 560., "Open capture file", body, footer).into_any_element()
            }
            Modal::GoToFrame => {
                let total = self.state.total_frames();
                let body = div()
                    .flex()
                    .flex_col()
                    .gap(px(8.))
                    .child(
                        div()
                            .text_color(theme::c(p.text_muted))
                            .child(SharedString::from(format!("Go to frame (1–{total}):"))),
                    )
                    .child(input_box(&p, self.goto_input.clone(), 30.))
                    .child(
                        div()
                            .text_color(theme::c(p.text_faint))
                            .text_size(px(11.))
                            .child("Enter jumps to the frame · Esc cancels"),
                    );
                let footer = div()
                    .flex()
                    .flex_row()
                    .justify_end()
                    .gap(px(8.))
                    .child(button(&p, "goto-cancel", "Cancel", false, cx, |this, cx| {
                        this.close_modal(cx);
                    }))
                    .child(button(&p, "goto-confirm", "Go", true, cx, |this, cx| {
                        let text = this.goto_input.read(cx).content().to_string();
                        this.submit_goto(text, cx);
                    }));
                modal_card(&p, 360., "Go to frame", body, footer).into_any_element()
            }
            Modal::CommandPalette => {
                let items = palette_items(&self.command_input, &self.completion, cx);
                let mut list = div()
                    .id("palette-list")
                    .flex()
                    .flex_col()
                    .flex_1()
                    .min_h(px(0.))
                    .max_h(px(320.))
                    .overflow_y_scroll()
                    .gap(px(1.));
                if items.is_empty() {
                    list = list.child(
                        div()
                            .text_color(theme::c(p.text_faint))
                            .px(px(8.))
                            .py(px(6.))
                            .child("No matching commands or fields"),
                    );
                }
                for (i, item) in items.iter().enumerate() {
                    let selected = i == self.palette_index;
                    let (label, hint, kind) = match item {
                        PaletteItem::Command { label, hint, .. } => {
                            (label.clone(), hint.clone(), "Command")
                        }
                        PaletteItem::Field(name) => (name.clone(), "Field".into(), "Filter field"),
                    };
                    let item_cloned = item.clone();
                    list = list.child(
                        div()
                            .id(SharedString::from(format!("palette-{i}")))
                            .flex()
                            .flex_row()
                            .items_center()
                            .justify_between()
                            .px(px(8.))
                            .py(px(5.))
                            .rounded(px(4.))
                            .cursor_pointer()
                            .when(selected, |d| d.bg(theme::c(p.accent_bg)))
                            .hover(|s| s.bg(theme::c(p.button_hover)))
                            .on_click(cx.listener(move |this, _: &gpui::ClickEvent, _window, cx| {
                                this.run_palette_item(item_cloned.clone(), cx);
                            }))
                            .child(
                                div()
                                    .flex()
                                    .flex_row()
                                    .items_center()
                                    .gap(px(8.))
                                    .child(
                                        div()
                                            .text_size(px(10.))
                                            .text_color(theme::c(p.text_faint))
                                            .w(px(72.))
                                            .child(kind),
                                    )
                                    .child(SharedString::from(label)),
                            )
                            .child(
                                div()
                                    .text_size(px(11.))
                                    .text_color(theme::c(p.text_faint))
                                    .child(SharedString::from(hint)),
                            ),
                    );
                }
                let body = div()
                    .flex()
                    .flex_col()
                    .gap(px(8.))
                    .child(input_box(&p, self.command_input.clone(), 30.))
                    .child(list);
                let footer = div().child("↑↓ select · Enter run · Esc close · Ctrl+Shift+K");
                modal_card(&p, 560., "Command palette", body, footer).into_any_element()
            }
            Modal::About => {
                let version = self
                    .info
                    .as_ref()
                    .map(|i| i.version.clone())
                    .filter(|v| !v.is_empty())
                    .unwrap_or_else(|| "engine not connected".into());
                let body = div()
                    .flex()
                    .flex_col()
                    .gap(px(8.))
                    .child(
                        div()
                            .font_weight(FontWeight::SEMIBOLD)
                            .text_size(px(14.))
                            .child("DeepSea"),
                    )
                    .child("Native Rust + GPUI frontend for the Wireshark 5.0.1 engine (sharkd over stdio).")
                    .child(SharedString::from(format!("Engine: {version}")))
                    .child("Licensed GPL-2.0-or-later; GPUI under Apache-2.0.")
                    .child(
                        div()
                            .mt(px(4.))
                            .text_color(theme::c(p.text_muted))
                            .child("Shortcuts"),
                    )
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .gap(px(3.))
                            .text_size(px(11.))
                            .text_color(theme::c(p.text_muted))
                            .child("Ctrl+O  Open capture")
                            .child("Ctrl+F  Focus display filter")
                            .child("Ctrl+Shift+F  Clear display filter")
                            .child("Ctrl+G  Go to frame")
                            .child("Ctrl+Shift+K  Command palette")
                            .child("Ctrl+K  Capture options (reserved)")
                            .child("Ctrl+T  Toggle theme")
                            .child("↑ / ↓  Previous / next frame")
                            .child("PgUp / PgDn  Previous / next page")
                            .child("Ctrl+Q  Quit"),
                    );
                let footer = div()
                    .flex()
                    .flex_row()
                    .justify_end()
                    .child(button(&p, "about-close", "Close", true, cx, |this, cx| {
                        this.close_modal(cx);
                    }));
                modal_card(&p, 480., "About DeepSea", body, footer).into_any_element()
            }
        };
        Some(overlay(content))
    }
}
