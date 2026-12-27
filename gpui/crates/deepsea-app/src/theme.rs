//! Approved Porcelain (light) and Obsidian (dark) design tokens.

use gpui::{Rgba, rgb};
use deepsea_core::Theme;

#[derive(Debug, Clone, Copy)]
pub struct Palette {
    pub bg: u32,
    pub sidebar: u32,
    pub panel: u32,
    pub panel_alt: u32,
    pub border: u32,
    pub border_soft: u32,
    pub text: u32,
    pub text_muted: u32,
    pub text_faint: u32,
    pub accent: u32,
    pub accent_bg: u32,
    pub accent_text: u32,
    pub green: u32,
    pub green_bg: u32,
    pub red: u32,
    pub red_bg: u32,
    pub amber: u32,
    pub selection: u32,
    pub input_bg: u32,
    pub button_bg: u32,
    pub button_hover: u32,
    pub header_bg: u32,
    pub tab_bg: u32,
    pub badge_bg: u32,
    pub overlay: u32,
    /// Integrated 40px titlebar / statusbar / sidebar surface.
    pub titlebar: u32,
    /// 1px divider between the sidebar icon and its chevron in the split button.
    pub split_divider: u32,
    pub start_bg: u32,
    pub start_fg: u32,
    pub disabled: u32,
    pub logo: u32,
    pub live_bg: u32,
    pub stop: u32,
}

pub const DARK: Palette = Palette {
    bg: 0x14161a,
    sidebar: 0x191c21,
    panel: 0x14161a,
    panel_alt: 0x191c21,
    border: 0x343a43,
    border_soft: 0x252a31,
    text: 0xe7ebf1,
    text_muted: 0xb1bccb,
    text_faint: 0x8b94a2,
    accent: 0xa3cdff,
    accent_bg: 0x233d60,
    accent_text: 0xe7ebf1,
    green: 0x79c9a4,
    green_bg: 0x20372d,
    red: 0xffa397,
    red_bg: 0x482828,
    amber: 0xe0b36a,
    selection: 0x233d60,
    input_bg: 0x14161a,
    button_bg: 0x1f2329,
    button_hover: 0x21252b,
    header_bg: 0x21252c,
    tab_bg: 0x191c21,
    badge_bg: 0x30353d,
    overlay: 0x14161a,
    titlebar: 0x191c21,
    split_divider: 0x456388,
    start_bg: 0x98c7ff,
    start_fg: 0x0e2238,
    disabled: 0x818c99,
    logo: 0xe5eef8,
    live_bg: 0x482828,
    stop: 0xffa397,
};

pub const LIGHT: Palette = Palette {
    bg: 0xffffff,
    sidebar: 0xf6f7f9,
    panel: 0xffffff,
    panel_alt: 0xf6f7f9,
    border: 0xdadfe6,
    border_soft: 0xebeef2,
    text: 0x171c25,
    text_muted: 0x536172,
    text_faint: 0x6b7788,
    accent: 0x144b86,
    accent_bg: 0xe1edfc,
    accent_text: 0x144b86,
    green: 0x216a50,
    green_bg: 0xe6f4eb,
    red: 0xa13c3c,
    red_bg: 0xfbebeb,
    amber: 0xa16514,
    selection: 0xe1edfc,
    input_bg: 0xffffff,
    button_bg: 0xffffff,
    button_hover: 0xf0f2f5,
    header_bg: 0xeef0f4,
    tab_bg: 0xf6f7f9,
    badge_bg: 0xeaedf1,
    overlay: 0xffffff,
    titlebar: 0xf6f7f9,
    split_divider: 0xc2d7f0,
    start_bg: 0x19538f,
    start_fg: 0xffffff,
    disabled: 0x8190a0,
    logo: 0x16477e,
    live_bg: 0xfce6e3,
    stop: 0xad423a,
};

pub fn palette(theme: Theme) -> Palette {
    match theme {
        Theme::Dark => DARK,
        Theme::Light => LIGHT,
    }
}

pub fn c(hex: u32) -> Rgba {
    rgb(hex)
}

/// Approved protocol badge fill/ink from `colors.json` (`lightFill/lightInk`).
pub fn protocol_badge(theme: Theme, protocol: &str) -> (u32, u32) {
    let name = protocol.trim().to_ascii_uppercase();
    let family = if name.starts_with("TCP") {
        "TCP"
    } else if name.starts_with("UDP") {
        "UDP"
    } else if name.starts_with("DNS") || name.contains("MDNS") || name.contains("LLMNR") {
        "DNS"
    } else if name.starts_with("TLS") || name.contains("DTLS") {
        "TLS"
    } else if name.starts_with("HTTP") {
        "HTTP"
    } else if name.starts_with("QUIC") || name.starts_with("GQUIC") {
        "QUIC"
    } else if name == "ARP" || name.starts_with("ICMP") {
        "CONTROL"
    } else {
        "OTHER"
    };
    match (theme, family) {
        (Theme::Light, "TCP") => (0xdfecfe, 0x194e91),
        (Theme::Light, "UDP") => (0xddf3fa, 0x095c7b),
        (Theme::Light, "DNS") => (0xfaefd5, 0x794f0b),
        (Theme::Light, "TLS") => (0xd9f2ed, 0x095e57),
        (Theme::Light, "HTTP") => (0xfce8d9, 0x8d4515),
        (Theme::Light, "QUIC") => (0xe6eafb, 0x394e8b),
        (Theme::Light, "CONTROL") => (0xe7efe0, 0x425d28),
        (Theme::Light, _) => (0xeaedf1, 0x475567),
        (Theme::Dark, "TCP") => (0x233c5c, 0xaed1ff),
        (Theme::Dark, "UDP") => (0x173b49, 0x98e0f6),
        (Theme::Dark, "DNS") => (0x463615, 0xffda8c),
        (Theme::Dark, "TLS") => (0x143f3b, 0x8de4d6),
        (Theme::Dark, "HTTP") => (0x4a3022, 0xffc69e),
        (Theme::Dark, "QUIC") => (0x303955, 0xbccbff),
        (Theme::Dark, "CONTROL") => (0x303e25, 0xc6e3a7),
        (Theme::Dark, _) => (0x30353d, 0xcfd6df),
    }
}

/// Platform-appropriate UI and monospace font families (no bundled third-party font).
pub fn ui_font() -> &'static str {
    if cfg!(target_os = "windows") {
        "Segoe UI"
    } else if cfg!(target_os = "macos") {
        ".AppleSystemUIFont"
    } else {
        "DejaVu Sans"
    }
}

pub fn mono_font() -> &'static str {
    if cfg!(target_os = "windows") {
        "Cascadia Mono"
    } else if cfg!(target_os = "macos") {
        "Menlo"
    } else {
        "DejaVu Sans Mono"
    }
}

/// Convert a 6-digit hex colour from the engine's coloring rules into an Rgba.
pub fn parse_hex_color(hex: &str) -> Option<Rgba> {
    let hex = hex.trim().trim_start_matches('#');
    if hex.len() != 6 {
        return None;
    }
    u32::from_str_radix(hex, 16).ok().map(rgb)
}

/// Linear blend of two colours with `t` in 0..=1 (0 = a, 1 = b).
pub fn blend(a: Rgba, b: Rgba, t: f32) -> Rgba {
    let t = t.clamp(0.0, 1.0);
    Rgba {
        r: a.r + (b.r - a.r) * t,
        g: a.g + (b.g - a.g) * t,
        b: a.b + (b.b - a.b) * t,
        a: 1.0,
    }
}

/// Perceived luminance of a colour (0 = black, 1 = white).
pub fn luminance(color: Rgba) -> f32 {
    0.2126 * color.r + 0.7152 * color.g + 0.0722 * color.b
}

/// Colours for a packet row. In the light theme the engine's own colouring rules are used
/// verbatim; in the dark theme the engine background is blended over the panel colour and
/// the engine foreground is tinted into a readable accent so severity cues remain visible.
pub fn row_colors(theme: Theme, p: &Palette, bg_hex: Option<&str>, fg_hex: Option<&str>) -> (Rgba, Rgba) {
    let panel = c(p.panel);
    let text = c(p.text);
    match theme {
        Theme::Light => {
            let bg = bg_hex.and_then(parse_hex_color).unwrap_or(panel);
            let fg = fg_hex.and_then(parse_hex_color).unwrap_or(text);
            (bg, fg)
        }
        Theme::Dark => {
            let Some(bg) = bg_hex.and_then(parse_hex_color) else {
                return (panel, text);
            };
            let row_bg = match fg_hex.and_then(parse_hex_color) {
                Some(_fg) => {
                    if luminance(bg) < 0.35 {
                        // Dark engine background (e.g. red severity rule): keep a hint of it.
                        blend(panel, bg, 0.35)
                    } else {
                        blend(panel, bg, 0.16)
                    }
                }
                None => blend(panel, bg, 0.14),
            };
            let fg = match fg_hex.and_then(parse_hex_color) {
                Some(fg) if luminance(bg) >= 0.55 => {
                    let muted = c(p.text_muted);
                    blend(text, blend(muted, fg, 0.75), 0.30)
                }
                Some(fg) => blend(c(p.amber), fg, 0.55),
                None => text,
            };
            (row_bg, fg)
        }
    }
}
