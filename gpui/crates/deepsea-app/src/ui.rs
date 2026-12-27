//! Application shell: menu bar, session header, display-filter bar, sidebar,
//! status bar and modal dialogs. Packet/tree/bytes panes live in `panes.rs`.

use gpui::{
    App, Context, Entity, Focusable, FontWeight, IntoElement, SharedString, Window, WindowControlArea,
    div, prelude::*, px, svg,
};
use deepsea_core::{FilterState, Theme, View};

use crate::filter_util;
use crate::preferences::{Density, Layout, Mode};
use crate::{CommandId, DeepSeaApp, FocusTarget, Modal, PaletteItem};
use crate::text_input::TextInput;
use crate::theme;

const TITLEBAR_H: f32 = 34.;
const TOOLBAR_H: f32 = 44.;
const EXTENDED_FILTER_H: f32 = 36.;
const TOOLBAR_BORDER_H: f32 = 1.;
const FOCUS_TOOLBAR_H: f32 = 40.;
const COMPACT_FILTER_BUTTON_W: f32 = 28.;
const COMPACT_FILTER_ICON: f32 = 15.;
const TOOLBAR_MENU_TOP: f32 = TITLEBAR_H + 40.;
const TOOLBAR_MENU_RIGHT: f32 = 10.;
const TOOLBAR_MENU_WIDTH: f32 = 280.;
const TOOLBAR_MENU_PAD: f32 = 4.;
const TOOLBAR_MENU_GAP: f32 = 2.;
const TOOLBAR_MENU_HEADER_H: f32 = 30.;
const TOOLBAR_MENU_ROW_H: f32 = 26.;
const SIDEBAR_W: f32 = 202.;
const RAIL_W: f32 = 48.;
const STATUS_H: f32 = 24.;

/// Height of the shell chrome above the main content area for a mode/toolbar.
pub(crate) fn shell_chrome_height(mode: Mode, extended_toolbar: bool) -> f32 {
    let toolbar = match mode {
        Mode::Focus => FOCUS_TOOLBAR_H,
        Mode::Compact if extended_toolbar => TOOLBAR_H + EXTENDED_FILTER_H + TOOLBAR_BORDER_H,
        Mode::Compact => TOOLBAR_H + TOOLBAR_BORDER_H,
    };
    TITLEBAR_H + toolbar + STATUS_H
}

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
        cmd("Command palette…", "Ctrl+Shift+K", CommandId::CommandPalette),
        cmd("Focus display filter", "Ctrl+F", CommandId::ApplyFilter),
        cmd("Clear display filter", "Ctrl+Shift+F", CommandId::ClearFilter),
        cmd("Toggle light/dark theme", "Ctrl+T", CommandId::ToggleTheme),
        cmd("Simple mode", "", CommandId::SetMode(Mode::Compact)),
        cmd("Extended Toolbar", "", CommandId::ToggleExtendedToolbar),
        cmd("Show extra columns", "", CommandId::SetExtraColumns(true)),
        cmd("Hide extra columns", "", CommandId::SetExtraColumns(false)),
        cmd("Focus mode", "", CommandId::SetMode(Mode::Focus)),
        cmd("Density: compact", "", CommandId::SetDensity(Density::Compact)),
        cmd("Density: standard", "", CommandId::SetDensity(Density::Standard)),
        cmd("Density: comfortable", "", CommandId::SetDensity(Density::Comfortable)),
        cmd("Layout A (three panes)", "", CommandId::SetLayout(Layout::A)),
        cmd("Layout B (stacked)", "", CommandId::SetLayout(Layout::B)),
        cmd("Layout C (side detail)", "", CommandId::SetLayout(Layout::C)),
        cmd("Layout D (tab drawer)", "", CommandId::SetLayout(Layout::D)),
        cmd("Next frame", "↓", CommandId::NextFrame),
        cmd("Previous frame", "↑", CommandId::PrevFrame),
        cmd("First frame", "Home", CommandId::FirstFrame),
        cmd("Last frame", "End", CommandId::LastFrame),
        cmd("Expand all protocol details", "", CommandId::ExpandAll),
        cmd("Collapse all protocol details", "", CommandId::CollapseAll),
        cmd("Follow first stream of selected frame", "", CommandId::FollowFirst),
        cmd("Add packet comment to selected frame…", "", CommandId::PacketComment),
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
    checked: bool,
}

fn menu_spec(name: &'static str, extended_toolbar: bool) -> Vec<MenuEntry> {
    let e = |label, hint, command| MenuEntry { label, hint, command, checked: false };
    match name {
        "File" => vec![
            e("Open capture…", "Ctrl+O", Some(CommandId::OpenFile)),
            e("Capture files", "", Some(CommandId::View(View::Files))),
            e("Quit", "Ctrl+Q", Some(CommandId::Quit)),
        ],
        "Edit" => vec![
            e("Focus display filter", "Ctrl+F", Some(CommandId::ApplyFilter)),
            e("Clear display filter", "Ctrl+Shift+F", Some(CommandId::ClearFilter)),
            e("Command palette…", "Ctrl+Shift+K", Some(CommandId::CommandPalette)),
            e("Add packet comment…", "", Some(CommandId::PacketComment)),
        ],
        "View" => vec![
            e("Packets", "", Some(CommandId::View(View::Packets))),
            e("Toggle theme", "Ctrl+T", Some(CommandId::ToggleTheme)),
            e("Simple mode", "", Some(CommandId::SetMode(Mode::Compact))),
            MenuEntry {
                label: "Extended Toolbar",
                hint: "",
                command: Some(CommandId::ToggleExtendedToolbar),
                checked: extended_toolbar,
            },
            e("Focus mode", "", Some(CommandId::SetMode(Mode::Focus))),
            e("Density: compact", "", Some(CommandId::SetDensity(Density::Compact))),
            e("Density: standard", "", Some(CommandId::SetDensity(Density::Standard))),
            e("Density: comfortable", "", Some(CommandId::SetDensity(Density::Comfortable))),
            e("Layout A (three panes)", "", Some(CommandId::SetLayout(Layout::A))),
            e("Layout B (stacked)", "", Some(CommandId::SetLayout(Layout::B))),
            e("Layout C (side detail)", "", Some(CommandId::SetLayout(Layout::C))),
            e("Layout D (tab drawer)", "", Some(CommandId::SetLayout(Layout::D))),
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

#[derive(Clone, Copy, Debug)]
enum ToolbarMenuAction {
    Command(CommandId),
    FilterHistory,
}

#[derive(Clone, Copy, Debug)]
struct ToolbarMenuEntry {
    label: &'static str,
    hint: &'static str,
    action: ToolbarMenuAction,
    checked: bool,
}

fn toolbar_menu_spec(extended_toolbar: bool) -> Vec<ToolbarMenuEntry> {
    vec![
        ToolbarMenuEntry {
            label: "Extended Toolbar",
            hint: "",
            action: ToolbarMenuAction::Command(CommandId::ToggleExtendedToolbar),
            checked: extended_toolbar,
        },
        ToolbarMenuEntry {
            label: "History / saved filters",
            hint: "",
            action: ToolbarMenuAction::FilterHistory,
            checked: false,
        },
        ToolbarMenuEntry {
            label: "Preferences",
            hint: "",
            action: ToolbarMenuAction::Command(CommandId::View(View::Preferences)),
            checked: false,
        },
    ]
}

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

/// Windows-only custom window buttons. The OS handles the non-client clicks:
/// `WindowControlArea` maps each button to HTMINBUTTON/HTMAXBUTTON/HTCLOSE
/// (and Drag to HTCAPTION), so we must not consume the mouse press here.
fn render_window_controls(p: &theme::Palette) -> impl IntoElement {
    let base = |id: &'static str, area: WindowControlArea, icon: &'static str, color: u32| {
        div()
            .id(id)
            .flex()
            .items_center()
            .justify_center()
            .w(px(46.))
            .h(px(TITLEBAR_H))
            .flex_shrink_0()
            .cursor_pointer()
            .window_control_area(area)
            .hover(|s| s.bg(theme::c(p.button_hover)))
            .child(icon_el(icon, color, 13.))
    };
    div()
        .id("window-controls")
        .flex()
        .flex_row()
        .items_center()
        .h_full()
        .flex_shrink_0()
        .child(base("win-min", WindowControlArea::Min, "minimize", p.text_muted))
        .child(base("win-max", WindowControlArea::Max, "maximize", p.text_muted))
        .child(
            base("win-close", WindowControlArea::Close, "close", p.text_muted)
                .hover(|s| s.bg(gpui::rgb(0xc42b2b))),
        )
}

fn menu_entries(
    name: &'static str,
    entries: Vec<MenuEntry>,
    p: theme::Palette,
    cx: &mut Context<DeepSeaApp>,
) -> Vec<gpui::AnyElement> {
    let mut out = Vec::with_capacity(entries.len());
    for entry in entries {
        let command = entry.command;
        let enabled = command.is_some();
        let text_color = if enabled { p.text } else { p.text_faint };
        out.push(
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
                        this.overflow_open = false;
                        this.toolbar_menu_open = false;
                        this.run_palette_item(
                            PaletteItem::Command {
                                label: String::new(),
                                hint: String::new(),
                                action: command,
                            },
                            cx,
                        );
                        cx.stop_propagation();
                    }
                }))
                .child(
                    div()
                        .flex()
                        .flex_row()
                        .items_center()
                        .gap(px(6.))
                        .child(
                            div()
                                .w(px(10.))
                                .text_color(theme::c(p.accent))
                                .child(if entry.checked { "✓" } else { "" }),
                        )
                        .child(div().text_color(theme::c(text_color)).child(entry.label)),
                )
                .child(
                    div()
                        .text_color(theme::c(p.text_faint))
                        .text_size(px(11.))
                        .child(entry.hint),
                )
                .into_any_element(),
        );
    }
    out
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
            let comment = self.comment_input.clone();
            let command = self.command_input.clone();
            let root = self.focus_handle.clone();
            cx.defer_in(window, move |_app, window, cx| {
                let handle = match target {
                    FocusTarget::FilterInput => filter.read(cx).focus_handle(cx),
                    FocusTarget::OpenInput => open.read(cx).focus_handle(cx),
                    FocusTarget::GotoInput => goto.read(cx).focus_handle(cx),
                    FocusTarget::CommentInput => comment.read(cx).focus_handle(cx),
                    FocusTarget::CommandInput => command.read(cx).focus_handle(cx),
                    FocusTarget::Root => root.clone(),
                };
                window.focus(&handle, cx);
            });
        }

        let p = self.palette;
        let mode = self.prefs.mode;
        let titlebar = self.render_titlebar(cx);
        let filter_bar = if mode == Mode::Focus {
            Some(self.render_focus_toolbar(cx).into_any_element())
        } else {
            None
        };
        let viewport = window.viewport_size();
        let body = self.render_body(viewport, cx);
        let status = self.render_status_bar(cx);
        let modal = self.render_modal(cx);
        let menu_overlay = self.render_menu_overlay(cx);
        let toolbar_menu_overlay = self.render_toolbar_menu_overlay(cx);
        let sidebar = match self.prefs.effective_sidebar() {
            crate::preferences::SidebarMode::Icons => Some(self.render_icon_rail(cx).into_any_element()),
            crate::preferences::SidebarMode::Expanded => Some(self.render_sidebar(cx).into_any_element()),
            crate::preferences::SidebarMode::Hidden => None,
        };
        let toolbar = if mode == Mode::Focus {
            None
        } else if self.prefs.extended_toolbar {
            Some(self.render_extended_toolbar(cx).into_any_element())
        } else {
            Some(self.render_simple_toolbar(cx).into_any_element())
        };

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
            .on_key_down(cx.listener(Self::on_root_key_down))
            .on_modifiers_changed(cx.listener(Self::on_root_modifiers_changed))
            .on_mouse_down(
                gpui::MouseButton::Left,
                cx.listener(|this, _: &gpui::MouseDownEvent, _window, cx| {
                    if this.menu.is_some()
                        || this.overflow_open
                        || this.toolbar_menu_open
                        || this.filter_history_open
                    {
                        this.dismiss_popovers(cx);
                    }
                }),
            )
            .child(titlebar)
            .child(
                div()
                    .flex()
                    .flex_row()
                    .flex_1()
                    .min_h(px(0.))
                    .w_full()
                    .children(sidebar)
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .flex_1()
                            .min_w(px(0.))
                            .min_h(px(0.))
                            .children(toolbar)
                            .children(filter_bar)
                            .child(body),
                    ),
            )
            .child(status)
            .children(menu_overlay)
            .children(toolbar_menu_overlay)
            .children(modal)
    }

    fn render_titlebar(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let p = self.palette;
        let mode = self.prefs.mode;
        let logo_data = self.logo.clone();
        let file_name = self
            .state
            .file_name
            .clone()
            .unwrap_or_else(|| "No capture open".into());
        let windows = cfg!(target_os = "windows");

        let mut bar = div()
            .id("titlebar")
            .flex()
            .flex_row()
            .items_center()
            .h(px(TITLEBAR_H))
            .flex_shrink_0()
            .w_full()
            .bg(theme::c(p.header_bg))
            .border_b_1()
            .border_color(theme::c(p.border))
            .text_size(px(12.))
            .child(
                div()
                    .flex()
                    .flex_row()
                    .items_center()
                    .gap(px(8.))
                    .h_full()
                    .px(px(10.))
                    .flex_shrink_0()
                    .when(windows, |d| d.window_control_area(WindowControlArea::Drag))
                    .child(
                        svg()
                            .data(&logo_data)
                            .text_color(theme::c(p.accent))
                            .w(px(20.))
                            .h(px(20.))
                            .flex_shrink_0(),
                    )
                    .child(
                        div()
                            .font_weight(FontWeight::SEMIBOLD)
                            .text_size(px(13.))
                            .child("DeepSea"),
                    ),
            );

        match mode {
            Mode::Compact | Mode::Focus => {
                let active = self.overflow_open;
                bar = bar.child(
                    div()
                        .id("menu-toggle")
                        .flex()
                        .items_center()
                        .justify_center()
                        .w(px(28.))
                        .h(px(26.))
                        .mx(px(4.))
                        .flex_shrink_0()
                        .rounded(px(4.))
                        .cursor_pointer()
                        .when(active, |d| d.bg(theme::c(p.accent_bg)))
                        .hover(|s| s.bg(theme::c(p.button_hover)))
                        .on_mouse_down(gpui::MouseButton::Left, |_, _, cx| {
                            cx.stop_propagation();
                        })
                        .on_click(cx.listener(|this, _: &gpui::ClickEvent, _window, cx| {
                            this.toggle_full_menu(cx);
                            cx.stop_propagation();
                        }))
                        .child(icon_el("menu", if active { p.accent } else { p.text_muted }, 15.)),
                );
            }
        }

        bar = bar.child(
            div()
                .flex()
                .flex_1()
                .min_w(px(16.))
                .h_full()
                .flex()
                .flex_row()
                .items_center()
                .justify_center()
                .px(px(10.))
                .when(windows, |d| d.window_control_area(WindowControlArea::Drag))
                .child(
                    div()
                        .text_size(px(11.))
                        .text_color(theme::c(p.text_muted))
                        .whitespace_nowrap()
                        .text_ellipsis()
                        .child(SharedString::from(file_name)),
                ),
        );

        if windows {
            bar = bar.child(render_window_controls(&p));
        }
        bar
    }

    fn render_menu_overlay(&self, cx: &mut Context<Self>) -> Option<gpui::AnyElement> {
        let p = self.palette;
        if !self.overflow_open {
            return None;
        }
        let mut panel = div()
            .id("all-menus")
            .absolute()
            .top(px(TITLEBAR_H))
            .left(px(8.))
            .w(px(320.))
            .max_h(px(480.))
            .overflow_y_scroll()
            .flex()
            .flex_col()
            .p(px(4.))
            .gap(px(1.))
            .rounded(px(6.))
            .bg(theme::c(p.panel))
            .border_1()
            .border_color(theme::c(p.border))
            .shadow_lg()
            .occlude()
            .on_mouse_down(gpui::MouseButton::Left, |_, _, cx| cx.stop_propagation());
        for name in MENUS {
            panel = panel.child(
                div()
                    .px(px(8.))
                    .pt(px(6.))
                    .pb(px(2.))
                    .text_size(px(10.))
                    .font_weight(FontWeight::SEMIBOLD)
                    .text_color(theme::c(p.text_faint))
                    .child(name),
            );
            panel = panel.children(menu_entries(name, menu_spec(name, self.prefs.extended_toolbar), p, cx));
        }
        Some(panel.into_any_element())
    }

    fn render_toolbar_menu_overlay(&self, cx: &mut Context<Self>) -> Option<gpui::AnyElement> {
        if !self.toolbar_menu_open {
            return None;
        }
        let p = self.palette;
        let mut panel = div()
            .id("toolbar-menu")
            .absolute()
            .top(px(TOOLBAR_MENU_TOP))
            .right(px(TOOLBAR_MENU_RIGHT))
            .w(px(TOOLBAR_MENU_WIDTH))
            .flex()
            .flex_col()
            .p(px(TOOLBAR_MENU_PAD))
            .gap(px(TOOLBAR_MENU_GAP))
            .rounded(px(6.))
            .bg(theme::c(p.panel))
            .border_1()
            .border_color(theme::c(p.border))
            .shadow_lg()
            .occlude()
            .on_mouse_down(gpui::MouseButton::Left, |_, _, cx| cx.stop_propagation())
            .child(
                div()
                    .h(px(TOOLBAR_MENU_HEADER_H))
                    .flex()
                    .items_center()
                    .px(px(6.))
                    .text_size(px(10.))
                    .font_weight(FontWeight::SEMIBOLD)
                    .text_color(theme::c(p.text_faint))
                    .child("Toolbar"),
            );
        for entry in toolbar_menu_spec(self.prefs.extended_toolbar) {
            let action = entry.action;
            let checked = entry.checked;
            panel = panel.child(
                div()
                    .id(SharedString::from(format!("toolbar-menu-item-{}", entry.label)))
                    .flex()
                    .flex_row()
                    .items_center()
                    .justify_between()
                    .h(px(TOOLBAR_MENU_ROW_H))
                    .px(px(8.))
                    .rounded(px(4.))
                    .cursor_pointer()
                    .hover(|s| s.bg(theme::c(p.button_hover)))
                    .on_click(cx.listener(move |this, _: &gpui::ClickEvent, _window, cx| {
                        this.toolbar_menu_open = false;
                        match action {
                            ToolbarMenuAction::Command(command) => {
                                this.run_palette_item(
                                    PaletteItem::Command {
                                        label: String::new(),
                                        hint: String::new(),
                                        action: command,
                                    },
                                    cx,
                                );
                            }
                            ToolbarMenuAction::FilterHistory => {
                                this.overflow_open = false;
                                this.menu = None;
                                this.filter_history_open = true;
                                cx.notify();
                            }
                        }
                        cx.stop_propagation();
                    }))
                    .child(
                        div()
                            .flex()
                            .flex_row()
                            .items_center()
                            .gap(px(6.))
                            .child(
                                div()
                                    .w(px(10.))
                                    .text_size(px(11.))
                                    .text_color(theme::c(p.accent))
                                    .child(if checked { "✓" } else { "" }),
                            )
                            .child(
                                div()
                                    .text_color(theme::c(p.text))
                                    .text_size(px(12.))
                                    .child(entry.label),
                            ),
                    )
                    .child(
                        div()
                            .text_color(theme::c(p.text_faint))
                            .text_size(px(11.))
                            .child(entry.hint),
                    ),
            );
        }
        Some(panel.into_any_element())
    }

    fn filter_status(&self, p: theme::Palette) -> (u32, String) {
        match &self.state.filter_state {
            FilterState::Idle => (p.text_faint, "Ready".to_string()),
            FilterState::Valid => (p.green, "Valid filter".to_string()),
            FilterState::Warning(w) => (p.amber, format!("Warning: {w}")),
            FilterState::Invalid(m) => (p.red, format!("Invalid: {m}")),
        }
    }

    fn filter_input_box(&self, p: theme::Palette, height: f32) -> impl IntoElement {
        let border_color = match &self.state.filter_state {
            FilterState::Invalid(_) => p.red,
            FilterState::Warning(_) => p.amber,
            _ => p.border,
        };
        div()
            .flex()
            .flex_row()
            .items_center()
            .gap(px(6.))
            .flex_1()
            .min_w(px(0.))
            .h(px(height))
            .px(px(8.))
            .rounded(px(5.))
            .bg(theme::c(p.input_bg))
            .border_1()
            .border_color(theme::c(border_color))
            .child(icon_el("search", p.text_muted, 14.))
            .child(self.filter_input.clone())
    }

    fn render_simple_toolbar(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let p = self.palette;
        let (state_color, state_text) = self.filter_status(p);
        let current_text = self.filter_input.read(cx).content().trim().to_string();
        let pinned = self.prefs.is_favorite(&current_text);
        let favorite_label = if pinned {
            "Unpin current filter"
        } else {
            "Pin current filter as favorite"
        };
        let mut bar = div()
            .flex()
            .flex_col()
            .flex_shrink_0()
            .bg(theme::c(p.panel))
            .border_b_1()
            .border_color(theme::c(p.border))
            .child(
                div()
                    .flex()
                    .flex_row()
                    .items_center()
                    .h(px(TOOLBAR_H))
                    .flex_shrink_0()
                    .px(px(8.))
                    .gap(px(6.))
                    .child(toolbar_command_button(p, "open-button", "open", "Open", CommandId::OpenFile, cx))
                    .child(toolbar_disabled_button(p, "capture-start", "start", "Start"))
                    .child(toolbar_disabled_button(p, "capture-stop", "stop", "Stop"))
                    .child(toolbar_command_button(p, "capture-options", "capture-options", "Options", CommandId::OpenCaptureOptions, cx))
                    .child(self.filter_input_box(p, 28.))
                    .child(filter_status_text(p, state_color, &state_text, None, 150.))
                    .child(toolbar_icon_button(
                        p,
                        "filter-history-toggle",
                        "history",
                        "Filter history",
                        self.filter_history_open,
                        false,
                        Some(ToolbarIconAction::ToggleHistory),
                        cx,
                    ))
                    .child(toolbar_icon_button(
                        p,
                        "pin-filter",
                        "favorite",
                        favorite_label,
                        pinned,
                        false,
                        Some(ToolbarIconAction::ToggleFavorite),
                        cx,
                    ))
                    .child(toolbar_icon_button(
                        p,
                        "clear-filter",
                        "clear-filter",
                        "Clear display filter",
                        false,
                        false,
                        Some(ToolbarIconAction::ClearFilter),
                        cx,
                    ))
                    .child(filter_apply_button(p, cx))
                    .child(toolbar_overflow_button(self.toolbar_menu_open, p, cx)),
            );
        let query = filter_util::completion_query(self.filter_input.read(cx).content());
        if !self.filter_completion.is_empty() && query == Some(self.filter_completion_query.as_str()) {
            bar = bar.child(self.render_filter_completions(cx));
        }
        if self.filter_history_open {
            bar = bar.child(self.render_filter_history(cx));
        }
        bar
    }

    fn render_extended_toolbar(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let p = self.palette;
        let (state_color, state_text) = self.filter_status(p);
        let current_text = self.filter_input.read(cx).content().trim().to_string();
        let pinned = self.prefs.is_favorite(&current_text);
        let mut bar = div()
            .flex()
            .flex_col()
            .flex_shrink_0()
            .bg(theme::c(p.panel))
            .border_b_1()
            .border_color(theme::c(p.border))
            .child(
                div()
                    .flex()
                    .flex_row()
                    .items_center()
                    .h(px(TOOLBAR_H))
                    .flex_shrink_0()
                    .px(px(8.))
                    .gap(px(5.))
                    .child(toolbar_command_button(p, "open-button", "open", "Open", CommandId::OpenFile, cx))
                    .child(toolbar_disabled_button(p, "save-capture", "save", "Save"))
                    .child(toolbar_disabled_button(p, "capture-start", "start", "Start"))
                    .child(toolbar_disabled_button(p, "capture-stop", "stop", "Stop"))
                    .child(toolbar_disabled_button(p, "capture-restart", "restart", "Restart"))
                    .child(toolbar_command_button(p, "capture-options", "capture-options", "Options", CommandId::OpenCaptureOptions, cx))
                    .child(toolbar_find_button(p, cx))
                    .child(toolbar_command_button(p, "frame-back", "back", "Back", CommandId::PrevFrame, cx))
                    .child(toolbar_command_button(p, "frame-next", "next", "Next", CommandId::NextFrame, cx))
                    .child(toolbar_disabled_button(p, "zoom-in", "zoom-in", "Zoom"))
                    .child(div().flex_1())
                    .child(toolbar_overflow_button(self.toolbar_menu_open, p, cx)),
            )
            .child(
                div()
                    .flex()
                    .flex_row()
                    .items_center()
                    .h(px(EXTENDED_FILTER_H))
                    .flex_shrink_0()
                    .px(px(8.))
                    .gap(px(6.))
                    .child(self.filter_input_box(p, 28.))
                    .child(
                        div()
                            .text_color(theme::c(state_color))
                            .text_size(px(10.))
                            .whitespace_nowrap()
                            .text_ellipsis()
                            .max_w(px(180.))
                            .child(SharedString::from(state_text)),
                    )
                    .child(filter_apply_button(p, cx))
                    .child(filter_clear_button(p, cx))
                    .child(pin_filter_button(p, pinned, cx))
                    .child(filter_history_button(self.filter_history_open, p, cx)),
            );
        let query = filter_util::completion_query(self.filter_input.read(cx).content());
        if !self.filter_completion.is_empty() && query == Some(self.filter_completion_query.as_str()) {
            bar = bar.child(self.render_filter_completions(cx));
        }
        if self.filter_history_open {
            bar = bar.child(self.render_filter_history(cx));
        }
        bar
    }

    fn render_focus_toolbar(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let p = self.palette;
        let (state_color, state_text) = self.filter_status(p);
        let applied = if self.state.applied_filter.is_empty() {
            "All packets".to_string()
        } else {
            format!("Filter: {}", self.state.applied_filter)
        };
        let current_text = self.filter_input.read(cx).content().trim().to_string();
        let pinned = self.prefs.is_favorite(&current_text);
        let favorite_label = if pinned {
            "Unpin current filter"
        } else {
            "Pin current filter as favorite"
        };
        let mut bar = div()
            .flex()
            .flex_col()
            .flex_shrink_0()
            .bg(theme::c(p.panel))
            .border_b_1()
            .border_color(theme::c(p.border))
            .child(
                div()
                    .flex()
                    .flex_row()
                    .items_center()
                    .h(px(FOCUS_TOOLBAR_H))
                    .flex_shrink_0()
                    .px(px(8.))
                    .gap(px(6.))
                    .child(toolbar_icon_button(
                        p,
                        "open-button",
                        "open",
                        "Open capture file",
                        false,
                        false,
                        Some(ToolbarIconAction::Command(CommandId::OpenFile)),
                        cx,
                    ))
                    .child(toolbar_icon_button(
                        p,
                        "capture-start",
                        "start",
                        "Start capture",
                        false,
                        false,
                        None,
                        cx,
                    ))
                    .child(toolbar_icon_button(
                        p,
                        "capture-stop",
                        "stop",
                        "Stop capture",
                        false,
                        false,
                        None,
                        cx,
                    ))
                    .child(toolbar_icon_button(
                        p,
                        "capture-options",
                        "capture-options",
                        "Capture options",
                        false,
                        false,
                        Some(ToolbarIconAction::Command(CommandId::OpenCaptureOptions)),
                        cx,
                    ))
                    .child(self.filter_input_box(p, 28.))
                    .child(filter_status_text(
                        p,
                        state_color,
                        &state_text,
                        Some(&applied),
                        180.,
                    ))
                    .child(toolbar_icon_button(
                        p,
                        "filter-history-toggle",
                        "history",
                        "Filter history",
                        self.filter_history_open,
                        false,
                        Some(ToolbarIconAction::ToggleHistory),
                        cx,
                    ))
                    .child(toolbar_icon_button(
                        p,
                        "pin-filter",
                        "favorite",
                        favorite_label,
                        pinned,
                        false,
                        Some(ToolbarIconAction::ToggleFavorite),
                        cx,
                    ))
                    .child(toolbar_icon_button(
                        p,
                        "clear-filter",
                        "clear-filter",
                        "Clear display filter",
                        false,
                        false,
                        Some(ToolbarIconAction::ClearFilter),
                        cx,
                    ))
                    .child(toolbar_icon_button(
                        p,
                        "apply-filter",
                        "apply-filter",
                        "Apply display filter",
                        false,
                        true,
                        Some(ToolbarIconAction::ApplyFilter),
                        cx,
                    ))
                    .child(toolbar_overflow_button(self.toolbar_menu_open, p, cx)),
            );
        let query = filter_util::completion_query(self.filter_input.read(cx).content());
        if !self.filter_completion.is_empty()
            && query == Some(self.filter_completion_query.as_str())
        {
            bar = bar.child(self.render_filter_completions(cx));
        }
        if self.filter_history_open {
            bar = bar.child(self.render_filter_history(cx));
        }
        bar
    }

    fn render_filter_completions(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let p = self.palette;
        let mut row = div()
            .id("filter-completions")
            .flex()
            .flex_row()
            .flex_wrap()
            .items_center()
            .gap(px(4.))
            .child(
                div()
                    .text_color(theme::c(p.text_faint))
                    .text_size(px(10.))
                    .mr(px(4.))
                    .child("Fields (Tab accepts first)"),
            );
        for suggestion in self.filter_completion.clone() {
            let name = suggestion.name.clone();
            let label = if suggestion.title.is_empty() {
                suggestion.name.clone()
            } else {
                format!("{} — {}", suggestion.name, suggestion.title)
            };
            row = row.child(
                div()
                    .id(SharedString::from(format!("filter-suggestion-{name}")))
                    .px(px(6.))
                    .py(px(2.))
                    .rounded(px(4.))
                    .max_w(px(260.))
                    .overflow_hidden()
                    .whitespace_nowrap()
                    .text_ellipsis()
                    .text_size(px(11.))
                    .bg(theme::c(p.button_bg))
                    .text_color(theme::c(p.text_muted))
                    .border_1()
                    .border_color(theme::c(p.border_soft))
                    .cursor_pointer()
                    .hover(|s| s.bg(theme::c(p.button_hover)))
                    .on_mouse_down(gpui::MouseButton::Left, |_, _, cx| {
                        cx.stop_propagation();
                    })
                    .on_click(cx.listener(move |this, _: &gpui::ClickEvent, _window, cx| {
                        let current = this.filter_input.read(cx).content().to_string();
                        let next = filter_util::accept_completion(&current, &name);
                        this.filter_input
                            .update(cx, |input, cx| input.set_text(next.clone(), cx));
                        this.request_filter_check_and_completion(&next);
                        cx.notify();
                    }))
                    .child(SharedString::from(label)),
            );
        }
        row
    }

    fn render_filter_history(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let p = self.palette;
        let favorites = self.prefs.filter_favorites.clone();
        let history = self.prefs.filter_history.clone();
        let current_text = self.filter_input.read(cx).content().trim().to_string();
        let pinned = self.prefs.is_favorite(&current_text);
        let mut panel = div()
            .id("filter-history-panel")
            .flex()
            .flex_col()
            .gap(px(4.))
            .px(px(8.))
            .py(px(6.))
            .rounded(px(5.))
            .bg(theme::c(p.panel_alt))
            .border_1()
            .border_color(theme::c(p.border))
            .on_mouse_down(gpui::MouseButton::Left, |_, _, cx| {
                cx.stop_propagation();
            });

        let mut quick_row = div()
            .flex()
            .flex_row()
            .flex_wrap()
            .items_center()
            .gap(px(4.))
            .child(
                div()
                    .w(px(64.))
                    .text_color(theme::c(p.text_faint))
                    .text_size(px(10.))
                    .child("Saved filters"),
            );
        for (label, filter) in QUICK_FILTERS {
            let active = self.state.applied_filter == filter;
            quick_row = quick_row.child(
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
        if !current_text.is_empty() {
            quick_row = quick_row.child(
                div()
                    .id("pin-current-filter")
                    .px(px(7.))
                    .py(px(2.))
                    .rounded(px(4.))
                    .text_size(px(11.))
                    .cursor_pointer()
                    .bg(theme::c(if pinned { p.accent_bg } else { p.button_bg }))
                    .text_color(theme::c(if pinned { p.accent_text } else { p.text_muted }))
                    .border_1()
                    .border_color(theme::c(if pinned { p.accent } else { p.border_soft }))
                    .hover(|s| s.bg(theme::c(p.button_hover)))
                    .on_click(cx.listener(|this, _: &gpui::ClickEvent, _window, cx| {
                        this.toggle_filter_favorite(cx);
                    }))
                    .child(if pinned { "★ Unpin current" } else { "☆ Pin current" }),
            );
        }
        panel = panel.child(quick_row);

        let mut fav_row = div()
            .flex()
            .flex_row()
            .flex_wrap()
            .items_center()
            .gap(px(4.))
            .child(
                div()
                    .w(px(64.))
                    .text_color(theme::c(p.text_faint))
                    .text_size(px(10.))
                    .child("Favorites"),
            );
        if favorites.is_empty() {
            fav_row = fav_row.child(
                div()
                    .text_color(theme::c(p.text_faint))
                    .text_size(px(10.))
                    .child("None pinned yet — use ☆ next to Clear"),
            );
        }
        for favorite in favorites {
            let apply_value = favorite.clone();
            let remove_value = favorite.clone();
            fav_row = fav_row.child(
                div()
                    .id(SharedString::from(format!("favorite-{favorite}")))
                    .flex()
                    .flex_row()
                    .items_center()
                    .gap(px(3.))
                    .rounded(px(4.))
                    .border_1()
                    .border_color(theme::c(p.border_soft))
                    .bg(theme::c(p.button_bg))
                    .text_size(px(11.))
                    .text_color(theme::c(p.text_muted))
                    .child(
                        div()
                            .id(SharedString::from(format!("favorite-apply-{favorite}")))
                            .px(px(6.))
                            .py(px(2.))
                            .cursor_pointer()
                            .hover(|s| s.bg(theme::c(p.button_hover)))
                            .on_click(cx.listener(move |this, _: &gpui::ClickEvent, _window, cx| {
                                this.apply_filter_text(apply_value.clone(), cx);
                            }))
                            .child(SharedString::from(format!("★ {favorite}"))),
                    )
                    .child(
                        div()
                            .id(SharedString::from(format!("favorite-remove-{favorite}")))
                            .px(px(4.))
                            .py(px(2.))
                            .cursor_pointer()
                            .text_color(theme::c(p.text_faint))
                            .hover(|s| s.text_color(theme::c(p.red)))
                            .on_click(cx.listener(move |this, _: &gpui::ClickEvent, _window, cx| {
                                this.remove_filter_favorite(&remove_value, cx);
                            }))
                            .child("×"),
                    ),
            );
        }
        panel = panel.child(fav_row);

        let mut history_row = div()
            .flex()
            .flex_row()
            .flex_wrap()
            .items_center()
            .gap(px(4.))
            .child(
                div()
                    .w(px(64.))
                    .text_color(theme::c(p.text_faint))
                    .text_size(px(10.))
                    .child("Recent"),
            );
        if history.is_empty() {
            history_row = history_row.child(
                div()
                    .text_color(theme::c(p.text_faint))
                    .text_size(px(10.))
                    .child("No applied filters yet — press Enter or Apply"),
            );
        }
        for (index, entry) in history.into_iter().enumerate() {
            let apply_value = entry.clone();
            history_row = history_row.child(
                div()
                    .id(SharedString::from(format!("history-{index}")))
                    .px(px(6.))
                    .py(px(2.))
                    .rounded(px(4.))
                    .border_1()
                    .border_color(theme::c(p.border_soft))
                    .bg(theme::c(p.button_bg))
                    .text_size(px(11.))
                    .text_color(theme::c(p.text_muted))
                    .cursor_pointer()
                    .hover(|s| s.bg(theme::c(p.button_hover)))
                    .on_click(cx.listener(move |this, _: &gpui::ClickEvent, _window, cx| {
                        this.apply_filter_text(apply_value.clone(), cx);
                    }))
                    .child(SharedString::from(entry)),
            );
        }
        panel.child(history_row)
    }

    fn render_icon_rail(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let p = self.palette;
        let theme_icon = match self.state.theme {
            Theme::Dark => "sun",
            Theme::Light => "moon",
        };
        let mut col = div()
            .id("icon-rail")
            .flex()
            .flex_col()
            .items_center()
            .w(px(RAIL_W))
            .flex_shrink_0()
            .h_full()
            .py(px(6.))
            .gap(px(2.))
            .bg(theme::c(p.sidebar))
            .border_r_1()
            .border_color(theme::c(p.border));
        for view in View::sidebar() {
            if *view == View::Preferences {
                continue;
            }
            let active = self.state.view == *view;
            let icon_color = if active { p.accent } else { p.text_muted };
            col = col.child(
                div()
                    .id(SharedString::from(format!("rail-nav-{}", view.label())))
                    .flex()
                    .items_center()
                    .justify_center()
                    .w(px(34.))
                    .h(px(32.))
                    .rounded(px(5.))
                    .cursor_pointer()
                    .when(active, |d| d.bg(theme::c(p.accent_bg)))
                    .hover(|s| s.bg(theme::c(p.button_hover)))
                    .on_click(cx.listener(move |this, _: &gpui::ClickEvent, _window, cx| {
                        this.menu = None;
                        this.overflow_open = false;
                        this.show_view(*view, cx);
                    }))
                    .child(icon_el(view_icon(*view), icon_color, 16.)),
            );
        }
        col = col
            .child(div().flex_1())
            .child(
                div()
                    .id("rail-preferences")
                    .flex()
                    .items_center()
                    .justify_center()
                    .w(px(34.))
                    .h(px(32.))
                    .rounded(px(5.))
                    .cursor_pointer()
                    .when(self.state.view == View::Preferences, |d| {
                        d.bg(theme::c(p.accent_bg))
                    })
                    .hover(|s| s.bg(theme::c(p.button_hover)))
                    .on_click(cx.listener(|this, _: &gpui::ClickEvent, _window, cx| {
                        this.menu = None;
                        this.overflow_open = false;
                        this.show_view(View::Preferences, cx);
                    }))
                    .child(icon_el(
                        "preferences",
                        if self.state.view == View::Preferences {
                            p.accent
                        } else {
                            p.text_muted
                        },
                        16.,
                    )),
            )
            .child(
                div()
                    .id("rail-theme-toggle")
                    .flex()
                    .items_center()
                    .justify_center()
                    .w(px(34.))
                    .h(px(32.))
                    .rounded(px(5.))
                    .cursor_pointer()
                    .hover(|s| s.bg(theme::c(p.button_hover)))
                    .on_click(cx.listener(|this, _: &gpui::ClickEvent, _window, cx| {
                        this.toggle_theme(cx);
                    }))
                    .child(icon_el(theme_icon, p.text_muted, 15.)),
            );
        col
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
            let kind = view_icon(*view);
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
                        this.menu = None;
                        this.show_view(*view, cx);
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
                                this.menu = None;
                                this.show_view(View::Preferences, cx);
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

struct ToolbarTooltip {
    text: SharedString,
    palette: theme::Palette,
}

impl gpui::Render for ToolbarTooltip {
    fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
        let p = self.palette;
        div()
            .max_w(px(320.))
            .px(px(8.))
            .py(px(4.))
            .rounded(px(4.))
            .bg(theme::c(p.panel_alt))
            .border_1()
            .border_color(theme::c(p.border))
            .text_color(theme::c(p.text))
            .text_size(px(12.))
            .font_family(theme::ui_font())
            .child(self.text.clone())
    }
}

fn toolbar_tooltip(
    text: SharedString,
    palette: theme::Palette,
) -> impl Fn(&mut Window, &mut App) -> gpui::AnyView + 'static {
    move |_window, cx| {
        let text = text.clone();
        cx.new(move |_| ToolbarTooltip { text, palette }).into()
    }
}

fn filter_status_text(
    p: theme::Palette,
    color: u32,
    text: &str,
    detail: Option<&str>,
    max_width: f32,
) -> impl IntoElement {
    let text = SharedString::from(text.to_string());
    let full_text = match detail {
        Some(detail) => format!("{text}\n{detail}"),
        None => text.to_string(),
    };
    div()
        .id("filter-status")
        .text_color(theme::c(color))
        .text_size(px(11.))
        .whitespace_nowrap()
        .text_ellipsis()
        .max_w(px(max_width))
        .aria_label(SharedString::from(full_text.clone()))
        .tooltip(toolbar_tooltip(SharedString::from(full_text), p))
        .child(text)
}

#[derive(Clone, Copy)]
enum ToolbarIconAction {
    Command(CommandId),
    ToggleHistory,
    ToggleFavorite,
    ClearFilter,
    ApplyFilter,
}

fn toolbar_icon_button(
    p: theme::Palette,
    id: &'static str,
    icon: &'static str,
    label: &'static str,
    active: bool,
    highlight: bool,
    action: Option<ToolbarIconAction>,
    cx: &mut Context<DeepSeaApp>,
) -> impl IntoElement {
    let enabled = action.is_some();
    let tooltip_text = if enabled {
        label.to_string()
    } else {
        format!("{label} (unavailable)")
    };
    let bg = if active || highlight {
        p.accent_bg
    } else {
        p.button_bg
    };
    let border = if active || highlight {
        p.accent
    } else if enabled {
        p.border
    } else {
        p.border_soft
    };
    let fg = if highlight {
        p.accent_text
    } else if active {
        p.accent_text
    } else if enabled {
        p.text_muted
    } else {
        p.text_faint
    };
    let mut button = div()
        .id(id)
        .flex()
        .items_center()
        .justify_center()
        .w(px(COMPACT_FILTER_BUTTON_W))
        .h(px(COMPACT_FILTER_BUTTON_W))
        .flex_shrink_0()
        .rounded(px(5.))
        .bg(theme::c(bg))
        .border_1()
        .border_color(theme::c(border))
        .text_color(theme::c(fg))
        .aria_label(SharedString::from(tooltip_text.clone()))
        .tooltip(toolbar_tooltip(SharedString::from(tooltip_text), p));
    if let Some(action) = action {
        button = button
            .cursor_pointer()
            .hover(|s| s.bg(theme::c(p.button_hover)));
        button = match action {
            ToolbarIconAction::Command(command) => button.on_click(cx.listener(
                move |this, _: &gpui::ClickEvent, _window, cx| {
                    this.menu = None;
                    this.overflow_open = false;
                    this.run_palette_item(
                        PaletteItem::Command {
                            label: String::new(),
                            hint: String::new(),
                            action: command,
                        },
                        cx,
                    );
                    cx.stop_propagation();
                },
            )),
            ToolbarIconAction::ToggleHistory => button
                .on_mouse_down(gpui::MouseButton::Left, |_, _, cx| {
                    cx.stop_propagation();
                })
                .on_click(cx.listener(|this, _: &gpui::ClickEvent, _window, cx| {
                    this.toggle_filter_history_menu(cx);
                })),
            ToolbarIconAction::ToggleFavorite => button
                .on_mouse_down(gpui::MouseButton::Left, |_, _, cx| {
                    cx.stop_propagation();
                })
                .on_click(cx.listener(|this, _: &gpui::ClickEvent, _window, cx| {
                    this.toggle_filter_favorite(cx);
                })),
            ToolbarIconAction::ClearFilter => {
                button.on_click(cx.listener(|this, _: &gpui::ClickEvent, _window, cx| {
                    this.clear_filter(cx);
                }))
            }
            ToolbarIconAction::ApplyFilter => {
                button.on_click(cx.listener(|this, _: &gpui::ClickEvent, _window, cx| {
                    let text = this.filter_input.read(cx).content().to_string();
                    this.apply_filter_text(text, cx);
                }))
            }
        };
    }
    button.child(icon_el(icon, fg, COMPACT_FILTER_ICON))
}

fn toolbar_command_button(
    p: theme::Palette,
    id: &'static str,
    icon: &'static str,
    label: &'static str,
    command: CommandId,
    cx: &mut Context<DeepSeaApp>,
) -> impl IntoElement {
    div()
        .id(id)
        .flex()
        .flex_row()
        .items_center()
        .gap(px(5.))
        .px(px(8.))
        .py(px(5.))
        .rounded(px(5.))
        .bg(theme::c(p.button_bg))
        .border_1()
        .border_color(theme::c(p.border))
        .text_color(theme::c(p.text))
        .text_size(px(11.))
        .cursor_pointer()
        .hover(|s| s.bg(theme::c(p.button_hover)))
        .on_click(cx.listener(move |this, _: &gpui::ClickEvent, _window, cx| {
            this.menu = None;
            this.overflow_open = false;
            this.run_palette_item(
                PaletteItem::Command {
                    label: String::new(),
                    hint: String::new(),
                    action: command,
                },
                cx,
            );
            cx.stop_propagation();
        }))
        .child(icon_el(icon, p.text_muted, 14.))
        .child(label)
}

fn toolbar_disabled_button(
    p: theme::Palette,
    id: &'static str,
    icon: &'static str,
    label: &'static str,
) -> impl IntoElement {
    div()
        .id(id)
        .flex()
        .flex_row()
        .items_center()
        .gap(px(5.))
        .px(px(8.))
        .py(px(5.))
        .rounded(px(5.))
        .bg(theme::c(p.button_bg))
        .border_1()
        .border_color(theme::c(p.border_soft))
        .text_color(theme::c(p.text_faint))
        .text_size(px(11.))
        .child(icon_el(icon, p.text_faint, 14.))
        .child(label)
}

fn toolbar_find_button(p: theme::Palette, cx: &mut Context<DeepSeaApp>) -> impl IntoElement {
    div()
        .id("toolbar-find")
        .flex()
        .flex_row()
        .items_center()
        .gap(px(5.))
        .px(px(8.))
        .py(px(5.))
        .rounded(px(5.))
        .bg(theme::c(p.button_bg))
        .border_1()
        .border_color(theme::c(p.border))
        .text_color(theme::c(p.text))
        .text_size(px(11.))
        .cursor_pointer()
        .hover(|s| s.bg(theme::c(p.button_hover)))
        .on_click(cx.listener(|this, _: &gpui::ClickEvent, _window, cx| {
            this.modal = None;
            this.menu = None;
            this.overflow_open = false;
            this.pending_focus = Some(FocusTarget::FilterInput);
            cx.notify();
        }))
        .child(icon_el("find", p.text_muted, 14.))
        .child("Find")
}

fn toolbar_overflow_button(
    active: bool,
    p: theme::Palette,
    cx: &mut Context<DeepSeaApp>,
) -> impl IntoElement {
    div()
        .id("toolbar-overflow")
        .flex()
        .items_center()
        .justify_center()
        .w(px(28.))
        .h(px(26.))
        .flex_shrink_0()
        .rounded(px(4.))
        .cursor_pointer()
        .when(active, |d| d.bg(theme::c(p.accent_bg)))
        .hover(|s| s.bg(theme::c(p.button_hover)))
        .on_mouse_down(gpui::MouseButton::Left, |_, _, cx| {
            cx.stop_propagation();
        })
        .on_click(cx.listener(|this, _: &gpui::ClickEvent, _window, cx| {
            this.toggle_toolbar_menu(cx);
            cx.stop_propagation();
        }))
        .child(icon_el("more", p.text_muted, 15.))
}

fn filter_apply_button(p: theme::Palette, cx: &mut Context<DeepSeaApp>) -> impl IntoElement {
    div()
        .id("apply-filter")
        .px(px(10.))
        .py(px(4.))
        .rounded(px(5.))
        .bg(theme::c(p.accent_bg))
        .text_color(theme::c(p.accent_text))
        .text_size(px(11.))
        .cursor_pointer()
        .hover(|s| s.bg(theme::c(p.button_hover)))
        .on_click(cx.listener(|this, _: &gpui::ClickEvent, _window, cx| {
            let text = this.filter_input.read(cx).content().to_string();
            this.apply_filter_text(text, cx);
        }))
        .child("Apply")
}

fn filter_clear_button(p: theme::Palette, cx: &mut Context<DeepSeaApp>) -> impl IntoElement {
    div()
        .id("clear-filter")
        .px(px(10.))
        .py(px(4.))
        .rounded(px(5.))
        .bg(theme::c(p.button_bg))
        .border_1()
        .border_color(theme::c(p.border))
        .text_size(px(11.))
        .cursor_pointer()
        .hover(|s| s.bg(theme::c(p.button_hover)))
        .on_click(cx.listener(|this, _: &gpui::ClickEvent, _window, cx| {
            this.clear_filter(cx);
        }))
        .child("Clear")
}

fn pin_filter_button(
    p: theme::Palette,
    pinned: bool,
    cx: &mut Context<DeepSeaApp>,
) -> impl IntoElement {
    div()
        .id("pin-filter")
        .flex()
        .items_center()
        .justify_center()
        .w(px(26.))
        .h(px(24.))
        .rounded(px(5.))
        .bg(theme::c(if pinned { p.accent_bg } else { p.button_bg }))
        .border_1()
        .border_color(theme::c(if pinned { p.accent } else { p.border }))
        .text_color(theme::c(if pinned { p.accent_text } else { p.text_muted }))
        .cursor_pointer()
        .hover(|s| s.bg(theme::c(p.button_hover)))
        .on_mouse_down(gpui::MouseButton::Left, |_, _, cx| {
            cx.stop_propagation();
        })
        .on_click(cx.listener(|this, _: &gpui::ClickEvent, _window, cx| {
            this.toggle_filter_favorite(cx);
        }))
        .child(if pinned { "★" } else { "☆" })
}

fn filter_history_button(
    open: bool,
    p: theme::Palette,
    cx: &mut Context<DeepSeaApp>,
) -> impl IntoElement {
    div()
        .id("filter-history-toggle")
        .flex()
        .items_center()
        .gap(px(4.))
        .px(px(8.))
        .h(px(24.))
        .rounded(px(5.))
        .bg(theme::c(if open { p.accent_bg } else { p.button_bg }))
        .border_1()
        .border_color(theme::c(if open { p.accent } else { p.border }))
        .text_color(theme::c(if open { p.accent_text } else { p.text_muted }))
        .text_size(px(11.))
        .cursor_pointer()
        .hover(|s| s.bg(theme::c(p.button_hover)))
        .on_mouse_down(gpui::MouseButton::Left, |_, _, cx| {
            cx.stop_propagation();
        })
        .on_click(cx.listener(|this, _: &gpui::ClickEvent, _window, cx| {
            this.toggle_filter_history_menu(cx);
        }))
        .child(icon_el("history", if open { p.accent_text } else { p.text_muted }, 13.))
        .child("History")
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
            Modal::PacketComment => {
                let frame = self.comment_frame.unwrap_or(0);
                let existing: Vec<String> = self
                    .state
                    .selection
                    .detail
                    .as_ref()
                    .filter(|d| d.frame == frame)
                    .map(|d| d.comments.clone())
                    .or_else(|| {
                        self.state
                            .page
                            .rows
                            .iter()
                            .find(|r| r.num == frame)
                            .map(|r| r.comments.clone())
                    })
                    .unwrap_or_default()
                    .into_iter()
                    .map(|c| c.trim().to_string())
                    .filter(|c| !c.is_empty())
                    .collect();
                let mut body = div()
                    .flex()
                    .flex_col()
                    .gap(px(8.))
                    .child(SharedString::from(format!(
                        "Add a comment to frame {frame}. The engine appends comments and cannot remove or replace existing ones."
                    )));
                if !existing.is_empty() {
                    let mut list = div()
                        .flex()
                        .flex_col()
                        .gap(px(2.))
                        .px(px(8.))
                        .py(px(6.))
                        .rounded(px(4.))
                        .bg(theme::c(p.panel_alt))
                        .border_1()
                        .border_color(theme::c(p.border_soft))
                        .text_size(px(11.))
                        .text_color(theme::c(p.text_muted))
                        .child("Existing comments");
                    for comment in &existing {
                        list = list.child(SharedString::from(format!("• {comment}")));
                    }
                    body = body.child(list);
                }
                body = body
                    .child(input_box(&p, self.comment_input.clone(), 30.))
                    .child(
                        div()
                            .text_color(theme::c(p.text_faint))
                            .text_size(px(11.))
                            .child("Enter saves · Esc cancels"),
                    );
                let footer = div()
                    .flex()
                    .flex_row()
                    .justify_end()
                    .gap(px(8.))
                    .child(button(&p, "comment-cancel", "Cancel", false, cx, |this, cx| {
                        this.close_modal(cx);
                    }))
                    .child(button(&p, "comment-save", "Add comment", true, cx, |this, cx| {
                        let text = this.comment_input.read(cx).content().to_string();
                        this.submit_comment(text, cx);
                    }));
                modal_card(&p, 460., "Packet comment", body, footer).into_any_element()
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

fn view_icon(view: View) -> &'static str {
    match view {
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
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn shell_chrome_heights_cover_simple_extended_and_focus() {
        assert_eq!(
            crate::ui::shell_chrome_height(Mode::Compact, false),
            TITLEBAR_H + TOOLBAR_H + TOOLBAR_BORDER_H + STATUS_H
        );
        assert_eq!(
            crate::ui::shell_chrome_height(Mode::Compact, true),
            TITLEBAR_H + TOOLBAR_H + EXTENDED_FILTER_H + TOOLBAR_BORDER_H + STATUS_H
        );
        assert_eq!(
            crate::ui::shell_chrome_height(Mode::Focus, false),
            TITLEBAR_H + FOCUS_TOOLBAR_H + STATUS_H
        );
        assert_eq!(
            crate::ui::shell_chrome_height(Mode::Focus, true),
            TITLEBAR_H + FOCUS_TOOLBAR_H + STATUS_H
        );
        assert_eq!(FOCUS_TOOLBAR_H, 40.);
    }

    #[test]
    fn focus_toolbar_single_row_uses_approved_icons() {
        assert_eq!(FOCUS_TOOLBAR_H, 40.);
        assert!(FOCUS_TOOLBAR_H < TOOLBAR_H);
        for icon in [
            "open",
            "start",
            "stop",
            "capture-options",
            "history",
            "favorite",
            "clear-filter",
            "apply-filter",
            "more",
        ] {
            assert!(crate::icons::ICON_IDS.contains(&icon), "missing toolbar icon {icon}");
        }
    }

    #[test]
    fn toolbar_heights_are_44_and_80() {
        assert_eq!(TOOLBAR_H, 44.);
        assert_eq!(TOOLBAR_H + EXTENDED_FILTER_H, 80.);
    }

    #[test]
    fn extended_toolbar_menu_entry_toggles_and_shows_checked_state() {
        let off = menu_spec("View", false);
        let entry = off
            .iter()
            .find(|e| e.label == "Extended Toolbar")
            .expect("View has Extended Toolbar");
        assert!(matches!(entry.command, Some(CommandId::ToggleExtendedToolbar)));
        assert!(!entry.checked);
        let on = menu_spec("View", true);
        let entry = on
            .iter()
            .find(|e| e.label == "Extended Toolbar")
            .expect("View has Extended Toolbar");
        assert!(matches!(entry.command, Some(CommandId::ToggleExtendedToolbar)));
        assert!(entry.checked);
        for name in MENUS {
            for entry in menu_spec(name, false) {
                assert!(
                    !matches!(entry.command, Some(CommandId::SetExtendedToolbar(_))),
                    "{name} still has a one-way Extended Toolbar command"
                );
            }
        }
    }

    #[test]
    fn toolbar_popover_geometry_and_real_actions() {
        assert_eq!(MENUS.len(), 11);
        assert_eq!(TOOLBAR_MENU_TOP, TITLEBAR_H + 40.);
        assert_eq!(TOOLBAR_MENU_RIGHT, 10.);
        assert_eq!(TOOLBAR_MENU_WIDTH, 280.);
        let first_row_top = TOOLBAR_MENU_PAD + TOOLBAR_MENU_HEADER_H + TOOLBAR_MENU_GAP;
        assert_eq!(first_row_top, 36.);
        assert_eq!(first_row_top + TOOLBAR_MENU_ROW_H, 62.);

        let off = toolbar_menu_spec(false);
        assert_eq!(off[0].label, "Extended Toolbar");
        assert!(matches!(
            off[0].action,
            ToolbarMenuAction::Command(CommandId::ToggleExtendedToolbar)
        ));
        assert!(!off[0].checked);
        let on = toolbar_menu_spec(true);
        assert!(on[0].checked);
        assert!(matches!(
            on[0].action,
            ToolbarMenuAction::Command(CommandId::ToggleExtendedToolbar)
        ));
        assert!(matches!(on[1].action, ToolbarMenuAction::FilterHistory));
        assert!(matches!(
            on[2].action,
            ToolbarMenuAction::Command(CommandId::View(View::Preferences))
        ));
    }

    #[test]
    fn palette_extended_toolbar_command_toggles() {
        let items = builtin_commands();
        let item = items
            .iter()
            .find(|item| matches!(item, PaletteItem::Command { label, .. } if label == "Extended Toolbar"))
            .expect("palette has Extended Toolbar");
        assert!(matches!(
            item,
            PaletteItem::Command { action: CommandId::ToggleExtendedToolbar, .. }
        ));
        assert!(!items.iter().any(|item| matches!(
            item,
            PaletteItem::Command { action: CommandId::SetExtendedToolbar(_), .. }
        )));
    }
}
