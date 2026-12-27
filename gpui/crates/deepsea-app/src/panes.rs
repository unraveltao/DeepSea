//! Main content panes: packet list, protocol tree, hex bytes and the secondary
//! views (files, analysis, statistics, follow stream, honest placeholders).

use std::ops::Range;

use gpui::{
    AnyView, App, Context, FontWeight, IntoElement, SharedString, StatefulInteractiveElement,
    UniformListScrollHandle, Window, div, prelude::*, px, uniform_list,
};
use deepsea_core::{ColumnInfo, FilterState, FrameDetail, View, WorkbenchState};

use crate::ui::{button, icon_el};
use crate::preferences::{Density, Layout, Mode};
use crate::{DeepSeaApp, Modal};
use crate::theme;

const GRID_PAD_X: f32 = 8.;
const CELL_PAD_X: f32 = 8.;
const GRID_BORDER_W: f32 = 2.;
const INDICATOR_W: f32 = 44.;
const HEADER_H: f32 = 30.;
const PAGER_H: f32 = 30.;
const MIN_LOWER_H: f32 = 120.;
const MIN_SPLIT_VERTICAL: f32 = 0.25;
const MAX_SPLIT_VERTICAL: f32 = 0.8;
const LAYOUT_EPSILON_PX: f32 = 0.01;
const HEADER_FONT: f32 = 13.;
const BODY_FONT: f32 = 14.;
const PROTOCOL_W: f32 = 100.;
const BADGE_W: f32 = 72.;
const BADGE_H: f32 = 20.;

struct CellTooltip {
    text: SharedString,
    palette: theme::Palette,
}

impl gpui::Render for CellTooltip {
    fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
        let p = self.palette;
        div()
            .max_w(px(560.))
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

fn cell_tooltip(
    text: SharedString,
    palette: theme::Palette,
) -> impl Fn(&mut Window, &mut App) -> AnyView + 'static {
    move |_window, cx| {
        let text = text.clone();
        cx.new(move |_| CellTooltip { text, palette }).into()
    }
}

fn cell_font_for(role: ColumnRole) -> &'static str {
    if role == ColumnRole::Info {
        theme::ui_font()
    } else {
        theme::mono_font()
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum ColumnRole {
    Number,
    Time,
    Source,
    Destination,
    Protocol,
    Length,
    Info,
    Delta,
    Flags,
    Custom,
}

impl ColumnRole {
    fn from_title(title: &str) -> Self {
        match title.trim().to_ascii_lowercase().as_str() {
            "no." | "no" | "#" => ColumnRole::Number,
            "time" => ColumnRole::Time,
            "source" => ColumnRole::Source,
            "destination" => ColumnRole::Destination,
            "protocol" => ColumnRole::Protocol,
            "length" => ColumnRole::Length,
            "info" => ColumnRole::Info,
            "delta" => ColumnRole::Delta,
            "flags" => ColumnRole::Flags,
            _ => ColumnRole::Custom,
        }
    }

    fn default_width(self) -> Option<f32> {
        match self {
            ColumnRole::Number => Some(72.),
            ColumnRole::Time => Some(120.),
            ColumnRole::Source => Some(180.),
            ColumnRole::Destination => Some(180.),
            ColumnRole::Protocol => Some(PROTOCOL_W),
            ColumnRole::Length => Some(80.),
            ColumnRole::Info => None,
            ColumnRole::Delta => Some(80.),
            ColumnRole::Flags => Some(60.),
            ColumnRole::Custom => Some(120.),
        }
    }

    fn align(self) -> gpui::TextAlign {
        match self {
            ColumnRole::Number | ColumnRole::Time | ColumnRole::Length | ColumnRole::Delta => {
                gpui::TextAlign::Right
            }
            ColumnRole::Protocol => gpui::TextAlign::Center,
            _ => gpui::TextAlign::Left,
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
struct ColumnSpec {
    source_index: usize,
    title: String,
    role: ColumnRole,
    width: Option<f32>,
    align: gpui::TextAlign,
}

/// One plan shared by the header and every row: original engine column index,
/// role, alignment and logical width (at most one flexible Info column).
fn build_column_plan(columns: &[ColumnInfo], show_extras: bool) -> Vec<ColumnSpec> {
    let mut plan = Vec::new();
    let mut has_fill = false;
    for (source_index, col) in columns.iter().enumerate() {
        let role = ColumnRole::from_title(&col.title);
        let include = match role {
            ColumnRole::Delta | ColumnRole::Flags => show_extras,
            ColumnRole::Custom => col.visible || show_extras,
            _ => true,
        };
        if !include {
            continue;
        }
        let mut role = role;
        let width = if role == ColumnRole::Info {
            if has_fill {
                role = ColumnRole::Custom;
                role.default_width()
            } else {
                has_fill = true;
                None
            }
        } else {
            role.default_width()
        };
        let title = if col.title.is_empty() {
            format!("Column {}", source_index + 1)
        } else {
            col.title.clone()
        };
        plan.push(ColumnSpec {
            source_index,
            title,
            role,
            width,
            align: role.align(),
        });
    }
    plan
}

fn row_height_for(density: Density) -> f32 {
    match density {
        Density::Compact => 26.,
        Density::Standard => 30.,
        Density::Comfortable => 34.,
    }
}

fn packet_list_height(
    viewport_height: f32,
    chrome_height: f32,
    split_vertical: f32,
    row_height: f32,
) -> f32 {
    if !viewport_height.is_finite()
        || !chrome_height.is_finite()
        || !row_height.is_finite()
        || row_height <= 0.
    {
        return 0.;
    }
    let work_height = (viewport_height - chrome_height - HEADER_H - PAGER_H).max(0.);
    let split = if split_vertical.is_finite() {
        split_vertical.clamp(MIN_SPLIT_VERTICAL, MAX_SPLIT_VERTICAL)
    } else {
        crate::preferences::DEFAULT_SPLIT_VERTICAL
    };
    let desired_rows =
        ((work_height * split + LAYOUT_EPSILON_PX) / row_height).floor().max(0.) as usize;
    let max_rows = if work_height >= MIN_LOWER_H {
        (((work_height - MIN_LOWER_H) + LAYOUT_EPSILON_PX) / row_height)
            .floor()
            .max(0.) as usize
    } else {
        0
    };
    let mut rows = desired_rows.min(max_rows);
    if rows == 0 && work_height >= row_height {
        rows = 1;
    }
    rows as f32 * row_height
}

fn truncate_label(label: &str, max: usize) -> String {
    if label.len() <= max {
        label.to_string()
    } else {
        format!("{}…", &label[..max.saturating_sub(1)])
    }
}

impl DeepSeaApp {
    pub(crate) fn row_height(&self) -> f32 {
        row_height_for(self.prefs.density)
    }

    pub(crate) fn tree_row_height(&self) -> f32 {
        match self.prefs.density {
            Density::Compact => 22.,
            Density::Standard => 26.,
            Density::Comfortable => 30.,
        }
    }

    pub(crate) fn bytes_row_height(&self) -> f32 {
        match self.prefs.density {
            Density::Compact => 20.,
            Density::Standard => 23.,
            Density::Comfortable => 26.,
        }
    }

    pub(crate) fn render_body(
        &mut self,
        viewport: gpui::Size<gpui::Pixels>,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let p = self.palette;
        let main = self.render_main(viewport, cx);
        div()
            .flex()
            .flex_row()
            .flex_1()
            .min_h(px(0.))
            .w_full()
            .bg(theme::c(p.bg))
            .child(
                div()
                    .flex()
                    .flex_col()
                    .flex_1()
                    .min_w(px(0.))
                    .min_h(px(0.))
                    .child(main),
            )
    }

    fn render_main(
        &mut self,
        viewport: gpui::Size<gpui::Pixels>,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        match self.state.view {
            View::Packets => self.render_packets(viewport, cx).into_any_element(),
            View::FollowStream => self.render_follow(cx).into_any_element(),
            View::Files => self.render_files(cx).into_any_element(),
            View::Analyze => self.render_analyze(cx).into_any_element(),
            View::Statistics => self.render_tap_list(cx, "Statistics", "stats").into_any_element(),
            View::Conversations => {
                self.render_tap_list(cx, "Conversations", "convs").into_any_element()
            }
            View::Preferences => self.render_preferences(cx).into_any_element(),
            View::Filters => self.render_filters(cx).into_any_element(),
            View::StartCapture => self
                .placeholder_view(
                    cx,
                    "Start capture",
                    "Live capture is not implemented in the GPUI frontend yet. The Wireshark engine adapter currently reads capture files only; opening a capture file or using Wireshark/tshark for live capture is available.",
                    Some(Modal::OpenFile),
                )
                .into_any_element(),
            View::ExpertInfo => self
                .placeholder_view(
                    cx,
                    "Expert info",
                    "The expert-info browser is not implemented yet. Expert severity markers from the engine already colour protocol-tree rows; the aggregated expert table will follow once a bounded engine tap adapter exists.",
                    None,
                )
                .into_any_element(),
            View::Telephony => self
                .placeholder_view(
                    cx,
                    "Telephony",
                    "Telephony analysis views are not implemented yet in the GPUI frontend.",
                    None,
                )
                .into_any_element(),
            View::Wireless => self
                .placeholder_view(
                    cx,
                    "Wireless",
                    "Wireless analysis views are not implemented yet in the GPUI frontend.",
                    None,
                )
                .into_any_element(),
            View::Tools => self
                .placeholder_view(
                    cx,
                    "Tools",
                    "Tooling panels are not implemented yet in the GPUI frontend.",
                    None,
                )
                .into_any_element(),
            View::IoGraph => self
                .placeholder_view(
                    cx,
                    "I/O graphs",
                    "I/O graph rendering is not implemented yet in the GPUI frontend.",
                    None,
                )
                .into_any_element(),
        }
    }

    fn placeholder_view(
        &self,
        cx: &mut Context<Self>,
        title: &'static str,
        text: &'static str,
        open: Option<Modal>,
    ) -> impl IntoElement {
        let p = self.palette;
        div()
            .flex()
            .flex_col()
            .gap(px(10.))
            .p(px(20.))
            .max_w(px(620.))
            .child(div().font_weight(FontWeight::SEMIBOLD).text_size(px(15.)).child(title))
            .child(div().text_color(theme::c(p.text_muted)).line_height(px(18.)).child(text))
            .when_some(open, |d, modal| {
                d.child(button(&p, "placeholder-open", "Open capture file…", true, cx, move |this, cx| {
                    this.open_modal(modal, cx);
                }))
            })
    }

    // ---- packet list ----

    fn render_packets(
        &mut self,
        viewport: gpui::Size<gpui::Pixels>,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let p = self.palette;
        let header = self.render_column_header(cx);
        let list = self.render_frame_list(cx);
        let pager = self.render_pager(cx);
        let layout_a_height = if self.prefs.layout == Layout::A {
            let chrome =
                crate::ui::shell_chrome_height(self.prefs.mode, self.prefs.extended_toolbar);
            Some(packet_list_height(
                viewport.height.as_f32(),
                chrome,
                self.prefs.split_vertical,
                self.row_height(),
            ))
        } else {
            None
        };
        let mut list_pane = div()
            .flex()
            .flex_col()
            .min_w(px(0.))
            .bg(theme::c(p.panel));
        list_pane = match layout_a_height {
            Some(height) => list_pane.h(px(height)).flex_shrink_0().min_h(px(0.)),
            None => list_pane.flex_1().min_h(px(120.)),
        };
        let list_pane = list_pane.child(list);
        match self.prefs.layout {
            Layout::A => {
                let lower = self.render_lower_panes(cx);
                div()
                    .flex()
                    .flex_col()
                    .flex_1()
                    .min_h(px(0.))
                    .w_full()
                    .child(header)
                    .child(list_pane)
                    .child(pager)
                    .child(lower)
            }
            Layout::B => {
                let tree = self.tree_pane(cx, false);
                let bytes = self.bytes_pane(cx, false);
                div()
                    .flex()
                    .flex_col()
                    .flex_1()
                    .min_h(px(0.))
                    .w_full()
                    .child(header)
                    .child(list_pane)
                    .child(pager)
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .flex_1()
                            .min_h(px(0.))
                            .border_t_1()
                            .border_color(theme::c(p.border))
                            .child(tree)
                            .child(bytes),
                    )
            }
            Layout::C => {
                let tree = self.tree_pane(cx, false);
                let bytes = self.bytes_pane(cx, false);
                div()
                    .flex()
                    .flex_col()
                    .flex_1()
                    .min_h(px(0.))
                    .w_full()
                    .child(header)
                    .child(
                        div()
                            .flex()
                            .flex_row()
                            .flex_1()
                            .min_h(px(0.))
                            .w_full()
                            .child(
                                div()
                                    .flex()
                                    .flex_col()
                                    .flex_1()
                                    .min_w(px(0.))
                                    .min_h(px(0.))
                                    .child(list_pane)
                                    .child(pager),
                            )
                            .child(
                                div()
                                    .flex()
                                    .flex_col()
                                    .w(gpui::relative(0.46))
                                    .min_w(px(220.))
                                    .flex_shrink_0()
                                    .h_full()
                                    .min_h(px(0.))
                                    .border_l_1()
                                    .border_color(theme::c(p.border))
                                    .child(tree)
                                    .child(bytes),
                            ),
                    )
            }
            Layout::D => {
                let tab = self.pane_tab;
                let content = if tab == 0 {
                    self.tree_pane(cx, false)
                } else {
                    self.bytes_pane(cx, false)
                };
                let drawer_tabs = div()
                    .flex()
                    .flex_row()
                    .items_center()
                    .gap(px(2.))
                    .h(px(26.))
                    .px(px(6.))
                    .flex_shrink_0()
                    .bg(theme::c(p.panel_alt))
                    .border_b_1()
                    .border_color(theme::c(p.border))
                    .text_size(px(11.))
                    .child(
                        div()
                            .id("drawer-tab-tree")
                            .px(px(8.))
                            .py(px(2.))
                            .rounded(px(4.))
                            .cursor_pointer()
                            .when(tab == 0, |d| {
                                d.bg(theme::c(p.accent_bg)).text_color(theme::c(p.accent_text))
                            })
                            .hover(|s| s.bg(theme::c(p.button_hover)))
                            .on_click(cx.listener(|this, _: &gpui::ClickEvent, _window, cx| {
                                this.pane_tab = 0;
                                cx.notify();
                            }))
                            .child("Protocol tree"),
                    )
                    .child(
                        div()
                            .id("drawer-tab-bytes")
                            .px(px(8.))
                            .py(px(2.))
                            .rounded(px(4.))
                            .cursor_pointer()
                            .when(tab == 1, |d| {
                                d.bg(theme::c(p.accent_bg)).text_color(theme::c(p.accent_text))
                            })
                            .hover(|s| s.bg(theme::c(p.button_hover)))
                            .on_click(cx.listener(|this, _: &gpui::ClickEvent, _window, cx| {
                                this.pane_tab = 1;
                                cx.notify();
                            }))
                            .child("Bytes"),
                    );
                div()
                    .flex()
                    .flex_col()
                    .flex_1()
                    .min_h(px(0.))
                    .w_full()
                    .child(header)
                    .child(list_pane)
                    .child(pager)
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .h(px(280.))
                            .flex_shrink_0()
                            .border_t_1()
                            .border_color(theme::c(p.border))
                            .child(drawer_tabs)
                            .child(content),
                    )
            }
        }
    }

    fn render_column_header(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let p = self.palette;
        let plan = build_column_plan(&self.state.columns, self.prefs.show_extra_columns);
        let mut row = div()
            .flex()
            .flex_row()
            .items_center()
            .w_full()
            .min_w(px(0.))
            .h(px(HEADER_H))
            .flex_shrink_0()
            .overflow_hidden()
            .px(px(GRID_PAD_X))
            .border_l(px(GRID_BORDER_W))
            .border_color(theme::c(p.panel_alt))
            .bg(theme::c(p.panel_alt))
            .border_b_1()
            .text_color(theme::c(p.text_muted))
            .text_size(px(HEADER_FONT))
            .font_family(theme::ui_font())
            .font_weight(FontWeight::SEMIBOLD);
        for (plan_idx, spec) in plan.iter().enumerate() {
            let mut cell = div()
                .id(("frame-header-cell", plan_idx))
                .overflow_hidden()
                .whitespace_nowrap()
                .text_ellipsis()
                .px(px(CELL_PAD_X))
                .text_align(spec.align)
                .aria_label(spec.title.clone())
                .child(SharedString::from(spec.title.clone()));
            if !spec.title.is_empty() {
                cell = cell.tooltip(cell_tooltip(SharedString::from(spec.title.clone()), p));
            }
            cell = match spec.width {
                Some(w) => cell.w(px(w)).flex_shrink_0(),
                None => cell.flex_1().min_w(px(0.)),
            };
            row = row.child(cell);
        }
        if !plan.is_empty() {
            row = row.child(div().w(px(INDICATOR_W)).flex_shrink_0());
        }
        if self.state.columns.is_empty() {
            row = row.child(
                div()
                    .px(px(4.))
                    .child(if self.state.file_path.is_some() {
                        "Columns from the engine are not loaded yet"
                    } else {
                        "No capture open"
                    }),
            );
        }
        let _ = cx;
        row
    }

    fn render_frame_list(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let count = self.state.page.rows.len();
        let handle: UniformListScrollHandle = self.scroll_handle.clone();
        let list_line_height = self.row_height();
        let plan = build_column_plan(&self.state.columns, self.prefs.show_extra_columns);
        let list = uniform_list(
            "frame-list",
            count,
            cx.processor(move |this: &mut DeepSeaApp, range: Range<usize>, _window, cx| {
                let p = this.palette;
                let row_h = this.row_height();
                let theme_kind = this.state.theme;
                let selected = this.state.selection.frame;
                let rows = &this.state.page.rows;
                let mut out: Vec<gpui::AnyElement> = Vec::with_capacity(range.len());
                for idx in range {
                    let Some(row) = rows.get(idx) else { continue };
                    let (bg, fg) = theme::row_colors(theme_kind, &p, row.bg.as_deref(), row.fg.as_deref());
                    let is_selected = selected == Some(row.num);
                    let row_bg = if is_selected { theme::c(p.selection) } else { bg };
                    let row_fg = if is_selected { theme::c(p.text) } else { fg };
                    let num = row.num;
                    let mut r = div()
                        .id(("frame-row", idx))
                        .flex()
                        .flex_row()
                        .items_center()
                        .w_full()
                        .min_w(px(0.))
                        .h(px(row_h))
                        .line_height(gpui::phi())
                        .flex_shrink_0()
                        .overflow_hidden()
                        .px(px(GRID_PAD_X))
                        .border_l(px(GRID_BORDER_W))
                        .border_color(if is_selected { theme::c(p.accent) } else { row_bg })
                        .cursor_pointer()
                        .bg(row_bg)
                        .text_color(row_fg)
                        .hover(|s| s.bg(theme::c(p.button_hover)))
                        .on_click(cx.listener(move |this, _: &gpui::ClickEvent, _window, cx| {
                            this.show_frame(num, cx);
                        }));
                    for spec in &plan {
                        let text = row.c.get(spec.source_index).cloned().unwrap_or_default();
                        if spec.role == ColumnRole::Protocol {
                            let mut cell = div()
                                .w(px(spec.width.unwrap_or(PROTOCOL_W)))
                                .flex_shrink_0()
                                .flex()
                                .items_center()
                                .justify_center()
                                .px(px(CELL_PAD_X))
                                .overflow_hidden();
                            if !text.is_empty() {
                                let (badge_bg, badge_fg) = theme::protocol_badge(theme_kind, &text);
                                let label = SharedString::from(text);
                                let mut badge = div()
                                    .id(("frame-badge", idx * 4096 + spec.source_index))
                                    .w(px(BADGE_W))
                                    .h(px(BADGE_H))
                                    .flex()
                                    .items_center()
                                    .justify_center()
                                    .overflow_hidden()
                                    .rounded(px(4.))
                                    .bg(theme::c(badge_bg))
                                    .text_color(theme::c(badge_fg))
                                    .text_size(px(13.))
                                    .font_family(theme::mono_font())
                                    .whitespace_nowrap()
                                    .text_ellipsis()
                                    .aria_label(label.to_string())
                                    .child(label.clone());
                                if !label.is_empty() {
                                    badge = badge.tooltip(cell_tooltip(label, p));
                                }
                                cell = cell.child(badge);
                            }
                            r = r.child(cell);
                            continue;
                        }
                        let has_text = !text.is_empty();
                        let label = SharedString::from(text);
                        let mut cell = div()
                            .id(("frame-cell", idx * 4096 + spec.source_index))
                            .overflow_hidden()
                            .whitespace_nowrap()
                            .text_ellipsis()
                            .px(px(CELL_PAD_X))
                            .text_size(px(BODY_FONT))
                            .font_family(cell_font_for(spec.role))
                            .text_align(spec.align)
                            .aria_label(label.to_string())
                            .child(label.clone());
                        if has_text {
                            cell = cell.tooltip(cell_tooltip(label, p));
                        }
                        cell = match spec.width {
                            Some(w) => cell.w(px(w)).flex_shrink_0(),
                            None => cell.flex_1().min_w(px(0.)),
                        };
                        r = r.child(cell);
                    }
                    // Engine-reported per-frame state only: sharkd cannot set
                    // marks or ignores, so these never appear unless the file
                    // or the engine session already carries them.
                    let mut flags = String::new();
                    if row.ignored {
                        flags.push('\u{2298}');
                    }
                    if row.marked {
                        flags.push('\u{2605}');
                    }
                    if row.has_comment() {
                        flags.push('\u{270e}');
                    }
                    if !plan.is_empty() {
                        let cell = div()
                            .id(("frame-indicator", idx))
                            .w(px(INDICATOR_W))
                            .flex_shrink_0()
                            .px(px(2.))
                            .text_align(gpui::TextAlign::Right)
                            .text_size(px(12.))
                            .font_family(theme::mono_font())
                            .aria_label(flags.clone())
                            .child(SharedString::from(flags));
                        r = r.child(cell);
                    }
                    out.push(r.into_any_element());
                }
                out
            }),
        )
        .track_scroll(&handle)
        .line_height(px(list_line_height))
        .size_full();
        div()
            .flex()
            .flex_col()
            .flex_1()
            .min_h(px(0.))
            .min_w(px(0.))
            .w_full()
            .overflow_hidden()
            .child(list)
            .into_any_element()
    }
    fn render_pager(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let p = self.palette;
        let page = &self.state.page;
        let total = self.state.total_frames();
        let limit = page.limit.max(1);
        let start = if page.rows.is_empty() { 0 } else { page.offset + 1 };
        let end = page.offset + page.rows.len();
        let filtered = !self.state.applied_filter.is_empty();
        let prev_enabled = page.offset > 0;
        let next_enabled = page.has_more;
        let prev = div()
            .id("page-prev")
            .px(px(8.))
            .py(px(3.))
            .rounded(px(4.))
            .bg(theme::c(p.button_bg))
            .border_1()
            .border_color(theme::c(p.border))
            .text_color(theme::c(if prev_enabled { p.text } else { p.text_faint }))
            .when(prev_enabled, |d| {
                d.cursor_pointer()
                    .hover(|s| s.bg(theme::c(p.button_hover)))
                    .on_click(cx.listener(|this, _: &gpui::ClickEvent, _window, cx| {
                        this.request_page(-1, cx);
                    }))
            })
            .child("‹ Prev");
        let next = div()
            .id("page-next")
            .px(px(8.))
            .py(px(3.))
            .rounded(px(4.))
            .bg(theme::c(p.button_bg))
            .border_1()
            .border_color(theme::c(p.border))
            .text_color(theme::c(if next_enabled { p.text } else { p.text_faint }))
            .when(next_enabled, |d| {
                d.cursor_pointer()
                    .hover(|s| s.bg(theme::c(p.button_hover)))
                    .on_click(cx.listener(|this, _: &gpui::ClickEvent, _window, cx| {
                        this.request_page(1, cx);
                    }))
            })
            .child("Next ›");
        let goto = div()
            .id("page-goto")
            .px(px(8.))
            .py(px(3.))
            .rounded(px(4.))
            .bg(theme::c(p.button_bg))
            .border_1()
            .border_color(theme::c(p.border))
            .when(total > 0, |d| {
                d.cursor_pointer()
                    .hover(|s| s.bg(theme::c(p.button_hover)))
                    .on_click(cx.listener(|this, _: &gpui::ClickEvent, _window, cx| {
                        if this.state.total_frames() > 0 {
                            this.open_modal(Modal::GoToFrame, cx);
                        }
                    }))
            })
            .text_color(theme::c(if total > 0 { p.text } else { p.text_faint }))
            .child("Go to frame…");

        div()
            .flex()
            .flex_row()
            .items_center()
            .h(px(PAGER_H))
            .flex_shrink_0()
            .px(px(10.))
            .gap(px(8.))
            .bg(theme::c(p.panel_alt))
            .border_b_1()
            .border_color(theme::c(p.border))
            .text_size(px(11.))
            .text_color(theme::c(p.text_muted))
            .child(prev)
            .child(next)
            .child(div().flex_1())
            .child(SharedString::from(if filtered && !page.has_more {
                format!("Frames {start}–{end} of {end} matching ({total} in capture) · {limit} per page")
            } else if filtered {
                format!("Frames {start}–{end} matching ({total} in capture) · {limit} per page")
            } else {
                format!("Frames {start}–{end} of {total} · {limit} per page")
            }))
            .child(goto)
    }

    // ---- lower panes: protocol tree + bytes ----

    fn render_lower_panes(&mut self, cx: &mut Context<Self>) -> impl IntoElement {
        let p = self.palette;
        div()
            .flex()
            .flex_row()
            .flex_1()
            .min_h(px(0.))
            .w_full()
            .border_t_1()
            .border_color(theme::c(p.border))
            .child(self.tree_pane(cx, true))
            .child(self.bytes_pane(cx, true))
    }

    fn tree_pane(&mut self, cx: &mut Context<Self>, fill_height: bool) -> gpui::AnyElement {
        let p = self.palette;
        let mut pane = div()
            .flex()
            .flex_col()
            .flex_1()
            .min_w(px(0.))
            .min_h(px(0.))
            .border_r_1()
            .border_color(theme::c(p.border));
        if fill_height {
            pane = pane.h_full();
        }
        pane.child(self.render_tree_header(cx))
            .child(self.render_tree(cx))
            .into_any_element()
    }

    fn bytes_pane(&mut self, cx: &mut Context<Self>, fill_height: bool) -> gpui::AnyElement {
        let p = self.palette;
        let mut pane = div()
            .flex()
            .flex_col()
            .flex_1()
            .min_w(px(0.))
            .min_h(px(0.))
            .border_r_1()
            .border_color(theme::c(p.border));
        if fill_height {
            pane = pane.h_full();
        }
        pane.child(self.render_bytes_header())
            .child(self.render_bytes(cx))
            .child(self.render_bytes_footer(cx))
            .into_any_element()
    }

    fn render_bytes_footer(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let p = self.palette;
        let selected = self.state.selection.selected_field.as_ref();
        let (offset_text, count) = match selected.and_then(|f| f.range) {
            Some((start, len)) => (format!("Offset 0x{start:04x}"), len),
            None => ("No byte range selected".to_string(), 0),
        };
        let detail = self.state.selection.detail.as_ref();
        let can_copy = detail.is_some()
            && selected.and_then(|f| f.range).is_some_and(|(start, len)| {
                len > 0
                    && detail
                        .map(|d| (start as usize).saturating_add(len as usize) <= d.bytes.len())
                        .unwrap_or(false)
            });
        let copy_button = |id: &'static str, label: &'static str, hex: bool| {
            div()
                .id(id)
                .px(px(6.))
                .py(px(1.))
                .rounded(px(4.))
                .text_color(theme::c(if can_copy { p.text } else { p.text_faint }))
                .when(can_copy, |d| {
                    d.cursor_pointer()
                        .hover(|s| s.bg(theme::c(p.button_hover)))
                        .on_click(cx.listener(move |this, _: &gpui::ClickEvent, _window, cx| {
                            if hex {
                                this.copy_selected_hex(cx);
                            } else {
                                this.copy_selected_ascii(cx);
                            }
                        }))
                })
                .child(label)
        };
        div()
            .flex()
            .flex_row()
            .items_center()
            .gap(px(10.))
            .h(px(22.))
            .flex_shrink_0()
            .px(px(8.))
            .bg(theme::c(p.panel_alt))
            .border_t_1()
            .border_color(theme::c(p.border))
            .text_size(px(10.))
            .text_color(theme::c(p.text_muted))
            .child(SharedString::from(format!("{offset_text} / {count} bytes selected")))
            .child(div().flex_1())
            .child(copy_button("copy-hex", "Copy hex", true))
            .child(copy_button("copy-ascii", "Copy ASCII", false))
    }

    fn render_tree_header(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let p = self.palette;
        let detail = self.state.selection.detail.as_ref();
        let title = match &self.state.selection.frame {
            Some(f) => format!("Frame {f} — protocol details"),
            None => "Protocol details".to_string(),
        };
        let mut bar = div()
            .flex()
            .flex_row()
            .items_center()
            .h(px(26.))
            .flex_shrink_0()
            .px(px(8.))
            .gap(px(6.))
            .bg(theme::c(p.panel_alt))
            .border_b_1()
            .border_color(theme::c(p.border))
            .text_size(px(11.))
            .text_color(theme::c(p.text_muted))
            .child(SharedString::from(title));
        if let Some(detail) = detail {
            let comment = detail
                .comments
                .iter()
                .map(|c| c.trim())
                .filter(|c| !c.is_empty())
                .collect::<Vec<_>>()
                .join("; ");
            if !comment.is_empty() {
                bar = bar.child(
                    div()
                        .px(px(6.))
                        .py(px(2.))
                        .rounded(px(4.))
                        .bg(theme::c(p.panel_alt))
                        .border_1()
                        .border_color(theme::c(p.border_soft))
                        .text_color(theme::c(p.text))
                        .child(SharedString::from(format!("\u{270e} {comment}"))),
                );
            }
            for follower in detail
                .followers
                .iter()
                .filter(|f| f.filter.as_deref().is_some_and(|s| !s.is_empty()))
                .take(2)
            {
                let protocol = follower.protocol.clone();
                let filter = follower.filter.clone().unwrap_or_default();
                bar = bar.child(
                    div()
                        .id(SharedString::from(format!("follow-{}", follower.stream)))
                        .px(px(6.))
                        .py(px(2.))
                        .rounded(px(4.))
                        .bg(theme::c(p.accent_bg))
                        .text_color(theme::c(p.accent_text))
                        .cursor_pointer()
                        .hover(|s| s.bg(theme::c(p.button_hover)))
                        .on_click(cx.listener(move |this, _: &gpui::ClickEvent, _window, cx| {
                            this.request_follow(protocol.clone(), filter.clone(), cx);
                        }))
                        .child(SharedString::from(format!("Follow {}", follower.protocol))),
                );
            }
        }
        bar = bar
            .child(div().flex_1())
            .child(
                div()
                    .id("tree-expand")
                    .px(px(5.))
                    .rounded(px(4.))
                    .cursor_pointer()
                    .hover(|s| s.bg(theme::c(p.button_hover)))
                    .on_click(cx.listener(|this, _: &gpui::ClickEvent, _window, cx| {
                        this.expand_all(cx);
                    }))
                    .child("Expand all"),
            )
            .child(
                div()
                    .id("tree-collapse")
                    .px(px(5.))
                    .rounded(px(4.))
                    .cursor_pointer()
                    .hover(|s| s.bg(theme::c(p.button_hover)))
                    .on_click(cx.listener(|this, _: &gpui::ClickEvent, _window, cx| {
                        this.collapse_all(cx);
                    }))
                    .child("Collapse all"),
            );
        bar
    }

    fn render_tree(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let p = self.palette;
        if self.state.selection.detail.is_none() {
            let msg = if self.state.selection.loading {
                "Loading frame details…"
            } else if self.state.file_path.is_some() {
                "Select a packet to see its protocol tree"
            } else {
                "Open a capture file to inspect packets"
            };
            return div()
                .flex()
                .flex_1()
                .items_center()
                .justify_center()
                .text_color(theme::c(p.text_faint))
                .child(msg)
                .into_any_element();
        }
        let rows = self.state.visible_tree();
        let count = rows.len();
        let handle: UniformListScrollHandle = self.tree_scroll.clone();
        let list = uniform_list(
            "tree-list",
            count,
            cx.processor(move |this: &mut DeepSeaApp, range: Range<usize>, _window, cx| {
                let p = this.palette;
                let tree_row_h = this.tree_row_height();
                let theme_kind = this.state.theme;
                let rows = this.state.visible_tree();
                let selected_path = this
                    .state
                    .selection
                    .selected_field
                    .as_ref()
                    .map(|f| f.path.clone());
                let mut out: Vec<gpui::AnyElement> = Vec::with_capacity(range.len());
                for idx in range {
                    let Some(row) = rows.get(idx) else { continue };
                    let is_selected = selected_path.as_deref() == Some(row.path.as_slice());
                    let bg = if is_selected { theme::c(p.selection) } else { theme::c(p.panel) };
                    let mut fg = theme::c(p.text);
                    if row.is_generated {
                        fg = theme::c(p.text_faint);
                    }
                    if let Some(sev) = &row.severity {
                        let s = sev.to_lowercase();
                        if s.contains("error") {
                            fg = theme::c(p.red);
                        } else if s.contains("warn") {
                            fg = theme::c(p.amber);
                        } else if s.contains("note") || s.contains("chat") {
                            fg = theme::c(p.accent);
                        }
                    }
                    let _ = theme_kind;
                    let path = row.path.clone();
                    let path_toggle = row.path.clone();
                    let has_children = row.has_children;
                    let expanded = row.expanded;
                    let chevron = if has_children {
                        if expanded { "chevron_down" } else { "chevron_right" }
                    } else {
                        "dot"
                    };
                    let icon_color = if has_children { p.text_muted } else { p.border };
                    let indent = 6. + row.depth as f32 * 14.;
                    let toggle = div()
                        .id(SharedString::from(format!("tree-toggle-{}", idx)))
                        .flex()
                        .items_center()
                        .justify_center()
                        .w(px(16.))
                        .h(px(tree_row_h))
                        .flex_shrink_0()
                        .when(has_children, |d| {
                            d.cursor_pointer()
                                .hover(|s| s.bg(theme::c(p.button_hover)))
                        })
                        .on_click(cx.listener(move |this, _: &gpui::ClickEvent, _window, cx| {
                            if has_children {
                                cx.stop_propagation();
                                this.tree_toggle(path_toggle.clone(), cx);
                            }
                        }))
                        .child(icon_el(chevron, icon_color, 12.));
                    let label = div()
                        .flex_1()
                        .min_w(px(0.))
                        .overflow_hidden()
                        .whitespace_nowrap()
                        .text_ellipsis()
                        .text_size(px(11.))
                        .when(row.is_proto, |d| d.font_weight(FontWeight::SEMIBOLD))
                        .child(SharedString::from(row.label.clone()));
                    let element = div()
                        .id(("tree-row", idx))
                        .flex()
                        .flex_row()
                        .items_center()
                        .h(px(tree_row_h))
                        .pl(px(indent))
                        .pr(px(8.))
                        .bg(bg)
                        .text_color(fg)
                        .cursor_pointer()
                        .hover(|s| s.bg(theme::c(p.button_hover)))
                        .on_click(cx.listener(move |this, _: &gpui::ClickEvent, _window, cx| {
                            this.tree_select(path.clone(), cx);
                        }))
                        .child(toggle)
                        .child(label);
                    out.push(element.into_any_element());
                }
                out
            }),
        )
        .track_scroll(&handle)
        .size_full();
        div().flex().flex_col().flex_1().min_h(px(0.)).child(list).into_any_element()
    }

    fn render_bytes_header(&self) -> impl IntoElement {
        let p = self.palette;
        let len = self
            .state
            .selection
            .detail
            .as_ref()
            .map(|d| d.bytes.len())
            .unwrap_or(0);
        let label = if len > 0 {
            match &self.state.selection.selected_field {
                Some(field) => {
                    let ranges = match (field.range, field.appendix) {
                        (Some((start, length)), Some((a_start, a_len))) => format!(
                            "offset 0x{start:04x}, {length} bytes · appendix 0x{a_start:04x}, {a_len} bytes"
                        ),
                        (Some((start, length)), None) => {
                            format!("offset 0x{start:04x}, {length} bytes")
                        }
                        (None, Some((a_start, a_len))) => {
                            format!("appendix 0x{a_start:04x}, {a_len} bytes")
                        }
                        (None, None) => "no byte range".to_string(),
                    };
                    format!(
                        "Packet bytes — {len} bytes · {} ({ranges})",
                        truncate_label(&field.label, 42)
                    )
                }
                None => format!("Packet bytes — {len} bytes"),
            }
        } else {
            "Packet bytes".to_string()
        };
        div()
            .flex()
            .flex_row()
            .items_center()
            .h(px(26.))
            .flex_shrink_0()
            .px(px(8.))
            .bg(theme::c(p.panel_alt))
            .border_b_1()
            .border_color(theme::c(p.border))
            .text_size(px(11.))
            .text_color(theme::c(p.text_muted))
            .justify_between()
            .child(SharedString::from(label))
            .child("ASCII")
    }

    fn render_bytes(&mut self, cx: &mut Context<Self>) -> impl IntoElement {
        let p = self.palette;
        let detail = self.state.selection.detail.as_ref();
        let bytes_len = detail.map(|d| d.bytes.len()).unwrap_or(0);
        if bytes_len == 0 {
            return div()
                .flex()
                .flex_1()
                .items_center()
                .justify_center()
                .text_color(theme::c(p.text_faint))
                .child(if self.state.selection.detail.is_some() {
                    "This frame has no captured bytes"
                } else {
                    "No packet selected"
                })
                .into_any_element();
        }
        let row_count = (bytes_len + 15) / 16;
        let handle = self
            .bytes_scroll
            .entry(self.state.selection.frame.unwrap_or(0).to_string())
            .or_insert_with(UniformListScrollHandle::new)
            .clone();
        let list = uniform_list(
            "bytes-list",
            row_count,
            cx.processor(move |this: &mut DeepSeaApp, range: Range<usize>, _window, cx| {
                let p = this.palette;
                let bytes_row_h = this.bytes_row_height();
                let highlights = this.state.byte_highlights();
                let detail: Option<&FrameDetail> = this.state.selection.detail.as_ref();
                let bytes = detail.map(|d| d.bytes.as_slice()).unwrap_or(&[]);
                let mut out: Vec<gpui::AnyElement> = Vec::with_capacity(range.len());
                for row_idx in range {
                    let start = row_idx * 16;
                    if start >= bytes.len() {
                        continue;
                    }
                    let end = (start + 16).min(bytes.len());
                    let mut hex = div()
                        .flex()
                        .flex_row()
                        .flex_shrink_0()
                        .gap(px(1.));
                    let mut ascii = div()
                        .flex()
                        .flex_row()
                        .flex_shrink_0()
                        .gap(px(1.));
                    for offset in start..end {
                        let b = bytes[offset];
                        let highlighted = highlights
                            .iter()
                            .any(|(s, l)| (offset as u32) >= *s && (offset as u32) < s.saturating_add(*l));
                        let cell_bg = if highlighted { theme::c(p.accent_bg) } else { theme::c(p.panel) };
                        let cell_fg = if highlighted { theme::c(p.accent_text) } else { theme::c(p.text) };
                        hex = hex.child(
                            div()
                                .id(SharedString::from(format!("hex-{offset}")))
                                .px(px(2.))
                                .rounded(px(2.))
                                .bg(cell_bg)
                                .text_color(cell_fg)
                                .text_size(px(11.))
                                .font_family(theme::mono_font())
                                .cursor_pointer()
                                .on_click(cx.listener(move |this, _: &gpui::ClickEvent, _window, cx| {
                                    this.select_byte(offset as u32, cx);
                                }))
                                .child(SharedString::from(format!("{b:02x}"))),
                        );
                        let ch = if (0x20..=0x7e).contains(&b) { b as char } else { '.' };
                        ascii = ascii.child(
                            div()
                                .id(SharedString::from(format!("ascii-{offset}")))
                                .px(px(2.))
                                .rounded(px(2.))
                                .bg(cell_bg)
                                .text_color(cell_fg)
                                .text_size(px(11.))
                                .font_family(theme::mono_font())
                                .cursor_pointer()
                                .on_click(cx.listener(move |this, _: &gpui::ClickEvent, _window, cx| {
                                    this.select_byte(offset as u32, cx);
                                }))
                                .child(SharedString::from(ch.to_string())),
                        );
                    }
                    let row = div()
                        .flex()
                        .flex_row()
                        .items_center()
                        .h(px(bytes_row_h))
                        .px(px(8.))
                        .gap(px(10.))
                        .child(
                            div()
                                .w(px(52.))
                                .flex_shrink_0()
                                .text_color(theme::c(p.text_faint))
                                .text_size(px(11.))
                                .font_family(theme::mono_font())
                                .child(SharedString::from(format!("{start:04x}"))),
                        )
                        .child(hex)
                        .child(div().w(px(8.)).flex_shrink_0())
                        .child(ascii);
                    out.push(row.into_any_element());
                }
                out
            }),
        )
        .track_scroll(&handle)
        .size_full();
        div().flex().flex_col().flex_1().min_h(px(0.)).child(list).into_any_element()
    }

    // ---- secondary views ----

    fn render_follow(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let p = self.palette;
        let mut col = div()
            .flex()
            .flex_col()
            .flex_1()
            .min_h(px(0.))
            .p(px(16.))
            .gap(px(10.));
        col = col.child(
            div()
                .flex()
                .flex_row()
                .items_center()
                .justify_between()
                .child(
                    div()
                        .font_weight(FontWeight::SEMIBOLD)
                        .text_size(px(14.))
                        .child("Follow stream"),
                )
                .child(button(&p, "follow-back", "Back to packets", false, cx, |this, cx| {
                    this.record_view(View::Packets);
                    cx.notify();
                })),
        );
        if let Some((protocol, filter)) = &self.follow_target {
            col = col.child(
                div()
                    .text_color(theme::c(p.text_muted))
                    .text_size(px(11.))
                    .child(SharedString::from(format!("Protocol {protocol} · filter {filter}"))),
            );
        }
        if self.follow_loading {
            col = col.child(
                div()
                    .text_color(theme::c(p.text_muted))
                    .child("Reading stream from the engine…"),
            );
            return col;
        }
        match &self.follow_result {
            None => {
                col = col.child(
                    div()
                        .text_color(theme::c(p.text_faint))
                        .child("Select a frame with a followable stream and click Follow, or choose this view after following."),
                );
            }
            Some(Err(e)) => {
                col = col.child(div().text_color(theme::c(p.red)).child(SharedString::from(e.clone())));
            }
            Some(Ok(result)) => {
                col = col.child(
                    div()
                        .flex()
                        .flex_row()
                        .gap(px(16.))
                        .text_size(px(11.))
                        .text_color(theme::c(p.text_muted))
                        .child(SharedString::from(format!(
                            "Client {}:{} · {} bytes",
                            result.chost, result.cport, result.cbytes
                        )))
                        .child(SharedString::from(format!(
                            "Server {}:{} · {} bytes",
                            result.shost, result.sport, result.sbytes
                        ))),
                );
                if result.payloads.is_empty() {
                    col = col.child(
                        div()
                            .text_color(theme::c(p.text_muted))
                            .child("The engine returned no payload records for this stream. (sharkd's UDP follow currently tracks only stream 0.)"),
                    );
                }
                let mut stream = div()
                    .id("follow-stream")
                    .flex()
                    .flex_col()
                    .flex_1()
                    .min_h(px(0.))
                    .overflow_y_scroll()
                    .gap(px(2.))
                    .p(px(8.))
                    .rounded(px(6.))
                    .bg(theme::c(p.panel))
                    .border_1()
                    .border_color(theme::c(p.border));
                for payload in &result.payloads {
                    let (color, tag) = if payload.server {
                        (p.accent_text, "S→C")
                    } else {
                        (p.green, "C→S")
                    };
                    let text = String::from_utf8_lossy(&payload.data);
                    let printable: String = text
                        .chars()
                        .map(|c| if c.is_control() && c != '\n' && c != '\r' && c != '\t' { '.' } else { c })
                        .collect();
                    stream = stream.child(
                        div()
                            .flex()
                            .flex_row()
                            .gap(px(8.))
                            .child(
                                div()
                                    .w(px(36.))
                                    .flex_shrink_0()
                                    .text_size(px(10.))
                                    .text_color(theme::c(p.text_faint))
                                    .child(SharedString::from(tag)),
                            )
                            .child(
                                div()
                                    .flex_1()
                                    .min_w(px(0.))
                                    .text_size(px(11.))
                                    .font_family(theme::mono_font())
                                    .text_color(theme::c(color))
                                    .whitespace_normal()
                                    .child(SharedString::from(printable)),
                            ),
                    );
                }
                col = col.child(stream);
            }
        }
        col
    }

    fn render_files(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let p = self.palette;
        let mut col = div()
            .flex()
            .flex_col()
            .flex_1()
            .min_h(px(0.))
            .p(px(16.))
            .gap(px(10.));
        col = col.child(
            div()
                .flex()
                .flex_row()
                .items_center()
                .justify_between()
                .child(div().font_weight(FontWeight::SEMIBOLD).text_size(px(14.)).child("Capture files"))
                .child(button(&p, "files-open", "Open capture…", true, cx, |this, cx| {
                    this.open_modal(Modal::OpenFile, cx);
                })),
        );
        if let (Some(path), Some(status)) = (&self.state.file_path, &self.state.status) {
            col = col.child(
                div()
                    .flex()
                    .flex_col()
                    .gap(px(3.))
                    .p(px(10.))
                    .rounded(px(6.))
                    .bg(theme::c(p.panel))
                    .border_1()
                    .border_color(theme::c(p.border))
                    .text_size(px(11.))
                    .child(SharedString::from(format!("Open: {path}")))
                    .child(SharedString::from(format!(
                        "{} frames · duration {:.3}s{}",
                        status.frames,
                        status.duration,
                        status
                            .filesize
                            .map(|s| format!(" · {s} bytes"))
                            .unwrap_or_default()
                    ))),
            );
        }
        col = col.child(
            div()
                .text_color(theme::c(p.text_muted))
                .text_size(px(11.))
                .child("Recent files"),
        );
        if self.state.recent_files.is_empty() {
            col = col.child(
                div()
                    .text_color(theme::c(p.text_faint))
                    .child("No recent captures yet."),
            );
        }
        for (i, path) in self.state.recent_files.iter().enumerate() {
            let path_owned = path.clone();
            col = col.child(
                div()
                    .id(SharedString::from(format!("files-recent-{i}")))
                    .px(px(8.))
                    .py(px(5.))
                    .rounded(px(4.))
                    .cursor_pointer()
                    .hover(|s| s.bg(theme::c(p.button_hover)))
                    .text_color(theme::c(p.accent_text))
                    .whitespace_nowrap()
                    .text_ellipsis()
                    .on_click(cx.listener(move |this, _: &gpui::ClickEvent, _window, cx| {
                        this.open_path(path_owned.clone(), cx);
                    }))
                    .child(SharedString::from(path.clone())),
            );
        }
        col
    }

    fn render_analyze(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let p = self.palette;
        let mut col = div()
            .flex()
            .flex_col()
            .flex_1()
            .min_h(px(0.))
            .p(px(16.))
            .gap(px(10.));
        col = col.child(
            div()
                .flex()
                .flex_row()
                .items_center()
                .justify_between()
                .child(div().font_weight(FontWeight::SEMIBOLD).text_size(px(14.)).child("Analyze"))
                .child(button(&p, "analyze-refresh", "Refresh", false, cx, |this, cx| {
                    this.request_analyse(cx);
                })),
        );
        if self.state.file_path.is_none() {
            col = col.child(
                div()
                    .text_color(theme::c(p.text_faint))
                    .child("Open a capture file to analyze its protocols."),
            );
            return col;
        }
        match &self.state.analyse {
            None => {
                col = col.child(
                    div()
                        .text_color(theme::c(p.text_muted))
                        .child("Analysis has not been loaded yet."),
                );
            }
            Some(a) => {
                col = col.child(
                    div()
                        .flex()
                        .flex_row()
                        .gap(px(16.))
                        .text_size(px(11.))
                        .text_color(theme::c(p.text_muted))
                        .child(SharedString::from(format!("{} frames", a.frames)))
                        .child(SharedString::from(format!("{} protocols in tree", a.protocols.len())))
                        .child(SharedString::from(format!("first {:.3}s · last {:.3}s", a.first, a.last))),
                );
                let mut list = div()
                    .id("analyze-protocols")
                    .flex()
                    .flex_col()
                    .flex_1()
                    .min_h(px(0.))
                    .overflow_y_scroll()
                    .gap(px(2.));
                for (i, proto) in a.protocols.iter().enumerate() {
                    list = list.child(
                        div()
                            .id(("analyze-proto", i))
                            .px(px(8.))
                            .py(px(3.))
                            .rounded(px(4.))
                            .text_size(px(11.))
                            .child(SharedString::from(proto.clone())),
                    );
                }
                col = col.child(list);
            }
        }
        col
    }

    fn render_tap_list(&self, _cx: &mut Context<Self>, title: &'static str, kind: &'static str) -> impl IntoElement {
        let p = self.palette;
        let mut col = div()
            .flex()
            .flex_col()
            .flex_1()
            .min_h(px(0.))
            .p(px(16.))
            .gap(px(10.));
        col = col.child(div().font_weight(FontWeight::SEMIBOLD).text_size(px(14.)).child(title));
        col = col.child(
            div()
                .text_color(theme::c(p.text_muted))
                .text_size(px(11.))
                .child("Tap output tables are not implemented yet; the list below shows the taps the engine advertises."),
        );
        if self.info_loading && self.info.is_none() {
            col = col.child(div().text_color(theme::c(p.text_muted)).child("Querying engine…"));
        }
        if let Some(err) = &self.info_error {
            col = col.child(div().text_color(theme::c(p.red)).child(SharedString::from(err.clone())));
        }
        if let Some(info) = &self.info {
            let taps = if kind == "convs" { &info.convs } else { &info.stats };
            if taps.is_empty() {
                col = col.child(
                    div()
                        .text_color(theme::c(p.text_faint))
                        .child("The engine advertised no entries for this category."),
                );
            }
            let mut list = div()
                .id(SharedString::from(format!("tap-list-{kind}")))
                .flex()
                .flex_col()
                .flex_1()
                .min_h(px(0.))
                .overflow_y_scroll()
                .gap(px(2.));
            for (i, tap) in taps.iter().enumerate() {
                let label = if tap.name.is_empty() { tap.tap.clone() } else { tap.name.clone() };
                list = list.child(
                    div()
                        .id(SharedString::from(format!("tap-{kind}-{i}")))
                        .px(px(8.))
                        .py(px(3.))
                        .rounded(px(4.))
                        .text_size(px(11.))
                        .text_color(theme::c(p.text_muted))
                        .child(SharedString::from(label)),
                );
            }
            col = col.child(list);
        }
        col
    }

    fn render_preferences(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let p = self.palette;
        let engine_version = self
            .info
            .as_ref()
            .map(|i| i.version.clone())
            .filter(|v| !v.is_empty())
            .unwrap_or_else(|| "not connected".into());
        let mut col = div()
            .flex()
            .flex_col()
            .flex_1()
            .min_h(px(0.))
            .p(px(16.))
            .gap(px(10.));
        col = col.child(div().font_weight(FontWeight::SEMIBOLD).text_size(px(14.)).child("Preferences"));
        col = col.child(
            div()
                .flex()
                .flex_row()
                .items_center()
                .gap(px(10.))
                .child("Appearance")
                .child(button(&p, "prefs-theme", "Toggle light/dark", false, cx, |this, cx| {
                    this.toggle_theme(cx);
                }))
                .child(
                    div()
                        .text_color(theme::c(p.text_muted))
                        .child(SharedString::from(format!("current: {}", self.state.theme.as_str()))),
                ),
        );
        let pref_row = |label: &'static str, current: &'static str| {
            div()
                .flex()
                .flex_row()
                .items_center()
                .gap(px(8.))
                .child(div().w(px(70.)).child(label))
                .child(
                    div()
                        .text_color(theme::c(p.text_faint))
                        .child(SharedString::from(format!("current: {current}"))),
                )
        };
        col = col.child(
            pref_row("Mode", self.prefs.mode.as_str())
                .child(button(&p, "prefs-mode-compact", "Compact", self.prefs.mode == Mode::Compact, cx, |this, cx| {
                    this.set_mode(Mode::Compact, cx);
                }))
                .child(button(&p, "prefs-extended-toolbar", "Extended Toolbar", self.prefs.extended_toolbar, cx, |this, cx| {
                    this.toggle_extended_toolbar(cx);
                }))
                .child(button(&p, "prefs-mode-focus", "Focus", self.prefs.mode == Mode::Focus, cx, |this, cx| {
                    this.set_mode(Mode::Focus, cx);
                })),
        );
        col = col.child(
            pref_row("Density", self.prefs.density.as_str())
                .child(button(&p, "prefs-density-compact", "Compact", self.prefs.density == Density::Compact, cx, |this, cx| {
                    this.set_density(Density::Compact, cx);
                }))
                .child(button(&p, "prefs-density-standard", "Standard", self.prefs.density == Density::Standard, cx, |this, cx| {
                    this.set_density(Density::Standard, cx);
                }))
                .child(button(&p, "prefs-density-comfortable", "Comfortable", self.prefs.density == Density::Comfortable, cx, |this, cx| {
                    this.set_density(Density::Comfortable, cx);
                })),
        );
        col = col.child(
            pref_row("Columns", if self.prefs.show_extra_columns { "with extras" } else { "defaults" })
                .child(button(&p, "prefs-extra-columns", "Extra columns (Delta, Flags)", self.prefs.show_extra_columns, cx, |this, cx| {
                    let show = !this.prefs.show_extra_columns;
                    this.set_extra_columns(show, cx);
                })),
        );
        col = col.child(
            pref_row("Layout", self.prefs.layout.as_str())
                .child(button(&p, "prefs-layout-a", "A", self.prefs.layout == Layout::A, cx, |this, cx| {
                    this.set_layout(Layout::A, cx);
                }))
                .child(button(&p, "prefs-layout-b", "B", self.prefs.layout == Layout::B, cx, |this, cx| {
                    this.set_layout(Layout::B, cx);
                }))
                .child(button(&p, "prefs-layout-c", "C", self.prefs.layout == Layout::C, cx, |this, cx| {
                    this.set_layout(Layout::C, cx);
                }))
                .child(button(&p, "prefs-layout-d", "D", self.prefs.layout == Layout::D, cx, |this, cx| {
                    this.set_layout(Layout::D, cx);
                })),
        );
        col = col.child(
            div()
                .text_color(theme::c(p.text_faint))
                .text_size(px(11.))
                .child("Mode, density, layout and theme are saved automatically to the user config file and restored on the next launch."),
        );
        col = col.child(
            div()
                .flex()
                .flex_col()
                .gap(px(3.))
                .text_size(px(11.))
                .text_color(theme::c(p.text_muted))
                .child(SharedString::from(format!("Engine: {}", crate::worker::resolve_engine_program().display())))
                .child(SharedString::from(format!("Engine version: {engine_version}")))
                .child("Transport: sharkd over stdio (no network listener)")
                .child("Frontend: Rust + GPUI 0.3.0"),
        );
        if !self.state.columns.is_empty() {
            col = col.child(
                div()
                    .text_color(theme::c(p.text_muted))
                    .text_size(px(11.))
                    .child(SharedString::from(format!(
                        "Columns: {}",
                        self.state
                            .columns
                            .iter()
                            .map(|c| c.title.clone())
                            .collect::<Vec<_>>()
                            .join(", ")
                    ))),
            );
        }
        col
    }

    fn render_filters(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let p = self.palette;
        let state = match &self.state.filter_state {
            FilterState::Idle => "Idle".to_string(),
            FilterState::Valid => "Valid".to_string(),
            FilterState::Warning(w) => format!("Warning: {w}"),
            FilterState::Invalid(m) => format!("Invalid: {m}"),
        };
        let _ = cx;
        div()
            .flex()
            .flex_col()
            .flex_1()
            .min_h(px(0.))
            .p(px(16.))
            .gap(px(10.))
            .child(div().font_weight(FontWeight::SEMIBOLD).text_size(px(14.)).child("Filters & coloring"))
            .child(
                div()
                    .text_size(px(11.))
                    .text_color(theme::c(p.text_muted))
                    .child(SharedString::from(format!(
                        "Applied filter: {}",
                        if self.state.applied_filter.is_empty() {
                            "(none)".to_string()
                        } else {
                            self.state.applied_filter.clone()
                        }
                    ))),
            )
            .child(
                div()
                    .text_size(px(11.))
                    .text_color(theme::c(p.text_muted))
                    .child(SharedString::from(format!("Filter state: {state}"))),
            )
            .child(
                div()
                    .text_size(px(11.))
                    .text_color(theme::c(p.text_faint))
                    .child(SharedString::from(format!(
                        "Known display-filter fields from engine: {}",
                        self.info.as_ref().map(|i| i.ftypes.len()).unwrap_or(0)
                    ))),
            )
            .child(
                div()
                    .text_size(px(11.))
                    .text_color(theme::c(p.text_faint))
                    .child("Custom coloring rules are not implemented yet; engine row colours (fg/bg) are applied verbatim in the packet list."),
            )
    }
}

#[cfg(test)]
mod grid_tests {
    use super::*;

    fn col(title: &str, visible: bool) -> ColumnInfo {
        ColumnInfo {
            title: title.into(),
            format: String::new(),
            visible,
            display: "R".into(),
        }
    }

    fn defaults() -> Vec<ColumnInfo> {
        vec![
            col("No.", true),
            col("Time", true),
            col("Source", true),
            col("Destination", true),
            col("Protocol", true),
            col("Length", true),
            col("Info", true),
        ]
    }

    #[test]
    fn seven_default_roles_have_exact_widths_alignment_and_source_indices() {
        let plan = build_column_plan(&defaults(), false);
        let roles: Vec<ColumnRole> = plan.iter().map(|s| s.role).collect();
        assert_eq!(
            roles,
            vec![
                ColumnRole::Number,
                ColumnRole::Time,
                ColumnRole::Source,
                ColumnRole::Destination,
                ColumnRole::Protocol,
                ColumnRole::Length,
                ColumnRole::Info,
            ]
        );
        assert_eq!(
            plan.iter().map(|s| s.width).collect::<Vec<_>>(),
            vec![
                Some(72.),
                Some(120.),
                Some(180.),
                Some(180.),
                Some(100.),
                Some(80.),
                None,
            ]
        );
        for (i, spec) in plan.iter().enumerate() {
            assert_eq!(spec.source_index, i);
        }
        assert_eq!(plan[0].align, gpui::TextAlign::Right);
        assert_eq!(plan[1].align, gpui::TextAlign::Right);
        assert_eq!(plan[2].align, gpui::TextAlign::Left);
        assert_eq!(plan[3].align, gpui::TextAlign::Left);
        assert_eq!(plan[4].align, gpui::TextAlign::Center);
        assert_eq!(plan[5].align, gpui::TextAlign::Right);
        assert_eq!(plan[6].align, gpui::TextAlign::Left);
    }

    #[test]
    fn wheel_lines_scroll_one_packet_row_per_os_line() {
        for (density, row_h) in [
            (Density::Compact, 26.),
            (Density::Standard, 30.),
            (Density::Comfortable, 34.),
        ] {
            let line_height = row_height_for(density);
            assert_eq!(line_height, row_h);
            // Two OS wheel lines scroll exactly two whole packet rows.
            assert_eq!(line_height * 2., row_h * 2.);
            assert_eq!(line_height % 1., 0.);
            let cell_line = gpui::phi()
                .to_pixels(gpui::AbsoluteLength::Pixels(px(BODY_FONT)), px(16.))
                .round()
                .as_f32();
            let badge_line = gpui::phi()
                .to_pixels(gpui::AbsoluteLength::Pixels(px(13.)), px(16.))
                .round()
                .as_f32();
            assert!(cell_line < row_h, "{density:?}");
            assert!(badge_line < row_h, "{density:?}");
            assert_eq!(cell_line, 23.);
            assert_eq!(badge_line, 21.);
        }
    }

    #[test]
    fn header_and_rows_share_geometry_constants() {
        assert_eq!(GRID_PAD_X, 8.);
        assert_eq!(GRID_BORDER_W, 2.);
        assert_eq!(INDICATOR_W, 44.);
        assert_eq!(HEADER_H, 30.);
        assert_eq!(HEADER_FONT, 13.);
        assert_eq!(BODY_FONT, 14.);
        assert_eq!(PROTOCOL_W, 100.);
        assert_eq!(BADGE_W, 72.);
        assert_eq!(BADGE_H, 20.);
        assert_eq!(row_height_for(Density::Compact), 26.);
        assert_eq!(row_height_for(Density::Standard), 30.);
        assert_eq!(row_height_for(Density::Comfortable), 34.);
    }

    #[test]
    fn delta_is_hidden_by_default_and_extras_do_not_shift_indices() {
        let mut columns = defaults();
        columns.push(col("Delta", true));
        columns.push(col("Custom", true));
        columns.push(col("Flags", true));

        let default_plan = build_column_plan(&columns, false);
        assert_eq!(default_plan.len(), 8);
        assert_eq!(default_plan[4].role, ColumnRole::Protocol);
        assert_eq!(default_plan[4].source_index, 4);
        assert_eq!(default_plan[7].title, "Custom");
        assert_eq!(default_plan[7].source_index, 8);
        assert_eq!(default_plan[7].width, Some(120.));
        assert_eq!(default_plan[7].align, gpui::TextAlign::Left);

        let extras_plan = build_column_plan(&columns, true);
        assert_eq!(extras_plan.len(), 10);
        assert_eq!(extras_plan[4].role, ColumnRole::Protocol);
        assert_eq!(extras_plan[4].source_index, 4);
        assert_eq!(extras_plan[7].role, ColumnRole::Delta);
        assert_eq!(extras_plan[7].source_index, 7);
        assert_eq!(extras_plan[7].width, Some(80.));
        assert_eq!(extras_plan[7].align, gpui::TextAlign::Right);
        assert_eq!(extras_plan[8].title, "Custom");
        assert_eq!(extras_plan[8].source_index, 8);
        assert_eq!(extras_plan[9].role, ColumnRole::Flags);
        assert_eq!(extras_plan[9].source_index, 9);
    }

    #[test]
    fn custom_columns_are_kept_and_hidden_ones_need_extras() {
        let mut columns = defaults();
        columns.push(col("", false));
        let plan = build_column_plan(&columns, false);
        assert_eq!(plan.len(), 7);
        let extras = build_column_plan(&columns, true);
        assert_eq!(extras.len(), 8);
        assert_eq!(extras[7].title, "Column 8");
        assert_eq!(extras[7].role, ColumnRole::Custom);
        assert_eq!(extras[7].width, Some(120.));
    }

    #[test]
    fn cell_padding_is_symmetric_8px_and_info_uses_ui_font() {
        assert_eq!(CELL_PAD_X, 8.);
        assert_eq!(PAGER_H, 30.);
        assert_eq!(MIN_LOWER_H, 120.);
        assert_eq!(cell_font_for(ColumnRole::Info), theme::ui_font());
        for role in [
            ColumnRole::Number,
            ColumnRole::Time,
            ColumnRole::Source,
            ColumnRole::Destination,
            ColumnRole::Protocol,
            ColumnRole::Length,
            ColumnRole::Delta,
            ColumnRole::Flags,
            ColumnRole::Custom,
        ] {
            assert_eq!(cell_font_for(role), theme::mono_font(), "{role:?}");
        }
    }

    #[test]
    fn target_viewport_allocates_13_simple_12_extended_and_13_focus_compact_rows() {
        let split = crate::preferences::DEFAULT_SPLIT_VERTICAL;
        let row_h = row_height_for(Density::Compact);
        let simple_chrome = crate::ui::shell_chrome_height(Mode::Compact, false);
        let extended_chrome = crate::ui::shell_chrome_height(Mode::Compact, true);
        let focus_chrome = crate::ui::shell_chrome_height(Mode::Focus, false);

        assert_eq!(packet_list_height(820., simple_chrome, split, row_h), 13. * row_h);
        assert_eq!(packet_list_height(820., extended_chrome, split, row_h), 12. * row_h);
        assert_eq!(packet_list_height(820., focus_chrome, split, row_h), 13. * row_h);
    }

    #[test]
    fn narrow_viewport_has_whole_rows_and_no_sliver() {
        let split = crate::preferences::DEFAULT_SPLIT_VERTICAL;
        let row_h = row_height_for(Density::Compact);
        let chrome = crate::ui::shell_chrome_height(Mode::Compact, false);
        let list_h = packet_list_height(680., chrome, split, row_h);
        let work_h = 680. - chrome - HEADER_H - PAGER_H;

        assert_eq!(list_h, 10. * row_h);
        assert_eq!(list_h % row_h, 0.);
        assert_eq!(work_h - list_h, 257.);
        assert!(work_h - list_h >= MIN_LOWER_H);
    }

    #[test]
    fn exact_boundary_and_split_clamp_keep_whole_rows_and_lower_minimum() {
        let row_h = row_height_for(Density::Compact);
        let chrome = crate::ui::shell_chrome_height(Mode::Compact, false);
        let boundary_viewport = 650. + chrome + HEADER_H + PAGER_H;
        assert_eq!(
            packet_list_height(boundary_viewport, chrome, 0.52, row_h),
            13. * row_h
        );

        let default_split = crate::preferences::DEFAULT_SPLIT_VERTICAL;
        assert_eq!(
            packet_list_height(820., chrome, 0.0, row_h),
            packet_list_height(820., chrome, 0.25, row_h)
        );
        assert_eq!(
            packet_list_height(820., chrome, 9.0, row_h),
            packet_list_height(820., chrome, 0.8, row_h)
        );
        assert_eq!(
            packet_list_height(820., chrome, f32::NAN, row_h),
            packet_list_height(820., chrome, default_split, row_h)
        );

        let clamped_viewport = 520. + chrome + HEADER_H + PAGER_H;
        let clamped = packet_list_height(clamped_viewport, chrome, 0.8, row_h);
        assert_eq!(clamped, 15. * row_h);
        assert!(520. - clamped >= MIN_LOWER_H);
        assert_eq!(packet_list_height(820., chrome, 0.52, 0.), 0.);
    }

    #[test]
    fn resize_and_row_height_keep_whole_rows_and_monotonic_bounds() {
        let chrome = crate::ui::shell_chrome_height(Mode::Compact, false);
        let split = crate::preferences::DEFAULT_SPLIT_VERTICAL;
        let row_h = row_height_for(Density::Compact);
        let mut previous = f32::INFINITY;
        for viewport in [900., 820., 800., 760., 720., 680., 640., 600.] {
            let list_h = packet_list_height(viewport, chrome, split, row_h);
            let work_h = viewport - chrome - HEADER_H - PAGER_H;
            assert!(list_h <= previous, "{viewport}");
            assert_eq!(list_h % row_h, 0., "{viewport}");
            assert!(list_h <= work_h.max(0.), "{viewport}");
            if work_h >= MIN_LOWER_H + row_h {
                assert!(work_h - list_h >= MIN_LOWER_H, "{viewport}");
            }
            previous = list_h;
        }

        for density in [Density::Compact, Density::Standard, Density::Comfortable] {
            let row_h = row_height_for(density);
            let list_h = packet_list_height(820., chrome, split, row_h);
            assert_eq!(list_h % row_h, 0., "{density:?}");
            let work_h = 820. - chrome - HEADER_H - PAGER_H;
            assert!(work_h - list_h >= MIN_LOWER_H, "{density:?}");
        }
    }

    #[test]
    fn toolbar_variation_uses_actual_chrome_heights() {
        let split = crate::preferences::DEFAULT_SPLIT_VERTICAL;
        let row_h = row_height_for(Density::Compact);
        let simple = crate::ui::shell_chrome_height(Mode::Compact, false);
        let extended = crate::ui::shell_chrome_height(Mode::Compact, true);
        let focus = crate::ui::shell_chrome_height(Mode::Focus, false);

        assert!(extended > simple);
        assert!(simple > focus);
        assert_eq!(packet_list_height(820., simple, split, row_h), 13. * row_h);
        assert_eq!(packet_list_height(820., extended, split, row_h), 12. * row_h);
        assert_eq!(packet_list_height(820., focus, split, row_h), 13. * row_h);
    }

    #[test]
    fn protocol_badges_use_all_eight_theme_families() {
        use deepsea_core::Theme;
        let cases = [
            ("TCP", "TCP"),
            ("UDP", "UDP"),
            ("DNS", "DNS"),
            ("mDNS", "DNS"),
            ("TLSv1.3", "TLS"),
            ("HTTP", "HTTP"),
            ("QUIC", "QUIC"),
            ("ARP", "CONTROL"),
            ("ICMPv6", "CONTROL"),
            ("Other", "OTHER"),
        ];
        let families = ["TCP", "UDP", "DNS", "TLS", "HTTP", "QUIC", "CONTROL", "OTHER"];
        for theme in [Theme::Light, Theme::Dark] {
            let expected: Vec<(u32, u32)> = families
                .iter()
                .map(|f| match theme {
                    Theme::Light => match *f {
                        "TCP" => (0xdfecfe, 0x194e91),
                        "UDP" => (0xddf3fa, 0x095c7b),
                        "DNS" => (0xfaefd5, 0x794f0b),
                        "TLS" => (0xd9f2ed, 0x095e57),
                        "HTTP" => (0xfce8d9, 0x8d4515),
                        "QUIC" => (0xe6eafb, 0x394e8b),
                        "CONTROL" => (0xe7efe0, 0x425d28),
                        _ => (0xeaedf1, 0x475567),
                    },
                    Theme::Dark => match *f {
                        "TCP" => (0x233c5c, 0xaed1ff),
                        "UDP" => (0x173b49, 0x98e0f6),
                        "DNS" => (0x463615, 0xffda8c),
                        "TLS" => (0x143f3b, 0x8de4d6),
                        "HTTP" => (0x4a3022, 0xffc69e),
                        "QUIC" => (0x303955, 0xbccbff),
                        "CONTROL" => (0x303e25, 0xc6e3a7),
                        _ => (0x30353d, 0xcfd6df),
                    },
                })
                .collect();
            for (name, family) in cases {
                let idx = families.iter().position(|f| *f == family).unwrap();
                assert_eq!(theme::protocol_badge(theme, name), expected[idx], "{name}");
            }
        }
    }
}

#[allow(dead_code)]
fn _assert_state(_: &WorkbenchState) {}
