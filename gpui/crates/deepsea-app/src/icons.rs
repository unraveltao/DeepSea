//! Approved DeepSea workbench icons (embedded SVG assets from `assets/icons`).
//!
//! GPUI 0.3 renders SVGs as alpha masks tinted by `text_color`, so the approved
//! `currentColor` paint is resolved to an explicit hex colour here.

/// All approved icon ids embedded with the application.
pub const ICON_IDS: [&str; 45] = [
    "capture",
    "capture-files",
    "analyze",
    "statistics",
    "conversations",
    "expert-info",
    "telephony",
    "wireless",
    "tools",
    "preferences",
    "open",
    "save",
    "start",
    "stop",
    "restart",
    "capture-options",
    "find",
    "back",
    "next",
    "zoom-in",
    "display-filter",
    "history",
    "favorite",
    "apply-filter",
    "protocol-tree",
    "packet-bytes",
    "expand-all",
    "copy",
    "layout",
    "more",
    "menu",
    "window-minimize",
    "window-maximize",
    "window-restore",
    "window-close",
    "tree-collapsed",
    "tree-expanded",
    "sort-ascending",
    "clear-filter",
    "valid",
    "stop-active",
    "sidebar-expand",
    "sidebar-collapse",
    "sidebar-hide",
    "sidebar-show",
];

fn raw_svg(kind: &str) -> Option<&'static str> {
    match kind {
        "capture" => Some(include_str!("../assets/icons/capture.svg")),
        "capture-files" => Some(include_str!("../assets/icons/capture-files.svg")),
        "analyze" => Some(include_str!("../assets/icons/analyze.svg")),
        "statistics" => Some(include_str!("../assets/icons/statistics.svg")),
        "conversations" => Some(include_str!("../assets/icons/conversations.svg")),
        "expert-info" => Some(include_str!("../assets/icons/expert-info.svg")),
        "telephony" => Some(include_str!("../assets/icons/telephony.svg")),
        "wireless" => Some(include_str!("../assets/icons/wireless.svg")),
        "tools" => Some(include_str!("../assets/icons/tools.svg")),
        "preferences" => Some(include_str!("../assets/icons/preferences.svg")),
        "open" => Some(include_str!("../assets/icons/open.svg")),
        "save" => Some(include_str!("../assets/icons/save.svg")),
        "start" => Some(include_str!("../assets/icons/start.svg")),
        "stop" => Some(include_str!("../assets/icons/stop.svg")),
        "restart" => Some(include_str!("../assets/icons/restart.svg")),
        "capture-options" => Some(include_str!("../assets/icons/capture-options.svg")),
        "find" => Some(include_str!("../assets/icons/find.svg")),
        "back" => Some(include_str!("../assets/icons/back.svg")),
        "next" => Some(include_str!("../assets/icons/next.svg")),
        "zoom-in" => Some(include_str!("../assets/icons/zoom-in.svg")),
        "display-filter" => Some(include_str!("../assets/icons/display-filter.svg")),
        "history" => Some(include_str!("../assets/icons/history.svg")),
        "favorite" => Some(include_str!("../assets/icons/favorite.svg")),
        "apply-filter" => Some(include_str!("../assets/icons/apply-filter.svg")),
        "protocol-tree" => Some(include_str!("../assets/icons/protocol-tree.svg")),
        "packet-bytes" => Some(include_str!("../assets/icons/packet-bytes.svg")),
        "expand-all" => Some(include_str!("../assets/icons/expand-all.svg")),
        "copy" => Some(include_str!("../assets/icons/copy.svg")),
        "layout" => Some(include_str!("../assets/icons/layout.svg")),
        "more" => Some(include_str!("../assets/icons/more.svg")),
        "menu" => Some(include_str!("../assets/icons/menu.svg")),
        "window-minimize" => Some(include_str!("../assets/icons/window-minimize.svg")),
        "window-maximize" => Some(include_str!("../assets/icons/window-maximize.svg")),
        "window-restore" => Some(include_str!("../assets/icons/window-restore.svg")),
        "window-close" => Some(include_str!("../assets/icons/window-close.svg")),
        "tree-collapsed" => Some(include_str!("../assets/icons/tree-collapsed.svg")),
        "tree-expanded" => Some(include_str!("../assets/icons/tree-expanded.svg")),
        "sort-ascending" => Some(include_str!("../assets/icons/sort-ascending.svg")),
        "clear-filter" => Some(include_str!("../assets/icons/clear-filter.svg")),
        "valid" => Some(include_str!("../assets/icons/valid.svg")),
        "stop-active" => Some(include_str!("../assets/icons/stop-active.svg")),
        "sidebar-expand" => Some(include_str!("../assets/icons/sidebar-expand.svg")),
        "sidebar-collapse" => Some(include_str!("../assets/icons/sidebar-collapse.svg")),
        "sidebar-hide" => Some(include_str!("../assets/icons/sidebar-hide.svg")),
        "sidebar-show" => Some(include_str!("../assets/icons/sidebar-show.svg")),
        _ => None,
    }
}

fn resolve(kind: &str) -> &str {
    match kind {
        "files" => "open",
        "search" => "display-filter",
        "packets" => "protocol-tree",
        "expert" => "expert-info",
        "follow" => "next",
        "arrow_left" => "back",
        "arrow_right" => "next",
        "chevron_right" => "tree-collapsed",
        "chevron_down" => "tree-expanded",
        "close" => "window-close",
        "minimize" => "window-minimize",
        "maximize" => "window-maximize",
        "restore" => "window-restore",
        "dot" => "more",
        "sun" => "preferences",
        "moon" => "preferences",
        other => other,
    }
}

/// Return an SVG document for the named icon in the given colour.
pub fn icon_svg(kind: &str, color: u32) -> Vec<u8> {
    let resolved = resolve(kind);
    let raw = raw_svg(resolved).or_else(|| raw_svg("more")).unwrap_or("");
    raw.replace("currentColor", &format!("#{color:06x}")).into_bytes()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_approved_icon_resolves_without_current_color() {
        for id in ICON_IDS {
            assert!(raw_svg(id).is_some(), "missing embedded SVG for {id}");
            let svg = String::from_utf8(icon_svg(id, 0x144b86)).unwrap();
            assert!(svg.contains("#144b86"), "{id} is not tinted");
            assert!(!svg.contains("currentColor"), "{id} kept currentColor");
        }
    }
}
