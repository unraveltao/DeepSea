//! Authoritative capture session state: filters, paging, selection and generations.
//!
//! The session owns a single selected frame and never fabricates rows: every row,
//! protocol node and byte comes from the engine or is absent. Stale responses are
//! rejected by generation ID so rapid filter/selection changes cannot overwrite newer
//! state.

use std::collections::HashSet;

use crate::engine::{Engine, EngineError};
use crate::model::CheckResult;
use crate::model::{Analyse, ColumnInfo, FrameDetail, FrameRow, Status, TreeNode};

/// Default number of rows requested per page.
pub const DEFAULT_PAGE_SIZE: usize = 100;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Theme {
    #[default]
    Dark,
    Light,
}

impl Theme {
    pub fn toggled(self) -> Self {
        match self {
            Theme::Dark => Theme::Light,
            Theme::Light => Theme::Dark,
        }
    }

    pub fn as_str(self) -> &'static str {
        match self {
            Theme::Dark => "dark",
            Theme::Light => "light",
        }
    }
}

/// Top-level navigation destinations.
#[derive(
    Debug, Clone, Copy, PartialEq, Eq, Hash, Default, serde::Serialize, serde::Deserialize,
)]
#[serde(rename_all = "snake_case")]
pub enum View {
    #[default]
    Packets,
    StartCapture,
    Files,
    Analyze,
    Statistics,
    Conversations,
    ExpertInfo,
    Telephony,
    Wireless,
    Tools,
    Preferences,
    FollowStream,
    IoGraph,
    Filters,
}

impl View {
    pub fn label(self) -> &'static str {
        match self {
            View::Packets => "Packets",
            View::StartCapture => "Start capture",
            View::Files => "Capture files",
            View::Analyze => "Analyze",
            View::Statistics => "Statistics",
            View::Conversations => "Conversations",
            View::ExpertInfo => "Expert info",
            View::Telephony => "Telephony",
            View::Wireless => "Wireless",
            View::Tools => "Tools",
            View::Preferences => "Preferences",
            View::FollowStream => "Follow stream",
            View::IoGraph => "I/O graphs",
            View::Filters => "Filters & coloring",
        }
    }

    /// Sidebar navigation entries in design order.
    pub fn sidebar() -> &'static [View] {
        &[
            View::Packets,
            View::Files,
            View::Analyze,
            View::Statistics,
            View::Conversations,
            View::ExpertInfo,
            View::Telephony,
            View::Wireless,
            View::Tools,
            View::Preferences,
        ]
    }
}

#[derive(Clone, Debug, PartialEq, Default)]
pub enum FilterState {
    #[default]
    Idle,
    Valid,
    Warning(String),
    Invalid(String),
}

impl FilterState {
    pub fn is_invalid(&self) -> bool {
        matches!(self, FilterState::Invalid(_))
    }
}

#[derive(Debug, Clone, PartialEq)]
pub enum UiError {
    Engine(String),
    InvalidFilter(String),
    InvalidFrame(String),
    Load(String),
}

impl std::fmt::Display for UiError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            UiError::Engine(m) => write!(f, "{m}"),
            UiError::InvalidFilter(m) => write!(f, "Invalid filter: {m}"),
            UiError::InvalidFrame(m) => write!(f, "{m}"),
            UiError::Load(m) => write!(f, "{m}"),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Default)]
pub struct PageState {
    /// Offset into the (filtered) frame list.
    pub offset: usize,
    pub limit: usize,
    pub rows: Vec<FrameRow>,
    pub has_more: bool,
    pub loading: bool,
    pub generation: u64,
}

/// A protocol-tree node selected by the user, with its byte ranges.
#[derive(Debug, Clone, PartialEq)]
pub struct FieldSelection {
    /// Path of child indices from the root node (e.g. `[0, 2, 1]`).
    pub path: Vec<usize>,
    pub label: String,
    pub filter: Option<String>,
    pub field_name: Option<String>,
    pub range: Option<(u32, u32)>,
    pub appendix: Option<(u32, u32)>,
}

#[derive(Debug, Clone, PartialEq, Default)]
pub struct SelectionState {
    pub frame: Option<u32>,
    pub detail: Option<FrameDetail>,
    pub loading: bool,
    pub generation: u64,
    pub selected_field: Option<FieldSelection>,
    /// Expanded protocol-tree nodes, addressed by path. Empty means root only.
    pub expanded: HashSet<Vec<usize>>,
}

/// A flattened row of the protocol tree for rendering.
#[derive(Debug, Clone, PartialEq)]
pub struct TreeRow {
    pub path: Vec<usize>,
    pub depth: usize,
    pub label: String,
    pub has_children: bool,
    pub expanded: bool,
    pub is_proto: bool,
    pub is_generated: bool,
    pub severity: Option<String>,
    pub range: Option<(u32, u32)>,
    pub field_name: Option<String>,
    pub filter: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Default)]
pub struct WorkbenchState {
    pub theme: Theme,
    pub view: View,
    pub file_path: Option<String>,
    pub file_name: Option<String>,
    pub status: Option<Status>,
    pub analyse: Option<Analyse>,
    pub columns: Vec<ColumnInfo>,
    pub filter_text: String,
    pub applied_filter: String,
    pub filter_state: FilterState,
    pub page: PageState,
    pub selection: SelectionState,
    pub error: Option<UiError>,
    pub loading_file: bool,
    pub recent_files: Vec<String>,
    pub status_message: String,
}

impl WorkbenchState {
    pub fn total_frames(&self) -> u32 {
        self.status.as_ref().map(|s| s.frames).unwrap_or(0)
    }

    pub fn selected_frame(&self) -> Option<u32> {
        self.selection.frame
    }

    /// Flatten the protocol tree for the current expansion state.
    pub fn visible_tree(&self) -> Vec<TreeRow> {
        let mut out = Vec::new();
        if let Some(detail) = &self.selection.detail {
            for (i, node) in detail.tree.iter().enumerate() {
                flatten_node(
                    node,
                    vec![i],
                    0,
                    &self.selection.expanded,
                    &mut out,
                );
            }
        }
        out
    }

    /// Byte ranges to highlight in the hex view: selected field bytes plus any
    /// appendix (e.g. generated length fields) and the frame's overall range.
    pub fn byte_highlights(&self) -> Vec<(u32, u32)> {
        let mut ranges = Vec::new();
        if let Some(field) = &self.selection.selected_field {
            if let Some(r) = field.range {
                ranges.push(r);
            }
            if let Some(a) = field.appendix {
                ranges.push(a);
            }
        }
        ranges
    }
}

fn flatten_node(
    node: &TreeNode,
    path: Vec<usize>,
    depth: usize,
    expanded: &HashSet<Vec<usize>>,
    out: &mut Vec<TreeRow>,
) {
    let has_children = node.children.as_ref().map(|c| !c.is_empty()).unwrap_or(false);
    let is_expanded = expanded.contains(&path);
    out.push(TreeRow {
        path: path.clone(),
        depth,
        label: node.l.clone(),
        has_children,
        expanded: is_expanded,
        is_proto: node.is_proto(),
        is_generated: node.generated.unwrap_or(false),
        severity: node.severity.clone(),
        range: node.hit.map(|h| (h[0], h[1])),
        field_name: node.fn_.clone(),
        filter: node.f.clone(),
    });
    if is_expanded {
        if let Some(children) = &node.children {
            for (i, child) in children.iter().enumerate() {
                let mut child_path = path.clone();
                child_path.push(i);
                flatten_node(child, child_path, depth + 1, expanded, out);
            }
        }
    }
}

/// Resolve a protocol-tree path to the node it addresses.
pub fn node_at_path<'a>(detail: &'a FrameDetail, path: &[usize]) -> Option<&'a TreeNode> {
    let (first, rest) = path.split_first()?;
    let mut node = detail.tree.get(*first)?;
    for idx in rest {
        node = node.children.as_ref()?.get(*idx)?;
    }
    Some(node)
}

pub fn field_selection_from_node(path: Vec<usize>, node: &TreeNode) -> FieldSelection {
    FieldSelection {
        path,
        label: node.l.clone(),
        filter: node.f.clone(),
        field_name: node.fn_.clone(),
        range: node.hit.map(|h| (h[0], h[1])),
        appendix: node.appendix.map(|a| (a[0], a[1])),
    }
}

/// Outcome of applying a display filter.
#[derive(Debug, Clone, PartialEq)]
pub enum FilterOutcome {
    Applied { warning: Option<String> },
    Invalid(String),
}

/// Synchronous session facade over an engine. The GPUI worker owns one of these and
/// publishes snapshots; tests drive it directly against the real upstream engine.
pub struct Session {
    engine: Box<dyn Engine>,
    pub state: WorkbenchState,
    pending_page_generation: Option<u64>,
    pending_detail_generation: Option<u64>,
}

impl Session {
    pub fn new(engine: Box<dyn Engine>) -> Self {
        Self {
            engine,
            state: WorkbenchState::default(),
            pending_page_generation: None,
            pending_detail_generation: None,
        }
    }

    pub fn engine(&mut self) -> &mut dyn Engine {
        &mut *self.engine
    }

    /// Load a capture file, refresh status and fetch the first page.
    pub fn open_file(&mut self, path: &str) -> Result<(), UiError> {
        let path = path.trim();
        if path.is_empty() {
            let err = UiError::Load("No capture file path was provided".into());
            self.state.error = Some(err.clone());
            return Err(err);
        }
        self.state.loading_file = true;
        self.state.error = None;
        let result = self.engine.load(std::path::Path::new(path));
        self.state.loading_file = false;
        match result {
            Ok(()) => {}
            Err(e) => {
                let err = UiError::Load(e.to_string());
                self.state.error = Some(err.clone());
                return Err(err);
            }
        }
        let status = match self.engine.status() {
            Ok(s) => s,
            Err(e) => {
                let err = UiError::Engine(e.to_string());
                self.state.error = Some(err.clone());
                return Err(err);
            }
        };
        self.state.file_path = Some(path.to_string());
        self.state.file_name = status
            .filename
            .clone()
            .or_else(|| {
                std::path::Path::new(path)
                    .file_name()
                    .map(|n| n.to_string_lossy().to_string())
            });
        self.state.columns = if status.column_info.is_empty() {
            status
                .columns
                .iter()
                .map(|title| ColumnInfo {
                    title: title.clone(),
                    format: String::new(),
                    visible: true,
                    display: "R".into(),
                })
                .collect()
        } else {
            status.column_info.clone()
        };
        self.state.status = Some(status);
        self.state.analyse = None;
        self.state.view = View::Packets;
        self.state.filter_text.clear();
        self.state.applied_filter.clear();
        self.state.filter_state = FilterState::Idle;
        self.state.page.offset = 0;
        self.state.page.rows.clear();
        self.state.page.has_more = false;
        self.state.page.generation += 1;
        self.state.selection = SelectionState::default();
        self.state.selection.generation += 1;
        self.pending_page_generation = None;
        self.pending_detail_generation = None;
        let path_string = path.to_string();
        self.state.recent_files.retain(|p| p != &path_string);
        self.state.recent_files.insert(0, path_string);
        self.state.recent_files.truncate(10);
        self.state.status_message = "Ready".into();
        self.fetch_page()?;
        self.select_first_row()?;
        Ok(())
    }

    /// Select the first row of the current page when nothing is selected or the
    /// selected frame is no longer part of the current (paged/filtered) rows.
    pub fn select_first_row(&mut self) -> Result<(), UiError> {
        if self.state.page.rows.is_empty() {
            self.state.selection.frame = None;
            self.state.selection.detail = None;
            self.state.selection.selected_field = None;
            self.state.selection.expanded.clear();
            return Ok(());
        }
        let selected = self.state.selection.frame;
        let in_page = selected
            .map(|frame| self.state.page.rows.iter().any(|row| row.num == frame))
            .unwrap_or(false);
        if !in_page {
            let first = self.state.page.rows[0].num;
            return self.select_frame(first);
        }
        Ok(())
    }

    /// Select the first actual row of the page unconditionally (used on open and clear).
    fn reset_selection_to_first_row(&mut self) -> Result<(), UiError> {
        if let Some(first) = self.state.page.rows.first().map(|row| row.num) {
            self.select_frame(first)
        } else {
            self.select_first_row()
        }
    }

    /// Set the filter input text without applying it.
    pub fn set_filter_text(&mut self, text: &str) {
        self.state.filter_text = text.to_string();
    }

    /// Validate and apply the current filter input. An invalid filter keeps the
    /// previous applied filter and rows intact and records a typed error.
    pub fn apply_filter(&mut self, text: &str) -> Result<FilterOutcome, UiError> {
        let text = text.trim();
        if text.is_empty() {
            self.state.filter_text.clear();
            self.state.applied_filter.clear();
            self.state.filter_state = FilterState::Valid;
            self.state.error = None;
            self.state.page.offset = 0;
            self.state.page.rows.clear();
            self.state.page.has_more = false;
            self.fetch_page()?;
            self.reset_selection_to_first_row()?;
            return Ok(FilterOutcome::Applied { warning: None });
        }
        let check = self.engine.check_filter(text).map_err(|e| {
            let err = UiError::Engine(e.to_string());
            self.state.error = Some(err.clone());
            err
        })?;
        match check {
            CheckResult::Invalid(message) => {
                self.state.filter_text = text.to_string();
                self.state.filter_state = FilterState::Invalid(message.clone());
                let err = UiError::InvalidFilter(message.clone());
                self.state.error = Some(err.clone());
                Ok(FilterOutcome::Invalid(message))
            }
            CheckResult::Ok { warning } => {
                self.state.filter_text = text.to_string();
                self.state.applied_filter = text.to_string();
                self.state.filter_state = match &warning {
                    Some(w) => FilterState::Warning(w.clone()),
                    None => FilterState::Valid,
                };
                self.state.error = None;
                self.state.page.offset = 0;
                self.state.page.rows.clear();
                self.state.page.has_more = false;
                self.fetch_page()?;
                self.select_first_row()?;
                Ok(FilterOutcome::Applied { warning })
            }
        }
    }

    /// Clear the applied display filter and reload the first page.
    pub fn clear_filter(&mut self) -> Result<(), UiError> {
        self.apply_filter("").map(|_| ())
    }

    pub fn set_page_size(&mut self, limit: usize) {
        self.state.page.limit = limit.max(1);
    }

    /// Fetch the current page from the engine, recording the request generation.
    pub fn fetch_page(&mut self) -> Result<(), UiError> {
        if self.state.page.limit == 0 {
            self.state.page.limit = DEFAULT_PAGE_SIZE;
        }
        let limit = self.state.page.limit;
        let offset = self.state.page.offset;
        let filter = self.state.applied_filter.clone();
        self.state.page.generation += 1;
        let generation = self.state.page.generation;
        self.state.page.loading = true;
        self.pending_page_generation = Some(generation);
        // Request one extra row to determine whether a next page exists.
        let result = self.engine.frames(offset, limit + 1, &filter);
        self.complete_page_fetch(generation, result)
    }

    /// Apply a page result only if its generation is still current.
    pub fn complete_page_fetch(
        &mut self,
        generation: u64,
        result: Result<Vec<FrameRow>, EngineError>,
    ) -> Result<(), UiError> {
        if generation != self.state.page.generation {
            return Ok(());
        }
        self.pending_page_generation = None;
        self.state.page.loading = false;
        match result {
            Ok(mut rows) => {
                let limit = self.state.page.limit.max(1);
                self.state.page.has_more = rows.len() > limit;
                rows.truncate(limit);
                self.state.page.rows = rows;
                self.state.error = None;
                Ok(())
            }
            Err(e) => {
                let err = UiError::Engine(e.to_string());
                self.state.error = Some(err.clone());
                Err(err)
            }
        }
    }

    pub fn next_page(&mut self) -> Result<(), UiError> {
        if !self.state.page.has_more {
            return Ok(());
        }
        self.state.page.offset += self.state.page.limit.max(1);
        self.fetch_page()
    }

    pub fn previous_page(&mut self) -> Result<(), UiError> {
        if self.state.page.offset == 0 {
            return Ok(());
        }
        self.state.page.offset = self.state.page.offset.saturating_sub(self.state.page.limit.max(1));
        self.fetch_page()
    }

    pub fn go_to_page(&mut self, offset: usize) -> Result<(), UiError> {
        self.state.page.offset = offset;
        self.fetch_page()
    }

    /// Select a frame, load its protocol tree and bytes.
    pub fn select_frame(&mut self, frame: u32) -> Result<(), UiError> {
        if frame == 0 {
            let err = UiError::InvalidFrame("Frame numbers start at 1".into());
            self.state.error = Some(err.clone());
            return Err(err);
        }
        if let Some(status) = &self.state.status {
            if frame > status.frames {
                let err = UiError::InvalidFrame(format!(
                    "Frame {frame} is out of range (capture has {} frames)",
                    status.frames
                ));
                self.state.error = Some(err.clone());
                return Err(err);
            }
        } else {
            let err = UiError::InvalidFrame("No capture file is loaded".into());
            self.state.error = Some(err.clone());
            return Err(err);
        }
        self.state.selection.generation += 1;
        let generation = self.state.selection.generation;
        self.state.selection.frame = Some(frame);
        self.state.selection.detail = None;
        self.state.selection.selected_field = None;
        self.state.selection.expanded.clear();
        self.state.selection.expanded.insert(vec![0]);
        self.state.selection.loading = true;
        self.pending_detail_generation = Some(generation);
        let result = self.engine.frame(frame);
        self.complete_frame_detail(generation, result)
    }

    /// Apply a frame detail result only if its generation is still current.
    pub fn complete_frame_detail(
        &mut self,
        generation: u64,
        result: Result<FrameDetail, EngineError>,
    ) -> Result<(), UiError> {
        if generation != self.state.selection.generation {
            return Ok(());
        }
        self.pending_detail_generation = None;
        self.state.selection.loading = false;
        match result {
            Ok(detail) => {
                self.state.selection.frame = Some(detail.frame);
                self.state.selection.detail = Some(detail);
                self.state.selection.selected_field = None;
                self.state.error = None;
                Ok(())
            }
            Err(e) => {
                let err = UiError::Engine(e.to_string());
                self.state.error = Some(err.clone());
                Err(err)
            }
        }
    }

    /// Add a packet comment through the engine, then reload the visible page
    /// and the selected frame so list and details show the engine's own state.
    ///
    /// sharkd's `setcomment` appends a comment to the frame block; it cannot
    /// replace or remove existing ones, so callers must not offer "edit" or
    /// "delete" semantics on top of it.
    pub fn add_frame_comment(&mut self, frame: u32, comment: &str) -> Result<(), UiError> {
        if self.state.file_path.is_none() {
            let err = UiError::Load("No capture file is loaded".into());
            self.state.error = Some(err.clone());
            return Err(err);
        }
        let total = self.state.total_frames();
        if frame == 0 || (total > 0 && frame > total) {
            let err = UiError::InvalidFrame(format!(
                "Frame {frame} is out of range (capture has {total} frames)"
            ));
            self.state.error = Some(err.clone());
            return Err(err);
        }
        if let Err(e) = self.engine.set_comment(frame, comment) {
            let err = UiError::Engine(e.to_string());
            self.state.error = Some(err.clone());
            return Err(err);
        }
        self.fetch_page()?;
        self.reload_selection()
    }

    /// Re-read the currently selected frame without touching the expansion
    /// state or the selected field.
    pub fn reload_selection(&mut self) -> Result<(), UiError> {
        let Some(frame) = self.state.selection.frame else {
            return Ok(());
        };
        let expanded = self.state.selection.expanded.clone();
        let selected_field = self.state.selection.selected_field.clone();
        self.state.selection.generation += 1;
        let generation = self.state.selection.generation;
        let result = self.engine.frame(frame);
        let outcome = self.complete_frame_detail(generation, result);
        if outcome.is_ok() {
            self.state.selection.expanded = expanded;
            self.state.selection.selected_field = selected_field;
        }
        outcome
    }

    /// Click a protocol-tree row: select it and highlight its byte range.
    pub fn select_tree_path(&mut self, path: &[usize]) -> bool {
        let Some(detail) = &self.state.selection.detail else {
            return false;
        };
        let Some(node) = node_at_path(detail, path) else {
            return false;
        };
        let selection = field_selection_from_node(path.to_vec(), node);
        self.state.selection.selected_field = Some(selection);
        true
    }

    /// Click a byte offset in the hex/ASCII view: select the smallest protocol-tree
    /// field whose byte range covers that offset and reveal its ancestors.
    pub fn select_byte(&mut self, offset: u32) -> bool {
        let Some(detail) = &self.state.selection.detail else {
            return false;
        };
        let mut best: Option<(Vec<usize>, &TreeNode, u32)> = None;
        collect_byte_candidates(&detail.tree, &mut Vec::new(), offset, &mut best);
        let Some((path, node, _len)) = best else {
            return false;
        };
        let selection = field_selection_from_node(path.clone(), node);
        for depth in 0..path.len().saturating_sub(1) {
            self.state.selection.expanded.insert(path[..=depth].to_vec());
        }
        self.state.selection.selected_field = Some(selection);
        true
    }

    pub fn toggle_expanded(&mut self, path: &[usize]) {
        if !self.state.selection.expanded.remove(path) {
            self.state.selection.expanded.insert(path.to_vec());
        }
    }

    pub fn expand_all(&mut self) {
        let Some(detail) = &self.state.selection.detail else {
            return;
        };
        let mut paths = HashSet::new();
        collect_paths(&detail.tree, &mut Vec::new(), &mut paths);
        self.state.selection.expanded = paths;
    }

    pub fn collapse_all(&mut self) {
        self.state.selection.expanded.clear();
    }

    /// Select the next or previous frame relative to the current selection.
    pub fn select_relative(&mut self, delta: i64) -> Result<(), UiError> {
        let total = self.state.total_frames();
        if total == 0 {
            return Ok(());
        }
        let current = self.state.selection.frame.unwrap_or(1) as i64;
        let next = (current + delta).clamp(1, total as i64) as u32;
        self.select_frame(next)
    }

    /// Load statistics analysis for the current file.
    pub fn load_analyse(&mut self) -> Result<(), UiError> {
        let result = self.engine.analyse();
        match result {
            Ok(a) => {
                self.state.analyse = Some(a);
                Ok(())
            }
            Err(e) => {
                let err = UiError::Engine(e.to_string());
                self.state.error = Some(err.clone());
                Err(err)
            }
        }
    }

    pub fn toggle_theme(&mut self) {
        self.state.theme = self.state.theme.toggled();
    }

    pub fn set_view(&mut self, view: View) {
        self.state.view = view;
    }

    pub fn clear_error(&mut self) {
        self.state.error = None;
    }
}

fn collect_byte_candidates<'a>(
    nodes: &'a [TreeNode],
    prefix: &mut Vec<usize>,
    offset: u32,
    best: &mut Option<(Vec<usize>, &'a TreeNode, u32)>,
) {
    for (i, node) in nodes.iter().enumerate() {
        prefix.push(i);
        if let Some([start, len]) = node.hit {
            if len > 0 && offset >= start && offset < start.saturating_add(len) {
                let better = match best {
                    None => true,
                    Some((_, _, best_len)) => len <= *best_len,
                };
                if better {
                    *best = Some((prefix.clone(), node, len));
                }
            }
        }
        if let Some(children) = node.children.as_deref() {
            collect_byte_candidates(children, prefix, offset, best);
        }
        prefix.pop();
    }
}

fn collect_paths(nodes: &[TreeNode], prefix: &mut Vec<usize>, out: &mut HashSet<Vec<usize>>) {
    for (i, node) in nodes.iter().enumerate() {
        prefix.push(i);
        if node.children.as_ref().map(|c| !c.is_empty()).unwrap_or(false) {
            out.insert(prefix.clone());
            collect_paths(node.children.as_deref().unwrap_or(&[]), prefix, out);
        }
        prefix.pop();
    }
}

#[cfg(test)]
#[path = "session_tests.rs"]
mod session_tests;

impl Default for TreeNode {
    fn default() -> Self {
        Self {
            l: String::new(),
            f: None,
            fn_: None,
            node_type: None,
            severity: None,
            ett: None,
            children: None,
            hit: None,
            appendix: None,
            generated: None,
            hidden: None,
            fnum: None,
            url: None,
        }
    }
}
