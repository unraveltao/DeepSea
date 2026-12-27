//! Small inline stroke icons authored for DeepSea (no third-party icon assets).

/// Return an SVG document for the named icon in the given colour.
pub fn icon_svg(kind: &str, color: u32) -> Vec<u8> {
    let stroke = format!("#{color:06x}");
    let paths = match kind {
        "packets" => "M2 4h12M2 8h12M2 12h8",
        "capture" => "M8 2a6 6 0 1 0 0 12a6 6 0 0 0 0-12zM8 5a3 3 0 1 0 0 6a3 3 0 0 0 0-6zM8 7.5a.5.5 0 1 0 0 1a.5.5 0 0 0 0-1z",
        "files" => "M2 3.5h4l1.5 2H14v7.5H2z",
        "analyze" => "M7 2.5a4.5 4.5 0 1 0 0 9a4.5 4.5 0 0 0 0-9zM10.5 10.5l3 3",
        "statistics" => "M2.5 13.5h11M4 13.5V8M8 13.5V4M12 13.5V6.5",
        "conversations" => "M2.5 3.5h8v5.5H6.5l-2 1.5V9h-2zM10.5 6.5h3v5h-1.5l-1 1V11.5h-.5z",
        "expert" => "M8 2l6 11H2zM7.2 6.5h1.6L8.5 10h-1zM7.6 11.2h.8v.6h-.8z",
        "telephony" => "M4 2.5h2l1 2.5-1.5 1.5c.5 1.5 1.5 2.5 3 3l1.5-1.5 2.5 1v2c0 .5-.5 1-1 1C6 12 4 10 2.5 4.5c0-.5.5-1 1-1z",
        "wireless" => "M2.5 6a8 8 0 0 1 11 0M4.7 8.4a5 5 0 0 1 6.6 0M6.8 10.8a2 2 0 0 1 2.4 0M7.6 12.6h.8v.6h-.8z",
        "tools" => "M2.5 4h11M2.5 8h11M2.5 12h11M5 2.9a1.1 1.1 0 1 0 0 2.2a1.1 1.1 0 0 0 0-2.2zM10 6.9a1.1 1.1 0 1 0 0 2.2a1.1 1.1 0 0 0 0-2.2zM7 10.9a1.1 1.1 0 1 0 0 2.2a1.1 1.1 0 0 0 0-2.2z",
        "preferences" => "M8 2.5v2M8 11.5v2M2.5 8h2M11.5 8h2M4.1 4.1l1.4 1.4M10.5 10.5l1.4 1.4M4.1 11.9l1.4-1.4M10.5 5.5l1.4-1.4M8 5.2a2.8 2.8 0 1 0 0 5.6a2.8 2.8 0 0 0 0-5.6z",
        "chevron_right" => "M6 3.5l4 4.5-4 4.5",
        "chevron_down" => "M3.5 6l4.5 4 4.5-4",
        "close" => "M4 4l8 8M12 4l-8 8",
        "moon" => "M11 2.5a5.5 5.5 0 1 0 2.5 8.5a4.5 4.5 0 0 1-2.5-8.5z",
        "sun" => "M8 4.2a3.8 3.8 0 1 0 0 7.6a3.8 3.8 0 0 0 0-7.6zM8 1.2v1.4M8 13.4v1.4M1.2 8h1.4M13.4 8h1.4M3.2 3.2l1 1M11.8 11.8l1 1M3.2 12.8l1-1M11.8 4.2l1-1",
        "search" => "M7 2.5a4.5 4.5 0 1 0 0 9a4.5 4.5 0 0 0 0-9zM10.5 10.5l3 3",
        "follow" => "M3 8h9M9 4.5L12.5 8 9 11.5",
        "arrow_left" => "M12.5 8h-9M6.5 4.5L3 8l3.5 3.5",
        "arrow_right" => "M3.5 8h9M9.5 4.5L13 8l-3.5 3.5",
        "menu" => "M2.5 4h11M2.5 8h11M2.5 12h11",
        "more" => "M3.5 8h.8M7.6 8h.8M11.7 8h.8",
        "minimize" => "M3.5 8h9",
        "maximize" => "M3.5 3.5h9v9h-9z",
        "restore" => "M3 5h8v8H3zM5 5V3h8v8h-2",
        "dot" => "M8 6.5a1.5 1.5 0 1 0 0 3a1.5 1.5 0 0 0 0-3z",
        _ => "M3 3h10v10H3z",
    };
    format!(
        r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 16 16" width="16" height="16"><path d="{paths}" fill="none" stroke="{stroke}" stroke-width="1.3" stroke-linecap="round" stroke-linejoin="round"/></svg>"##
    )
    .into_bytes()
}
