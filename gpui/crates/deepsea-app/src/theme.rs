//! Approved Obsidian (dark) and Porcelain (light) design tokens.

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
}

pub const DARK: Palette = Palette {
    bg: 0x111113,
    sidebar: 0x18181b,
    panel: 0x18181b,
    panel_alt: 0x202024,
    border: 0x2d2d32,
    border_soft: 0x27272d,
    text: 0xf0f0f3,
    text_muted: 0x9b9ba5,
    text_faint: 0x686872,
    accent: 0x8bb6e9,
    accent_bg: 0x233148,
    accent_text: 0xe5eef8,
    green: 0x79c9a4,
    green_bg: 0x20372d,
    red: 0xf4a2a4,
    red_bg: 0x3a2024,
    amber: 0xe0b36a,
    selection: 0x233148,
    input_bg: 0x202024,
    button_bg: 0x242428,
    button_hover: 0x2d2d32,
    header_bg: 0x151518,
    tab_bg: 0x18181b,
    badge_bg: 0x202024,
    overlay: 0x0b0b0d,
};

pub const LIGHT: Palette = Palette {
    bg: 0xf7f7f8,
    sidebar: 0xf0f0f2,
    panel: 0xffffff,
    panel_alt: 0xf7f7f8,
    border: 0xe1e1e5,
    border_soft: 0xdedee2,
    text: 0x202024,
    text_muted: 0x686872,
    text_faint: 0x9b9ba5,
    accent: 0x214e86,
    accent_bg: 0xe5eef8,
    accent_text: 0x16365e,
    green: 0x216a50,
    green_bg: 0xe6f4eb,
    red: 0xa13c3c,
    red_bg: 0xfbebeb,
    amber: 0x8a5a12,
    selection: 0xe5eef8,
    input_bg: 0xffffff,
    button_bg: 0xffffff,
    button_hover: 0xf0f0f2,
    header_bg: 0xffffff,
    tab_bg: 0xf0f0f2,
    badge_bg: 0xf0f0f2,
    overlay: 0xffffff,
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
        "Consolas"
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
