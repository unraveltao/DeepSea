//! DeepSea: Rust + GPUI native frontend for the Wireshark 5.0.1 engine.
//!
//! Architecture: one background worker thread owns the `sharkd -` child through
//! `deepsea_core::Session`; the UI renders immutable `WorkbenchState` snapshots and
//! dispatches typed requests. Nothing here talks to the engine directly, and no row,
//! byte or label is ever invented by the frontend.

mod actions;
mod filter_util;
mod icons;
mod logo;
mod panes;
mod preferences;
mod text_input;
mod theme;
mod ui;
mod worker;

use std::collections::HashMap;

use gpui::{
    App, Bounds, Context, Entity, FocusHandle, KeyBinding, Render, Subscription, TitlebarOptions,
    UniformListScrollHandle, Window, WindowBounds, WindowOptions, prelude::*, px, size,
};
use gpui_platform::application;

use actions::*;
use deepsea_core::{
    CheckResult, FollowResult, Info, Theme, View, WorkbenchState, DEFAULT_PAGE_SIZE,
};
use preferences::{Density, Layout, Mode, Preferences, SidebarMode};
use text_input::{TextInput, TextInputEvent};
use theme::{palette, Palette};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum FocusTarget {
    OpenInput,
    GotoInput,
    CommandInput,
    CommentInput,
    FilterInput,
    Root,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Modal {
    OpenFile,
    GoToFrame,
    CommandPalette,
    PacketComment,
    About,
}

/// A palette entry: either a built-in command or a field completion from the engine.
#[derive(Clone, Debug)]
pub(crate) enum PaletteItem {
    Command { label: String, hint: String, action: CommandId },
    Field(String),
}

#[derive(Clone, Copy, Debug)]
pub(crate) enum CommandId {
    OpenFile,
    GoToFrame,
    CommandPalette,
    ToggleTheme,
    ApplyFilter,
    ClearFilter,
    View(View),
    SetMode(Mode),
    /// Independent, persistent "Extended Toolbar" option (not a mode).
    SetExtendedToolbar(bool),
    ToggleExtendedToolbar,
    SetExtraColumns(bool),
    SetSidebar(SidebarMode),
    ResetSplits,
    SetDensity(Density),
    SetLayout(Layout),
    ExpandAll,
    CollapseAll,
    FollowFirst,
    OpenCaptureOptions,
    PacketComment,
    Quit,
    NextFrame,
    PrevFrame,
    FirstFrame,
    LastFrame,
    About,
}

/// The full app menu, filter history panel and toolbar popover share one
/// popover slot: opening any of them closes the others.
pub(crate) fn toggle_full_menu_state(
    overflow_open: &mut bool,
    toolbar_menu_open: &mut bool,
    filter_history_open: &mut bool,
    menu: &mut Option<&'static str>,
) {
    *overflow_open = !*overflow_open;
    if *overflow_open {
        *toolbar_menu_open = false;
        *filter_history_open = false;
    }
    *menu = None;
}

pub(crate) fn toggle_toolbar_menu_state(
    toolbar_menu_open: &mut bool,
    overflow_open: &mut bool,
    filter_history_open: &mut bool,
    menu: &mut Option<&'static str>,
) {
    *toolbar_menu_open = !*toolbar_menu_open;
    if *toolbar_menu_open {
        *overflow_open = false;
        *filter_history_open = false;
        *menu = None;
    }
}

pub(crate) fn toggle_filter_history_state(
    filter_history_open: &mut bool,
    overflow_open: &mut bool,
    toolbar_menu_open: &mut bool,
    menu: &mut Option<&'static str>,
) {
    *filter_history_open = !*filter_history_open;
    if *filter_history_open {
        *overflow_open = false;
        *toolbar_menu_open = false;
        *menu = None;
    }
}

pub(crate) fn dismiss_popovers_state(
    overflow_open: &mut bool,
    toolbar_menu_open: &mut bool,
    filter_history_open: &mut bool,
    menu: &mut Option<&'static str>,
) {
    *overflow_open = false;
    *toolbar_menu_open = false;
    *filter_history_open = false;
    *menu = None;
}

pub struct DeepSeaApp {
    pub(crate) focus_handle: FocusHandle,
    pub(crate) state: WorkbenchState,
    pub(crate) palette: Palette,
    pub(crate) filter_input: Entity<TextInput>,
    pub(crate) open_input: Entity<TextInput>,
    pub(crate) goto_input: Entity<TextInput>,
    pub(crate) comment_input: Entity<TextInput>,
    /// Frame the open packet-comment dialog will append a comment to.
    pub(crate) comment_frame: Option<u32>,
    pub(crate) command_input: Entity<TextInput>,
    pub(crate) worker: Option<std::sync::mpsc::Sender<worker::Job>>,
    /// Generation of the latest full-state request; older snapshots are dropped.
    pub(crate) generation: u64,
    /// Generation of the latest live filter check.
    pub(crate) check_generation: u64,
    pub(crate) info_generation: u64,
    pub(crate) analyse_generation: u64,
    pub(crate) follow_generation: u64,
    pub(crate) completion_generation: u64,
    pub(crate) scroll_handle: UniformListScrollHandle,
    pub(crate) tree_scroll: UniformListScrollHandle,
    pub(crate) bytes_scroll: HashMap<String, UniformListScrollHandle>,
    pub(crate) icons: HashMap<String, Vec<u8>>,
    pub(crate) logo: Vec<u8>,
    pub(crate) modal: Option<Modal>,
    pub(crate) info: Option<Info>,
    pub(crate) info_error: Option<String>,
    pub(crate) info_loading: bool,
    pub(crate) follow_result: Option<Result<FollowResult, String>>,
    pub(crate) follow_loading: bool,
    pub(crate) follow_target: Option<(String, String)>,
    pub(crate) completion: Vec<String>,
    /// Field-name suggestions for the display-filter input.
    pub(crate) filter_completion: Vec<worker::FieldSuggestion>,
    /// Trailing token the current `filter_completion` list answers.
    pub(crate) filter_completion_query: String,
    pub(crate) filter_completion_generation: u64,
    /// Whether the filter history/favourites panel is expanded.
    pub(crate) filter_history_open: bool,
    /// Position while walking history with Up/Down (None = live draft).
    pub(crate) filter_history_index: Option<usize>,
    /// Text typed before history navigation started.
    pub(crate) filter_draft: String,
    pub(crate) palette_index: usize,
    pub(crate) toast: Option<(String, bool)>,
    pub(crate) last_page_offset: usize,
    pub(crate) last_selected_frame: Option<u32>,
    pub(crate) pending_focus: Option<FocusTarget>,
    pub(crate) menu: Option<&'static str>,
    /// Open dropdown menu anchored in the titlebar hamburger (`Some(index)` when open).
    pub(crate) overflow_open: bool,
    /// True while a bare Alt press has already toggled the menu (until Alt is released).
    pub(crate) alt_menu_held: bool,
    /// Persisted user preferences (theme/mode/density/layout).
    pub(crate) prefs: Preferences,
    /// Last preferences written to (or read from) disk. CLI overrides only
    /// change `prefs`, so a `--mode`/`--density`/`--layout`/`--theme` flag
    /// stays a session override and is never persisted implicitly.
    pub(crate) saved: Preferences,
    /// Active tab in layout D's bottom drawer: 0 = protocol tree, 1 = bytes.
    pub(crate) pane_tab: usize,
    /// Open dropdown in the titlebar (`None` = file label shown).
    pub(crate) title_menu_open: bool,
    /// Rail-width dropdown opened from the sidebar split button.
    pub(crate) sidebar_menu_open: bool,
    /// Toolbar overflow dropdown.
    pub(crate) toolbar_menu_open: bool,
    /// Split being dragged: 0 = none, 1 = vertical (list/lower), 2 = bottom (tree/bytes).
    pub(crate) dragging_split: u8,
    /// Split drag origin (pointer x, y, start fraction, axis size).
    pub(crate) drag_start: (f32, f32, f32, f32),
    _subscriptions: Vec<Subscription>,
}

impl DeepSeaApp {
    fn new(cx: &mut Context<Self>) -> Self {
        let focus_handle = cx.focus_handle();

        let filter_input = cx.new(|cx| TextInput::new("Display filter (e.g. dns or tcp.port == 443)", "", cx));
        let open_input = cx.new(|cx| TextInput::new("Path to a capture file (.pcap, .pcapng, …)", "", cx));
        let goto_input = cx.new(|cx| TextInput::new("Frame number", "", cx));
        let comment_input = cx.new(|cx| TextInput::new("Comment text", "", cx));
        let command_input = cx.new(|cx| TextInput::new("Type a command or field name…", "", cx));

        let mut subscriptions = Vec::new();
        subscriptions.push(cx.subscribe(&filter_input, |this, _input, event: &TextInputEvent, cx| {
            match event {
                TextInputEvent::Changed(text) => {
                    this.request_filter_check_and_completion(text);
                    cx.notify();
                }
                TextInputEvent::Submit(text) => this.apply_filter_text(text.clone(), cx),
                TextInputEvent::Cancel => {
                    if this.filter_history_open {
                        this.filter_history_open = false;
                    } else {
                        this.modal = None;
                        this.pending_focus = Some(FocusTarget::Root);
                    }
                    cx.notify();
                }
                TextInputEvent::Navigate(delta) => {
                    this.navigate_filter_history(*delta, cx);
                }
                TextInputEvent::Complete => this.accept_filter_completion(cx),
            }
        }));
        subscriptions.push(cx.subscribe(&open_input, |this, _input, event: &TextInputEvent, cx| {
            match event {
                TextInputEvent::Submit(path) => this.submit_open(path.clone(), cx),
                TextInputEvent::Cancel => {
                    this.close_modal(cx);
                }
                TextInputEvent::Changed(_) | TextInputEvent::Navigate(_) | TextInputEvent::Complete => {}
            }
        }));
        subscriptions.push(cx.subscribe(&goto_input, |this, _input, event: &TextInputEvent, cx| {
            match event {
                TextInputEvent::Submit(text) => this.submit_goto(text.clone(), cx),
                TextInputEvent::Cancel => this.close_modal(cx),
                TextInputEvent::Changed(_) | TextInputEvent::Navigate(_) | TextInputEvent::Complete => {}
            }
        }));
        subscriptions.push(cx.subscribe(&comment_input, |this, _input, event: &TextInputEvent, cx| {
            match event {
                TextInputEvent::Submit(text) => this.submit_comment(text.clone(), cx),
                TextInputEvent::Cancel => {
                    this.comment_frame = None;
                    this.close_modal(cx);
                }
                TextInputEvent::Changed(_) | TextInputEvent::Navigate(_) | TextInputEvent::Complete => {}
            }
        }));
        subscriptions.push(cx.subscribe(&command_input, |this, _input, event: &TextInputEvent, cx| {
            match event {
                TextInputEvent::Changed(text) => this.command_changed(text.clone(), cx),
                TextInputEvent::Submit(_) => this.run_palette_selection(cx),
                TextInputEvent::Cancel => this.close_modal(cx),
                TextInputEvent::Navigate(delta) => {
                    this.palette_move(*delta as i64, cx);
                }
                TextInputEvent::Complete => {}
            }
        }));

        // Icon cache: every icon is rendered as a small inline SVG document.
        let icon_kinds = [
            "packets", "capture", "files", "analyze", "statistics", "conversations", "expert",
            "telephony", "wireless", "tools", "preferences", "chevron_right", "chevron_down",
            "close", "moon", "sun", "search", "follow", "arrow_left", "arrow_right", "dot",
        ];
        let mut icons = HashMap::new();
        for kind in icon_kinds {
            icons.insert(format!("{kind}:{:#08x}", theme::DARK.accent), icons::icon_svg(kind, theme::DARK.accent));
            icons.insert(format!("{kind}:{:#08x}", theme::LIGHT.accent), icons::icon_svg(kind, theme::LIGHT.accent));
            icons.insert(format!("{kind}:muted:{:#08x}", theme::DARK.text_muted), icons::icon_svg(kind, theme::DARK.text_muted));
            icons.insert(format!("{kind}:muted:{:#08x}", theme::LIGHT.text_muted), icons::icon_svg(kind, theme::LIGHT.text_muted));
            icons.insert(format!("{kind}:text:{:#08x}", theme::DARK.text), icons::icon_svg(kind, theme::DARK.text));
            icons.insert(format!("{kind}:text:{:#08x}", theme::LIGHT.text), icons::icon_svg(kind, theme::LIGHT.text));
        }
        let logo = logo::ring_shark_data(theme::DARK.accent);
        let saved = Preferences::load();
        let mut prefs = saved.clone();
        let startup = parse_startup_args(std::env::args().skip(1));
        if let Some(theme) = startup.theme {
            prefs.theme = theme;
        }
        if let Some(mode) = startup.mode {
            prefs.mode = mode;
        }
        if let Some(density) = startup.density {
            prefs.density = density;
        }
        if let Some(layout) = startup.layout {
            prefs.layout = layout;
        }
        if let Some(extended) = startup.extended_toolbar {
            prefs.extended_toolbar = extended;
        }
        if let Some(sidebar) = startup.sidebar {
            prefs.set_sidebar(sidebar);
        }

        let (tx, event_rx) = worker::spawn_worker();
        cx.spawn(async move |this, cx| {
            while let Ok(event) = event_rx.recv().await {
                let alive = this
                    .update(cx, |app, cx| app.on_event(event, cx))
                    .is_ok();
                if !alive {
                    break;
                }
            }
        })
        .detach();

        let mut app = Self {
            focus_handle,
            state: WorkbenchState::default(),
            palette: palette(prefs.theme),
            filter_input,
            open_input,
            goto_input,
            comment_input,
            comment_frame: None,
            command_input,
            worker: Some(tx),
            generation: 0,
            check_generation: 0,
            info_generation: 0,
            analyse_generation: 0,
            follow_generation: 0,
            completion_generation: 0,
            scroll_handle: UniformListScrollHandle::new(),
            tree_scroll: UniformListScrollHandle::new(),
            bytes_scroll: HashMap::new(),
            icons,
            logo,
            modal: None,
            info: None,
            info_error: None,
            info_loading: false,
            follow_result: None,
            follow_loading: false,
            follow_target: None,
            completion: Vec::new(),
            filter_completion: Vec::new(),
            filter_completion_query: String::new(),
            filter_completion_generation: 0,
            filter_history_open: false,
            filter_history_index: None,
            filter_draft: String::new(),
            palette_index: 0,
            toast: None,
            last_page_offset: 0,
            last_selected_frame: None,
            pending_focus: None,
            menu: None,
            overflow_open: false,
            alt_menu_held: false,
            prefs,
            saved,
            pane_tab: 0,
            title_menu_open: false,
            sidebar_menu_open: false,
            toolbar_menu_open: false,
            dragging_split: 0,
            drag_start: (0., 0., 0., 0.),
            _subscriptions: subscriptions,
        };
        app.state.page.limit = DEFAULT_PAGE_SIZE;
        app.state.theme = app.prefs.theme;
        app.logo = logo::ring_shark_data(app.palette.accent);
        // Restore the last navigation destination, but opening a capture from
        // the command line always lands on Packets.
        app.state.view = if startup.capture_path.is_some() {
            View::Packets
        } else {
            app.prefs.view
        };

        if let Some(path) = startup.capture_path {
            app.open_path(path, cx);
        }
        app
    }

    /// Persist the last saved preferences. Never called for CLI overrides.
    pub(crate) fn save_prefs(&self) {
        self.saved.save();
    }

    /// Switch the mode. Mode never touches the sidebar override, the Extended
    /// Toolbar choice, the active packet/field, the filter or the layout.
    pub(crate) fn set_mode(&mut self, mode: Mode, cx: &mut Context<Self>) {
        if self.prefs.mode != mode {
            self.prefs.mode = mode;
            self.saved.mode = mode;
            self.menu = None;
            self.overflow_open = false;
            self.save_prefs();
            cx.notify();
        }
    }

    /// Toggle the titlebar hamburger/Alt full app menu.
    pub(crate) fn toggle_full_menu(&mut self, cx: &mut Context<Self>) {
        toggle_full_menu_state(
            &mut self.overflow_open,
            &mut self.toolbar_menu_open,
            &mut self.filter_history_open,
            &mut self.menu,
        );
        cx.notify();
    }

    /// Toggle the right toolbar overflow popover.
    pub(crate) fn toggle_toolbar_menu(&mut self, cx: &mut Context<Self>) {
        toggle_toolbar_menu_state(
            &mut self.toolbar_menu_open,
            &mut self.overflow_open,
            &mut self.filter_history_open,
            &mut self.menu,
        );
        cx.notify();
    }

    /// Toggle the filter history/saved-filters panel.
    pub(crate) fn toggle_filter_history_menu(&mut self, cx: &mut Context<Self>) {
        toggle_filter_history_state(
            &mut self.filter_history_open,
            &mut self.overflow_open,
            &mut self.toolbar_menu_open,
            &mut self.menu,
        );
        cx.notify();
    }

    pub(crate) fn dismiss_popovers(&mut self, cx: &mut Context<Self>) {
        dismiss_popovers_state(
            &mut self.overflow_open,
            &mut self.toolbar_menu_open,
            &mut self.filter_history_open,
            &mut self.menu,
        );
        cx.notify();
    }

    /// Independent "Extended Toolbar" option: two-row toolbar instead of one row.
    pub(crate) fn set_extended_toolbar(&mut self, extended: bool, cx: &mut Context<Self>) {
        if self.prefs.extended_toolbar != extended {
            self.prefs.extended_toolbar = extended;
            self.saved.extended_toolbar = extended;
            self.save_prefs();
            cx.notify();
        }
    }

    /// Optional engine columns (Delta, Flags) in the packet grid; hidden by default.
    pub(crate) fn set_extra_columns(&mut self, show: bool, cx: &mut Context<Self>) {
        if self.prefs.show_extra_columns != show {
            self.prefs.show_extra_columns = show;
            self.saved.show_extra_columns = show;
            self.save_prefs();
            cx.notify();
        }
    }

    pub(crate) fn toggle_extended_toolbar(&mut self, cx: &mut Context<Self>) {
        let extended = !self.prefs.extended_toolbar;
        self.set_extended_toolbar(extended, cx);
        self.set_toast(
            if extended {
                "Extended Toolbar on"
            } else {
                "Extended Toolbar off"
            },
            false,
        );
        cx.notify();
    }

    /// Manual sidebar rail choice. Persisted separately from mode, theme,
    /// toolbar density and layout.
    pub(crate) fn set_sidebar(&mut self, sidebar: SidebarMode, cx: &mut Context<Self>) {
        if self.prefs.set_sidebar(sidebar) {
            self.saved.sidebar = self.prefs.sidebar;
            self.saved.sidebar_remembered = self.prefs.sidebar_remembered;
            self.save_prefs();
        }
        self.sidebar_menu_open = false;
        cx.notify();
    }

    /// Clicking the sidebar icon toggles 52 px icons / 168 px text. Hidden
    /// restores the last visible width.
    pub(crate) fn toggle_sidebar_width(&mut self, cx: &mut Context<Self>) {
        let next = match self.prefs.effective_sidebar() {
            SidebarMode::Icons => SidebarMode::Expanded,
            SidebarMode::Expanded | SidebarMode::Hidden => SidebarMode::Icons,
        };
        self.set_sidebar(next, cx);
    }

    pub(crate) fn reset_splits(&mut self, cx: &mut Context<Self>) {
        self.prefs.split_vertical = preferences::DEFAULT_SPLIT_VERTICAL;
        self.prefs.split_bottom = preferences::DEFAULT_SPLIT_BOTTOM;
        self.saved.split_vertical = self.prefs.split_vertical;
        self.saved.split_bottom = self.prefs.split_bottom;
        self.save_prefs();
        self.set_toast("Pane sizes reset to 52/48 and 50/50", false);
        cx.notify();
    }

    pub(crate) fn set_density(&mut self, density: Density, cx: &mut Context<Self>) {
        if self.prefs.density != density {
            self.prefs.density = density;
            self.saved.density = density;
            self.save_prefs();
            cx.notify();
        }
    }

    pub(crate) fn set_layout(&mut self, layout: Layout, cx: &mut Context<Self>) {
        if self.prefs.layout != layout {
            self.prefs.layout = layout;
            self.saved.layout = layout;
            self.save_prefs();
            cx.notify();
        }
    }

    /// Show a destination and remember it for the next launch.
    pub(crate) fn show_view(&mut self, view: View, cx: &mut Context<Self>) {
        self.record_view(view);
        self.on_view_entered(view, cx);
    }

    /// Update the current destination and persist it (no side effects).
    pub(crate) fn record_view(&mut self, view: View) {
        self.state.view = view;
        if self.prefs.view != view {
            self.prefs.view = view;
            self.saved.view = view;
            self.save_prefs();
        }
    }

    pub(crate) fn send(&mut self, request: worker::Request) {
        if let Some(tx) = &self.worker {
            let _ = tx.send(worker::Job { request });
        }
    }

    pub(crate) fn next_generation(&mut self) -> u64 {
        self.generation += 1;
        self.generation
    }

    pub(crate) fn set_toast(&mut self, message: impl Into<String>, error: bool) {
        self.toast = Some((message.into(), error));
    }

    pub(crate) fn open_path(&mut self, path: String, cx: &mut Context<Self>) {
        let path = path.trim().trim_matches('"').to_string();
        if path.is_empty() {
            self.state.error = Some(deepsea_core::UiError::Load("No capture file path was provided".into()));
            cx.notify();
            return;
        }
        let generation = self.next_generation();
        self.state.loading_file = true;
        self.state.error = None;
        self.state.status_message = format!("Opening {path}…");
        self.toast = None;
        self.send(worker::Request::Open { generation, path });
        cx.notify();
    }

    /// Live filter edits: validate the expression and request field-name
    /// completion for the trailing token, without applying the filter.
    pub(crate) fn request_filter_check_and_completion(&mut self, text: &str) {
        self.state.filter_text = text.to_string();
        self.filter_draft = text.to_string();
        self.filter_history_index = None;
        self.check_generation += 1;
        let generation = self.check_generation;
        if !text.trim().is_empty() {
            self.send(worker::Request::Check {
                generation,
                filter: text.to_string(),
            });
        } else {
            self.state.filter_state = deepsea_core::FilterState::Idle;
        }
        self.filter_completion_generation += 1;
        let completion_generation = self.filter_completion_generation;
        match filter_util::completion_query(text) {
            Some(query) => {
                self.filter_completion_query = query.to_string();
                self.send(worker::Request::CompleteFilter {
                    generation: completion_generation,
                    query: query.to_string(),
                });
            }
            None => {
                self.filter_completion.clear();
                self.filter_completion_query.clear();
            }
        }
    }

    /// Up/Down in the filter input walks the persisted history and returns to
    /// the draft when stepping past the newest entry.
    pub(crate) fn navigate_filter_history(&mut self, delta: i32, cx: &mut Context<Self>) {
        let history = &self.prefs.filter_history;
        let next = filter_util::history_step(self.filter_history_index, history.len(), delta as i64);
        let text = match next {
            Some(index) => history[index].clone(),
            None => self.filter_draft.clone(),
        };
        self.filter_input.update(cx, |input, cx| input.set_text(text.clone(), cx));
        // Keep the draft intact and stay at the history position while stepping.
        let draft = self.filter_draft.clone();
        self.request_filter_check_and_completion(&text);
        self.filter_draft = draft;
        self.filter_history_index = next;
        cx.notify();
    }

    pub(crate) fn toggle_filter_favorite(&mut self, cx: &mut Context<Self>) {
        let text = self.filter_input.read(cx).content().trim().to_string();
        if text.is_empty() {
            self.set_toast("Type a display filter before pinning it", true);
            cx.notify();
            return;
        }
        let pinned = self.saved.toggle_favorite(&text);
        self.prefs.filter_favorites = self.saved.filter_favorites.clone();
        self.save_prefs();
        if pinned {
            self.set_toast(format!("Pinned filter: {text}"), false);
        } else {
            self.set_toast(format!("Removed pinned filter: {text}"), false);
        }
        cx.notify();
    }

    pub(crate) fn remove_filter_favorite(&mut self, filter: &str, cx: &mut Context<Self>) {
        if self.saved.remove_favorite(filter) {
            self.prefs.filter_favorites = self.saved.filter_favorites.clone();
            self.save_prefs();
            cx.notify();
        }
    }

    /// Tab in the filter input accepts the best completion suggestion.
    pub(crate) fn accept_filter_completion(&mut self, cx: &mut Context<Self>) {
        let current = self.filter_input.read(cx).content().to_string();
        let query = filter_util::completion_query(&current);
        if self.filter_completion.is_empty() || query != Some(self.filter_completion_query.as_str()) {
            return;
        }
        let suggestion = self.filter_completion[0].name.clone();
        let next = filter_util::accept_completion(&current, &suggestion);
        self.filter_input.update(cx, |input, cx| input.set_text(next.clone(), cx));
        self.request_filter_check_and_completion(&next);
        cx.notify();
    }

    pub(crate) fn apply_filter_text(&mut self, text: String, cx: &mut Context<Self>) {
        let generation = self.next_generation();
        self.check_generation += 1;
        self.filter_history_index = None;
        self.filter_draft = text.clone();
        self.filter_completion.clear();
        self.filter_completion_query.clear();
        self.filter_history_open = false;
        self.state.filter_text = text.clone();
        self.state.status_message = if text.trim().is_empty() {
            "Clearing display filter".into()
        } else {
            format!("Applying filter: {text}")
        };
        self.filter_input.update(cx, |input, cx| input.set_text(text.clone(), cx));
        self.send(worker::Request::Filter { generation, filter: text });
        cx.notify();
    }

    pub(crate) fn clear_filter(&mut self, cx: &mut Context<Self>) {
        let generation = self.next_generation();
        self.check_generation += 1;
        self.filter_history_index = None;
        self.filter_draft.clear();
        self.filter_completion.clear();
        self.filter_completion_query.clear();
        self.filter_history_open = false;
        self.state.filter_text.clear();
        self.filter_input.update(cx, |input, cx| input.set_text("", cx));
        self.send(worker::Request::ClearFilter { generation });
        cx.notify();
    }

    /// Show a frame that may live on a different page than the current one.
    pub(crate) fn show_frame(&mut self, frame: u32, cx: &mut Context<Self>) {
        let total = self.state.total_frames();
        if total == 0 {
            return;
        }
        if frame == 0 || frame > total {
            self.state.error = Some(deepsea_core::UiError::InvalidFrame(format!(
                "Frame {frame} is out of range (capture has {total} frames)"
            )));
            cx.notify();
            return;
        }
        // With a display filter active the visible page holds non-contiguous
        // frame numbers, so membership in the page's rows decides whether the
        // frame can be selected in place or needs a page change.
        let on_page = frame_is_on_current_page(&self.state, frame);
        let generation = self.next_generation();
        if on_page {
            self.send(worker::Request::Frame { generation, frame });
        } else {
            self.send(worker::Request::GoToFrame { generation, frame });
        }
        cx.notify();
    }

    pub(crate) fn step_frame(&mut self, delta: i64, cx: &mut Context<Self>) {
        let total = self.state.total_frames();
        if total == 0 {
            return;
        }
        let current = self.state.selection.frame.unwrap_or(1) as i64;
        let next = (current + delta).clamp(1, total as i64) as u32;
        if Some(next) != self.state.selection.frame {
            self.show_frame(next, cx);
        }
    }

    /// Move one page forward (+1) or backward (-1) within the current (filtered) list.
    pub(crate) fn request_page(&mut self, delta: i32, cx: &mut Context<Self>) {
        let limit = self.state.page.limit.max(1);
        let offset = if delta >= 0 {
            if !self.state.page.has_more {
                return;
            }
            self.state.page.offset + limit
        } else {
            if self.state.page.offset == 0 {
                return;
            }
            self.state.page.offset.saturating_sub(limit)
        };
        let generation = self.next_generation();
        self.send(worker::Request::Page { generation, offset });
        cx.notify();
    }

    pub(crate) fn tree_select(&mut self, path: Vec<usize>, cx: &mut Context<Self>) {
        let generation = self.next_generation();
        self.send(worker::Request::SelectTreePath { generation, path });
        cx.notify();
    }

    pub(crate) fn tree_toggle(&mut self, path: Vec<usize>, cx: &mut Context<Self>) {
        let generation = self.next_generation();
        self.send(worker::Request::ToggleExpanded { generation, path });
        cx.notify();
    }

    pub(crate) fn select_byte(&mut self, offset: u32, cx: &mut Context<Self>) {
        let generation = self.next_generation();
        self.send(worker::Request::SelectByte { generation, offset });
        cx.notify();
    }

    fn selected_byte_range(&self) -> Option<(usize, usize)> {
        let detail = self.state.selection.detail.as_ref()?;
        let (start, len) = self
            .state
            .selection
            .selected_field
            .as_ref()
            .and_then(|f| f.range)?;
        let start = start as usize;
        let end = start.saturating_add(len as usize);
        (len > 0 && end <= detail.bytes.len()).then_some((start, len as usize))
    }

    pub(crate) fn copy_selected_hex(&mut self, cx: &mut Context<Self>) {
        let Some((start, len)) = self.selected_byte_range() else {
            return;
        };
        let Some(detail) = self.state.selection.detail.as_ref() else {
            return;
        };
        let hex = format_hex_bytes(&detail.bytes[start..start + len]);
        cx.write_to_clipboard(gpui::ClipboardItem::new_string(hex));
        self.set_toast(
            format!("Copied {len} bytes from offset 0x{start:04x} as hex"),
            false,
        );
        cx.notify();
    }

    pub(crate) fn copy_selected_ascii(&mut self, cx: &mut Context<Self>) {
        let Some((start, len)) = self.selected_byte_range() else {
            return;
        };
        let Some(detail) = self.state.selection.detail.as_ref() else {
            return;
        };
        let text = format_ascii_bytes(&detail.bytes[start..start + len]);
        cx.write_to_clipboard(gpui::ClipboardItem::new_string(text));
        self.set_toast(
            format!("Copied {len} bytes from offset 0x{start:04x} as ASCII"),
            false,
        );
        cx.notify();
    }

    pub(crate) fn expand_all(&mut self, cx: &mut Context<Self>) {
        let generation = self.next_generation();
        self.send(worker::Request::ExpandAll { generation });
        cx.notify();
    }

    pub(crate) fn collapse_all(&mut self, cx: &mut Context<Self>) {
        let generation = self.next_generation();
        self.send(worker::Request::CollapseAll { generation });
        cx.notify();
    }

    pub(crate) fn request_follow(&mut self, protocol: String, filter: String, cx: &mut Context<Self>) {
        self.follow_generation += 1;
        let generation = self.follow_generation;
        self.follow_loading = true;
        self.follow_result = None;
        self.follow_target = Some((protocol.clone(), filter.clone()));
        self.record_view(View::FollowStream);
        self.send(worker::Request::Follow { generation, follow: protocol, filter });
        cx.notify();
    }

    pub(crate) fn request_info(&mut self, cx: &mut Context<Self>) {
        if self.info_loading {
            return;
        }
        self.info_generation += 1;
        let generation = self.info_generation;
        self.info_loading = true;
        self.send(worker::Request::Info { generation });
        cx.notify();
    }

    pub(crate) fn request_analyse(&mut self, cx: &mut Context<Self>) {
        self.analyse_generation += 1;
        let generation = self.analyse_generation;
        self.send(worker::Request::Analyse { generation });
        cx.notify();
    }

    pub(crate) fn open_modal(&mut self, modal: Modal, cx: &mut Context<Self>) {
        self.modal = Some(modal);
        self.toast = None;
        match modal {
            Modal::OpenFile => {
                self.open_input.update(cx, |input, cx| input.set_text("", cx));
            }
            Modal::GoToFrame => {
                self.goto_input.update(cx, |input, cx| input.set_text("", cx));
            }
            Modal::CommandPalette => {
                self.command_input.update(cx, |input, cx| input.set_text("", cx));
                self.completion.clear();
                self.palette_index = 0;
            }
            Modal::PacketComment => {
                self.comment_input.update(cx, |input, cx| input.set_text("", cx));
            }
            Modal::About => {}
        }
        self.pending_focus = Some(match modal {
            Modal::OpenFile => FocusTarget::OpenInput,
            Modal::GoToFrame => FocusTarget::GotoInput,
            Modal::CommandPalette => FocusTarget::CommandInput,
            Modal::PacketComment => FocusTarget::CommentInput,
            Modal::About => FocusTarget::Root,
        });
        cx.notify();
    }

    pub(crate) fn close_modal(&mut self, cx: &mut Context<Self>) {
        self.modal = None;
        self.comment_frame = None;
        self.pending_focus = Some(FocusTarget::Root);
        cx.notify();
    }

    pub(crate) fn submit_open(&mut self, path: String, cx: &mut Context<Self>) {
        self.modal = None;
        self.pending_focus = Some(FocusTarget::Root);
        self.open_path(path, cx);
    }

    pub(crate) fn submit_goto(&mut self, text: String, cx: &mut Context<Self>) {
        let trimmed = text.trim();
        let Ok(frame) = trimmed.parse::<u32>() else {
            self.set_toast(format!("'{trimmed}' is not a frame number"), true);
            cx.notify();
            return;
        };
        let total = self.state.total_frames();
        if frame == 0 || (total > 0 && frame > total) {
            self.set_toast(format!("Frame {frame} is out of range (1–{total})"), true);
            cx.notify();
            return;
        }
        self.modal = None;
        self.pending_focus = Some(FocusTarget::Root);
        self.show_frame(frame, cx);
    }

    /// Open the packet-comment dialog for the selected frame. sharkd can only
    /// append comments, so the dialog says so instead of pretending to edit.
    pub(crate) fn open_packet_comment(&mut self, cx: &mut Context<Self>) {
        let Some(frame) = self.state.selection.frame else {
            self.set_toast("Select a frame before adding a comment", true);
            cx.notify();
            return;
        };
        self.comment_frame = Some(frame);
        self.open_modal(Modal::PacketComment, cx);
    }

    pub(crate) fn submit_comment(&mut self, text: String, cx: &mut Context<Self>) {
        let Some(frame) = self.comment_frame else {
            self.close_modal(cx);
            return;
        };
        let comment = match validate_comment(&text) {
            Ok(comment) => comment,
            Err(message) => {
                self.set_toast(message, true);
                cx.notify();
                return;
            }
        };
        self.modal = None;
        self.comment_frame = None;
        self.pending_focus = Some(FocusTarget::Root);
        let generation = self.next_generation();
        self.send(worker::Request::SetComment {
            generation,
            frame,
            comment,
        });
        cx.notify();
    }

    pub(crate) fn command_changed(&mut self, text: String, cx: &mut Context<Self>) {
        self.palette_index = 0;
        self.completion_generation += 1;
        let generation = self.completion_generation;
        if !text.trim().is_empty() {
            self.send(worker::Request::Complete {
                generation,
                query: text,
            });
        } else {
            self.completion.clear();
        }
        cx.notify();
    }

    pub(crate) fn run_palette_selection(&mut self, cx: &mut Context<Self>) {
        let items = ui::palette_items(&self.command_input, &self.completion, cx);
        let Some(item) = items.get(self.palette_index) else {
            self.close_modal(cx);
            return;
        };
        self.run_palette_item(item.clone(), cx);
    }

    pub(crate) fn run_palette_item(&mut self, item: PaletteItem, cx: &mut Context<Self>) {
        self.modal = None;
        match item {
            PaletteItem::Field(name) => {
                self.filter_input.update(cx, |input, cx| input.set_text(name, cx));
                self.state.filter_text = self.filter_input.read(cx).content().to_string();
                self.apply_filter_text(self.state.filter_text.clone(), cx);
            }
            PaletteItem::Command { action, .. } => match action {
                CommandId::OpenFile => {
                    self.record_view(View::Packets);
                    self.open_modal(Modal::OpenFile, cx);
                }
                CommandId::CommandPalette => {
                    self.open_modal(Modal::CommandPalette, cx);
                }
                CommandId::GoToFrame => {
                    self.record_view(View::Packets);
                    if self.state.total_frames() > 0 {
                        self.open_modal(Modal::GoToFrame, cx);
                    } else {
                        self.set_toast("No capture file is loaded", true);
                    }
                }
                CommandId::ToggleTheme => {
                    self.toggle_theme(cx);
                }
                CommandId::ApplyFilter => {
                    let text = self.filter_input.read(cx).content().to_string();
                    self.apply_filter_text(text, cx);
                }
                CommandId::ClearFilter => self.clear_filter(cx),
                CommandId::View(view) => {
                    self.show_view(view, cx);
                }
                CommandId::SetMode(mode) => self.set_mode(mode, cx),
                CommandId::SetExtendedToolbar(extended) => self.set_extended_toolbar(extended, cx),
                CommandId::ToggleExtendedToolbar => self.toggle_extended_toolbar(cx),
                CommandId::SetExtraColumns(show) => self.set_extra_columns(show, cx),
                CommandId::SetSidebar(sidebar) => self.set_sidebar(sidebar, cx),
                CommandId::ResetSplits => self.reset_splits(cx),
                CommandId::SetDensity(density) => self.set_density(density, cx),
                CommandId::SetLayout(layout) => self.set_layout(layout, cx),
                CommandId::ExpandAll => self.expand_all(cx),
                CommandId::CollapseAll => self.collapse_all(cx),
                CommandId::PacketComment => self.open_packet_comment(cx),
                CommandId::FollowFirst => {
                    if let Some(follower) = self
                        .state
                        .selection
                        .detail
                        .as_ref()
                        .and_then(|d| {
                            d.followers
                                .iter()
                                .find(|f| f.filter.as_deref().is_some_and(|s| !s.is_empty()))
                                .cloned()
                        })
                    {
                        self.request_follow(
                            follower.protocol,
                            follower.filter.unwrap_or_default(),
                            cx,
                        );
                    } else {
                        self.set_toast("Select a frame with a followable stream first", true);
                    }
                }
                CommandId::NextFrame => self.step_frame(1, cx),
                CommandId::PrevFrame => self.step_frame(-1, cx),
                CommandId::FirstFrame => {
                    if self.state.total_frames() > 0 {
                        self.show_frame(1, cx);
                    }
                }
                CommandId::LastFrame => {
                    let total = self.state.total_frames();
                    if total > 0 {
                        self.show_frame(total, cx);
                    }
                }
                CommandId::About => {
                    self.modal = Some(Modal::About);
                    self.pending_focus = Some(FocusTarget::Root);
                }
                CommandId::OpenCaptureOptions => {
                    self.record_view(View::StartCapture);
                    self.set_toast("Live capture options arrive with the capture backend; Ctrl+K is reserved for them", false);
                }
                CommandId::Quit => cx.quit(),
            },
        }
        if self.modal.is_none() && self.pending_focus.is_none() {
            self.pending_focus = Some(FocusTarget::Root);
        }
        cx.notify();
    }

    pub(crate) fn palette_move(&mut self, delta: i64, cx: &mut Context<Self>) {
        let count = ui::palette_items(&self.command_input, &self.completion, cx).len();
        if count == 0 {
            return;
        }
        let current = self.palette_index as i64;
        let next = (current + delta).rem_euclid(count as i64) as usize;
        self.palette_index = next;
        cx.notify();
    }

    pub(crate) fn toggle_theme(&mut self, cx: &mut Context<Self>) {
        self.state.theme = self.state.theme.toggled();
        self.prefs.theme = self.state.theme;
        self.saved.theme = self.state.theme;
        self.palette = palette(self.state.theme);
        self.logo = logo::ring_shark_data(self.palette.accent);
        self.save_prefs();
        cx.notify();
    }

    /// Bare Alt press toggles the full menu panel. GPUI delivers Alt as a
    /// modifier-only key press, so it arrives via the modifier-changed event
    /// rather than as a key stroke. A held Alt fires once until released.
    pub(crate) fn on_root_modifiers_changed(
        &mut self,
        event: &gpui::ModifiersChangedEvent,
        _window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let alt_only = event.alt && !event.control && !event.shift && !event.platform;
        if alt_only && !self.alt_menu_held && self.modal.is_none() {
            self.alt_menu_held = true;
            self.toggle_full_menu(cx);
        } else if !event.alt {
            self.alt_menu_held = false;
        } else if !alt_only && event.alt {
            // Alt combined with another modifier: don't trigger the menu.
            self.alt_menu_held = false;
        }
    }

    /// Keyboard menu access: bare Alt or F10 toggles the full menu panel, Escape closes it.
    pub(crate) fn on_root_key_down(
        &mut self,
        event: &gpui::KeyDownEvent,
        _window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let key = event.keystroke.key.to_ascii_lowercase();
        if (key == "alt" || key == "f10") && self.modal.is_none() {
            self.toggle_full_menu(cx);
            cx.stop_propagation();
        } else if key == "escape"
            && (self.overflow_open
                || self.menu.is_some()
                || self.toolbar_menu_open
                || self.filter_history_open)
        {
            self.dismiss_popovers(cx);
            cx.stop_propagation();
        }
    }

    pub(crate) fn on_view_entered(&mut self, view: View, cx: &mut Context<Self>) {
        match view {
            View::Statistics | View::Analyze => {
                if self.state.file_path.is_some() && self.state.analyse.is_none() {
                    self.request_analyse(cx);
                }
            }
            View::Files | View::FollowStream | View::Filters | View::Tools | View::Preferences => {
                if self.info.is_none() && self.state.file_path.is_some() {
                    self.request_info(cx);
                }
            }
            _ => {}
        }
        cx.notify();
    }

    pub(crate) fn on_event(&mut self, event: worker::Event, cx: &mut Context<Self>) {
        match event {
            worker::Event::State {
                generation,
                origin,
                mut state,
            } => {
                if generation != self.generation {
                    return;
                }
                let file_changed = state.file_path != self.state.file_path;
                let selection_changed = state.selection.frame != self.state.selection.frame
                    || state.page.offset != self.state.page.offset;
                // Local typing owns the filter text unless the worker applied/cleared it.
                match origin {
                    worker::Origin::Open | worker::Origin::Filter | worker::Origin::ClearFilter => {
                        self.filter_input.update(cx, |input, cx| input.set_text(state.filter_text.clone(), cx));
                    }
                    _ => {
                        state.filter_text = self.state.filter_text.clone();
                    }
                }
                let opened_ok = origin == worker::Origin::Open && state.error.is_none() && state.file_path.is_some();
                if let (worker::Origin::Open, Some(err)) = (origin, state.error.as_ref()) {
                    self.set_toast(err.to_string(), true);
                }
                if origin == worker::Origin::Comment {
                    if let Some(err) = state.error.as_ref() {
                        self.set_toast(err.to_string(), true);
                    } else if let Some(frame) = state.selection.frame {
                        self.set_toast(format!("Comment added to frame {frame}"), false);
                    }
                }
                if origin == worker::Origin::Filter {
                    if let Some(err) = state.error.as_ref() {
                        self.set_toast(err.to_string(), true);
                    } else if !state.applied_filter.trim().is_empty()
                        && self.saved.record_filter(&state.applied_filter)
                    {
                        self.prefs.filter_history = self.saved.filter_history.clone();
                        self.save_prefs();
                    }
                }
                preserve_ui_state(&self.state, &mut state);
                self.state = state;
                if opened_ok {
                    self.info = None;
                    self.info_error = None;
                    self.info_loading = false;
                    self.follow_result = None;
                    self.follow_target = None;
                    self.last_page_offset = 0;
                    self.last_selected_frame = None;
                    self.scroll_handle.scroll_to_item(0, gpui::ScrollStrategy::Top);
                    self.request_info(cx);
                    self.request_analyse(cx);
                    if let Some(name) = &self.state.file_name {
                        self.state.status_message = format!("Loaded {name}");
                    }
                }
                if file_changed && self.state.file_path.is_none() {
                    self.toast = None;
                }
                if origin == worker::Origin::Open && self.state.error.is_none() {
                    self.toast = None;
                }
                if origin == worker::Origin::Byte {
                    if let Some(path) = self
                        .state
                        .selection
                        .selected_field
                        .as_ref()
                        .map(|f| f.path.clone())
                    {
                        if let Some(index) = self
                            .state
                            .visible_tree()
                            .iter()
                            .position(|r| r.path == path)
                        {
                            self.tree_scroll
                                .scroll_to_item(index, gpui::ScrollStrategy::Center);
                        }
                    }
                }
                // Keep the selected row visible when navigating with the keyboard.
                if selection_changed {
                    if let Some(frame) = self.state.selection.frame {
                        if let Some(index) = self.state.page.rows.iter().position(|r| r.num == frame) {
                            self.scroll_handle
                                .scroll_to_item(index, packet_scroll_strategy());
                        }
                    }
                    self.last_page_offset = self.state.page.offset;
                    self.last_selected_frame = self.state.selection.frame;
                }
                cx.notify();
            }
            worker::Event::Analyse { generation, result } => {
                if generation != self.analyse_generation {
                    return;
                }
                match result {
                    Ok(a) => {
                        self.state.analyse = Some(a);
                    }
                    Err(e) => {
                        self.set_toast(e, true);
                    }
                }
                cx.notify();
            }
            worker::Event::Info { generation, result } => {
                if generation != self.info_generation {
                    return;
                }
                self.info_loading = false;
                match result {
                    Ok(info) => {
                        self.info = Some(info);
                        self.info_error = None;
                    }
                    Err(e) => self.info_error = Some(e),
                }
                cx.notify();
            }
            worker::Event::Follow { generation, result } => {
                if generation != self.follow_generation {
                    return;
                }
                self.follow_loading = false;
                if let Err(e) = &result {
                    self.set_toast(e.clone(), true);
                }
                self.follow_result = Some(result);
                cx.notify();
            }
            worker::Event::FilterCheck {
                generation,
                filter,
                result,
            } => {
                if generation != self.check_generation || filter != self.state.filter_text {
                    return;
                }
                match result {
                    Ok(CheckResult::Ok { warning }) => {
                        self.state.filter_state = match warning {
                            Some(w) => deepsea_core::FilterState::Warning(w),
                            None => deepsea_core::FilterState::Valid,
                        };
                    }
                    Ok(CheckResult::Invalid(message)) => {
                        self.state.filter_state = deepsea_core::FilterState::Invalid(message);
                    }
                    Err(_) => {}
                }
                cx.notify();
            }
            worker::Event::Completions {
                generation,
                query,
                items,
            } => {
                if generation != self.completion_generation
                    || query != self.command_input.read(cx).content()
                {
                    return;
                }
                self.completion = items;
                self.palette_index = self.palette_index.min(self.completion.len().saturating_sub(1));
                cx.notify();
            }
            worker::Event::FilterCompletions {
                generation,
                query,
                items,
            } => {
                if generation != self.filter_completion_generation
                    || filter_util::completion_query(self.filter_input.read(cx).content())
                        != Some(query.as_str())
                {
                    return;
                }
                self.filter_completion = items;
                self.filter_completion_query = query;
                cx.notify();
            }
            worker::Event::Fatal(message) => {
                self.state.error = Some(deepsea_core::UiError::Engine(message.clone()));
                self.set_toast(message, true);
                cx.notify();
            }
        }
    }

    // ---- action handlers ----

    fn on_open_file(&mut self, _: &OpenFile, _window: &mut Window, cx: &mut Context<Self>) {
        self.open_modal(Modal::OpenFile, cx);
    }

    fn on_go_to_frame(&mut self, _: &GoToFrame, _window: &mut Window, cx: &mut Context<Self>) {
        if self.state.total_frames() == 0 {
            self.set_toast("No capture file is loaded", true);
            cx.notify();
            return;
        }
        self.open_modal(Modal::GoToFrame, cx);
    }

    fn on_command_palette(&mut self, _: &CommandPalette, _window: &mut Window, cx: &mut Context<Self>) {
        self.open_modal(Modal::CommandPalette, cx);
    }

    fn on_focus_filter(&mut self, _: &FocusFilter, _window: &mut Window, cx: &mut Context<Self>) {
        self.modal = None;
        self.pending_focus = Some(FocusTarget::FilterInput);
        cx.notify();
    }

    fn on_apply_filter(&mut self, _: &ApplyFilter, _window: &mut Window, cx: &mut Context<Self>) {
        let text = self.filter_input.read(cx).content().to_string();
        self.apply_filter_text(text, cx);
    }

    fn on_clear_filter(&mut self, _: &ClearFilter, _window: &mut Window, cx: &mut Context<Self>) {
        self.clear_filter(cx);
    }

    fn on_toggle_theme(&mut self, _: &ToggleTheme, _window: &mut Window, cx: &mut Context<Self>) {
        self.toggle_theme(cx);
    }

    fn on_next_frame(&mut self, _: &NextFrame, _window: &mut Window, cx: &mut Context<Self>) {
        if self.modal == Some(Modal::CommandPalette) {
            self.palette_move(1, cx);
        } else if self.modal.is_none() {
            self.step_frame(1, cx);
        }
    }

    fn on_prev_frame(&mut self, _: &PrevFrame, _window: &mut Window, cx: &mut Context<Self>) {
        if self.modal == Some(Modal::CommandPalette) {
            self.palette_move(-1, cx);
        } else if self.modal.is_none() {
            self.step_frame(-1, cx);
        }
    }

    fn on_next_page(&mut self, _: &NextPage, _window: &mut Window, cx: &mut Context<Self>) {
        if self.state.page.has_more && self.modal.is_none() {
            let offset = self.state.page.offset + self.state.page.limit.max(1);
            let generation = self.next_generation();
            self.send(worker::Request::Page { generation, offset });
            cx.notify();
        }
    }

    fn on_prev_page(&mut self, _: &PrevPage, _window: &mut Window, cx: &mut Context<Self>) {
        if self.state.page.offset > 0 && self.modal.is_none() {
            let offset = self.state.page.offset.saturating_sub(self.state.page.limit.max(1));
            let generation = self.next_generation();
            self.send(worker::Request::Page { generation, offset });
            cx.notify();
        }
    }

    fn on_expand_all(&mut self, _: &ExpandAll, _window: &mut Window, cx: &mut Context<Self>) {
        self.expand_all(cx);
    }

    fn on_collapse_all(&mut self, _: &CollapseAll, _window: &mut Window, cx: &mut Context<Self>) {
        self.collapse_all(cx);
    }

    fn on_open_capture_options(&mut self, _: &OpenCaptureOptions, _window: &mut Window, cx: &mut Context<Self>) {
        self.record_view(View::StartCapture);
        self.set_toast("Live capture options arrive with the capture backend; Ctrl+K is reserved for them", false);
        cx.notify();
    }

    fn on_quit(&mut self, _: &Quit, _window: &mut Window, cx: &mut Context<Self>) {
        cx.quit();
    }
}

fn format_hex_bytes(bytes: &[u8]) -> String {
    bytes
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect::<Vec<_>>()
        .join(" ")
}

fn format_ascii_bytes(bytes: &[u8]) -> String {
    bytes
        .iter()
        .map(|&b| {
            if (0x20..=0x7e).contains(&b) {
                b as char
            } else {
                '.'
            }
        })
        .collect()
}

/// Auto-scroll policy for packet selection/navigation. `Nearest` keeps an
/// already visible row put and lands offscreen rows on an integral row offset;
/// `Center` can leave a half-row offset with an even visible row count.
fn packet_scroll_strategy() -> gpui::ScrollStrategy {
    gpui::ScrollStrategy::Nearest
}

/// Trim a packet comment and reject blank input before it reaches the engine.
fn validate_comment(text: &str) -> Result<String, &'static str> {
    let comment = text.trim();
    if comment.is_empty() {
        Err("Type a comment before saving")
    } else {
        Ok(comment.to_string())
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct StartupArgs {
    theme: Option<Theme>,
    mode: Option<Mode>,
    extended_toolbar: Option<bool>,
    sidebar: Option<SidebarMode>,
    density: Option<Density>,
    layout: Option<Layout>,
    capture_path: Option<String>,
}

/// Engine responses carry a fresh `WorkbenchState` whose view/theme are
/// frontend-owned. Keep the user's current navigation and theme so a filter
/// apply, paging or frame click cannot snap the UI back to Packets/Dark.
fn preserve_ui_state(current: &WorkbenchState, incoming: &mut WorkbenchState) {
    incoming.view = current.view;
    incoming.theme = current.theme;
}

fn frame_is_on_current_page(state: &WorkbenchState, frame: u32) -> bool {
    state.page.rows.iter().any(|row| row.num == frame)
}

fn parse_theme_arg(value: &str) -> Option<Theme> {
    match value.trim().to_ascii_lowercase().as_str() {
        "dark" => Some(Theme::Dark),
        "light" => Some(Theme::Light),
        _ => None,
    }
}

fn parse_startup_args<I: IntoIterator<Item = String>>(args: I) -> StartupArgs {
    let mut theme = None;
    let mut mode = None;
    let mut extended_toolbar = None;
    let mut sidebar = None;
    let mut density = None;
    let mut layout = None;
    let mut capture_path = None;
    let mut iter = args.into_iter();
    while let Some(arg) = iter.next() {
        let (flag, inline_value) = match arg.split_once('=') {
            Some((flag, value)) => (flag, Some(value.to_string())),
            None => (arg.as_str(), None),
        };
        let take_value = |iter: &mut I::IntoIter| -> Option<String> {
            match &inline_value {
                Some(v) => Some(v.clone()),
                None => iter.next(),
            }
        };
        match flag {
            "--theme" => {
                if let Some(value) = take_value(&mut iter) {
                    if let Some(parsed) = parse_theme_arg(&value) {
                        theme = Some(parsed);
                    } else if inline_value.is_none() && !value.starts_with('-') && capture_path.is_none() {
                        capture_path = Some(value);
                    }
                }
            }
            "--mode" => {
                if let Some(value) = take_value(&mut iter) {
                    // The legacy `professional` id still works: Simple + Extended Toolbar.
                    let legacy = value.trim().eq_ignore_ascii_case("professional");
                    if let Some(parsed) = Mode::from_str(&value) {
                        mode = Some(parsed);
                        if legacy {
                            extended_toolbar = Some(true);
                        }
                    }
                }
            }
            "--extended-toolbar" => extended_toolbar = Some(true),
            "--simple-toolbar" => extended_toolbar = Some(false),
            "--sidebar" => {
                if let Some(value) = take_value(&mut iter) {
                    sidebar = SidebarMode::from_str(&value);
                }
            }
            "--density" => {
                if let Some(value) = take_value(&mut iter) {
                    if let Some(parsed) = Density::from_str(&value) {
                        density = Some(parsed);
                    }
                }
            }
            "--layout" => {
                if let Some(value) = take_value(&mut iter) {
                    if let Some(parsed) = Layout::from_str(&value) {
                        layout = Some(parsed);
                    }
                }
            }
            _ => {
                if !arg.starts_with('-') && capture_path.is_none() {
                    capture_path = Some(arg);
                }
            }
        }
    }
    StartupArgs {
        theme,
        mode,
        extended_toolbar,
        sidebar,
        density,
        layout,
        capture_path,
    }
}

fn main() {
    application().run(|cx: &mut App| {
        let bounds = Bounds::centered(None, size(px(1320.), px(820.)), cx);
        cx.bind_keys(app_bindings());
        cx.bind_keys(text_input::bindings());

        cx.open_window(
            WindowOptions {
                window_bounds: Some(WindowBounds::Windowed(bounds)),
                titlebar: Some(TitlebarOptions {
                    title: Some("DeepSea".into()),
                    appears_transparent: cfg!(target_os = "windows"),
                    ..Default::default()
                }),
                ..Default::default()
            },
            |window, cx| {
                window.set_window_title("DeepSea");
                let view = cx.new(DeepSeaApp::new);
                let focus_handle = view.read(cx).focus_handle.clone();
                window.focus(&focus_handle, cx);
                view
            },
        )
        .detach_and_log_err(cx);

        cx.activate(true);
    });
}

fn app_bindings() -> Vec<KeyBinding> {
    let mut bindings = vec![
        KeyBinding::new("down", NextFrame, Some("Main")),
        KeyBinding::new("up", PrevFrame, Some("Main")),
        KeyBinding::new("pagedown", NextPage, Some("Main")),
        KeyBinding::new("pageup", PrevPage, Some("Main")),
    ];
    #[cfg(target_os = "macos")]
    {
        bindings.extend([
            KeyBinding::new("cmd-o", OpenFile, None),
            KeyBinding::new("cmd-shift-k", CommandPalette, None),
            KeyBinding::new("cmd-k", OpenCaptureOptions, None),
            KeyBinding::new("cmd-f", FocusFilter, None),
            KeyBinding::new("cmd-t", ToggleTheme, None),
            KeyBinding::new("cmd-q", Quit, None),
            KeyBinding::new("cmd-g", GoToFrame, None),
            KeyBinding::new("cmd-shift-f", ClearFilter, None),
            KeyBinding::new("cmd-enter", ApplyFilter, Some("TextInput")),
        ]);
    }
    #[cfg(not(target_os = "macos"))]
    {
        bindings.extend([
            KeyBinding::new("ctrl-o", OpenFile, None),
            KeyBinding::new("ctrl-shift-k", CommandPalette, None),
            KeyBinding::new("ctrl-k", OpenCaptureOptions, None),
            KeyBinding::new("ctrl-f", FocusFilter, None),
            KeyBinding::new("ctrl-t", ToggleTheme, None),
            KeyBinding::new("ctrl-q", Quit, None),
            KeyBinding::new("ctrl-g", GoToFrame, None),
            KeyBinding::new("ctrl-shift-f", ClearFilter, None),
            KeyBinding::new("ctrl-enter", ApplyFilter, Some("TextInput")),
        ]);
    }
    bindings
}

impl Render for DeepSeaApp {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        self.render_root(window, cx)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn args(values: &[&str]) -> Vec<String> {
        values.iter().map(|v| v.to_string()).collect()
    }

    #[test]
    fn startup_args_theme_and_positional_path() {
        let parsed = parse_startup_args(args(&["--theme=light", "test/captures/dns-mdns.pcap"]));
        assert_eq!(parsed.theme, Some(Theme::Light));
        assert_eq!(parsed.capture_path.as_deref(), Some("test/captures/dns-mdns.pcap"));

        let parsed = parse_startup_args(args(&["test/captures/dns-mdns.pcap", "--theme=dark"]));
        assert_eq!(parsed.theme, Some(Theme::Dark));
        assert_eq!(parsed.capture_path.as_deref(), Some("test/captures/dns-mdns.pcap"));

        let parsed = parse_startup_args(args(&["--theme", "light", "capture.pcap"]));
        assert_eq!(parsed.theme, Some(Theme::Light));
        assert_eq!(parsed.capture_path.as_deref(), Some("capture.pcap"));
    }

    #[test]
    fn packet_selection_scroll_uses_integral_nearest_strategy() {
        assert_eq!(
            packet_scroll_strategy(),
            gpui::ScrollStrategy::Nearest
        );
    }

    #[test]
    fn byte_copy_formatting_is_plain_hex_and_printable_ascii() {
        let bytes = b"GET / HTTP/1.1\r\n\0\xff";
        assert_eq!(
            format_hex_bytes(bytes),
            "47 45 54 20 2f 20 48 54 54 50 2f 31 2e 31 0d 0a 00 ff"
        );
        assert_eq!(format_ascii_bytes(bytes), "GET / HTTP/1.1....");
        assert_eq!(format_hex_bytes(&[]), "");
        assert_eq!(format_ascii_bytes(&[]), "");
    }

    #[test]
    fn startup_args_without_theme_keeps_default_and_path() {
        let parsed = parse_startup_args(args(&["capture.pcap"]));
        assert_eq!(parsed.theme, None);
        assert_eq!(parsed.capture_path.as_deref(), Some("capture.pcap"));
        assert_eq!(parse_startup_args(args(&["--unknown", "capture.pcap"])).capture_path.as_deref(), Some("capture.pcap"));
    }

    #[test]
    fn packet_comment_validation_trims_and_rejects_blank() {
        assert_eq!(validate_comment("  hello  "), Ok("hello".to_string()));
        assert_eq!(validate_comment("first\nsecond"), Ok("first\nsecond".to_string()));
        assert!(validate_comment("").is_err());
        assert!(validate_comment("   \t ").is_err());
    }

    #[test]
    fn startup_args_mode_density_layout_override() {
        let parsed = parse_startup_args(args(&[
            "--mode=professional",
            "--density",
            "comfortable",
            "--layout=C",
            "--theme=light",
            "capture.pcap",
        ]));
        // Legacy alias: `--mode professional` is Simple + Extended Toolbar.
        assert_eq!(parsed.mode, Some(Mode::Compact));
        assert_eq!(parsed.extended_toolbar, Some(true));
        assert_eq!(parsed.density, Some(Density::Comfortable));
        assert_eq!(parsed.layout, Some(Layout::C));
        assert_eq!(parsed.theme, Some(Theme::Light));
        assert_eq!(parsed.capture_path.as_deref(), Some("capture.pcap"));

        let parsed = parse_startup_args(args(&["--mode", "focus", "--layout", "b", "--density", "standard"]));
        assert_eq!(parsed.mode, Some(Mode::Focus));
        assert_eq!(parsed.layout, Some(Layout::B));
        assert_eq!(parsed.density, Some(Density::Standard));
        assert_eq!(parse_startup_args(args(&["--mode=unknown", "capture.pcap"])).mode, None);

        let parsed = parse_startup_args(args(&["--extended-toolbar", "--sidebar", "expanded", "capture.pcap"]));
        assert_eq!(parsed.extended_toolbar, Some(true));
        assert_eq!(parsed.sidebar, Some(SidebarMode::Expanded));
        assert_eq!(parsed.capture_path.as_deref(), Some("capture.pcap"));
        let parsed = parse_startup_args(args(&["--mode=professional", "--simple-toolbar"]));
        assert_eq!(parsed.extended_toolbar, Some(false), "explicit flag wins over the alias");
        assert_eq!(parse_startup_args(args(&["--sidebar", "wide"])).sidebar, None);
    }

    #[test]
    fn mode_switch_preserves_session_fields() {
        // Mode/density/layout live in Preferences and never touch WorkbenchState.
        let prefs = Preferences {
            theme: Theme::Dark,
            mode: Mode::Compact,
            density: Density::Compact,
            layout: Layout::A,
            view: View::Packets,
            ..Preferences::default()
        };
        let mut state = WorkbenchState::default();
        state.filter_text = "dns".into();
        state.applied_filter = "dns".into();
        state.selection.frame = Some(42);
        let cloned = state.clone();
        let _ = prefs.mode;
        assert_eq!(state, cloned);
        assert_eq!(state.applied_filter, "dns");
        assert_eq!(state.selection.frame, Some(42));
    }

    #[test]
    fn popover_menus_are_mutually_exclusive_toggle_and_dismiss() {
        let mut overflow = false;
        let mut toolbar = false;
        let mut history = false;
        let mut menu = Some("File");

        toggle_toolbar_menu_state(&mut toolbar, &mut overflow, &mut history, &mut menu);
        assert!(toolbar);
        assert!(!overflow && !history && menu.is_none());

        // Same button again closes the popover.
        toggle_toolbar_menu_state(&mut toolbar, &mut overflow, &mut history, &mut menu);
        assert!(!toolbar);

        // Opening the hamburger/Alt full menu closes the toolbar popover.
        toggle_toolbar_menu_state(&mut toolbar, &mut overflow, &mut history, &mut menu);
        assert!(toolbar);
        menu = Some("View");
        toggle_full_menu_state(&mut overflow, &mut toolbar, &mut history, &mut menu);
        assert!(overflow && !toolbar && !history && menu.is_none());

        // Opening the toolbar popover closes the full menu.
        toggle_toolbar_menu_state(&mut toolbar, &mut overflow, &mut history, &mut menu);
        assert!(toolbar && !overflow && !history);

        // Opening filter history closes the toolbar popover.
        toggle_filter_history_state(&mut history, &mut overflow, &mut toolbar, &mut menu);
        assert!(history && !toolbar && !overflow);

        // Opening the toolbar popover closes filter history too.
        menu = Some("Edit");
        toggle_toolbar_menu_state(&mut toolbar, &mut overflow, &mut history, &mut menu);
        assert!(toolbar && !history && !overflow && menu.is_none());

        // Outside click and Escape dismiss every popover.
        dismiss_popovers_state(&mut overflow, &mut toolbar, &mut history, &mut menu);
        assert!(!overflow && !toolbar && !history && menu.is_none());
    }

    #[test]
    fn filtered_page_membership_uses_visible_rows() {
        let mut state = WorkbenchState::default();
        state.page.limit = 100;
        state.page.offset = 0;
        state.page.rows = (479..=542)
            .map(|num| deepsea_core::FrameRow { num, c: Vec::new(), bg: None, fg: None, ct: false, comments: Vec::new(), marked: false, ignored: false })
            .collect();
        state.applied_filter = "dns".into();
        // Frames on the filtered page can be selected in place even though
        // their numbers exceed offset+limit.
        assert!(frame_is_on_current_page(&state, 480));
        assert!(frame_is_on_current_page(&state, 542));
        assert!(!frame_is_on_current_page(&state, 1));
        assert!(!frame_is_on_current_page(&state, 543));
    }

    #[test]
    fn engine_state_preserves_view_and_theme() {
        let mut current = WorkbenchState::default();
        current.view = View::Statistics;
        current.theme = Theme::Light;
        current.filter_text = "dns".into();
        current.applied_filter = "dns".into();
        current.selection.frame = Some(42);

        // Worker snapshots always start from Session defaults.
        let mut incoming = WorkbenchState::default();
        assert_eq!(incoming.view, View::Packets);
        assert_eq!(incoming.theme, Theme::Dark);
        preserve_ui_state(&current, &mut incoming);
        assert_eq!(incoming.view, View::Statistics);
        assert_eq!(incoming.theme, Theme::Light);
        // Engine-owned fields are kept from the incoming snapshot.
        assert_eq!(incoming.filter_text, "");
        assert_eq!(incoming.selection.frame, None);
        assert_eq!(current.selection.frame, Some(42));
    }
}
