//! User preferences: mode, density, layout and theme persistence.
//!
//! Loads from `$DEEPSEA_GPUI_CONFIG` or `~/.config/deepsea/gpui-preferences.json`
//! (Linux/macOS) or `%APPDATA%\deepsea\gpui-preferences.json` (Windows).
//! Safe defaults on missing/malformed files; temp+rename write.

use serde::{Deserialize, Serialize};
use std::fs;
use std::io::Write;
use std::path::PathBuf;

use deepsea_core::{Theme, View};

/// UI mode: Simple (saved as `compact`, the default) or Focus.
///
/// The legacy `professional` preference is a compatibility alias for Simple
/// with the independent Extended Toolbar option enabled; see `Preferences`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Mode {
    Compact,
    Focus,
}

impl Default for Mode {
    fn default() -> Self {
        Mode::Compact
    }
}

impl Mode {
    pub fn as_str(self) -> &'static str {
        match self {
            Mode::Compact => "compact",
            Mode::Focus => "focus",
        }
    }

    pub fn display_name(self) -> &'static str {
        match self {
            Mode::Compact => "Simple",
            Mode::Focus => "Focus",
        }
    }

    pub fn from_str(s: &str) -> Option<Self> {
        match s.trim().to_ascii_lowercase().as_str() {
            "compact" | "simple" => Some(Mode::Compact),
            "professional" => Some(Mode::Compact),
            "focus" => Some(Mode::Focus),
            _ => None,
        }
    }
}

/// Sidebar rail presentation. Independent of mode, theme, density and layout.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum SidebarMode {
    Icons,
    Expanded,
    Hidden,
}

impl SidebarMode {
    pub fn as_str(self) -> &'static str {
        match self {
            SidebarMode::Icons => "icons",
            SidebarMode::Expanded => "expanded",
            SidebarMode::Hidden => "hidden",
        }
    }

    pub fn from_str(s: &str) -> Option<Self> {
        match s.trim().to_ascii_lowercase().as_str() {
            "icons" => Some(SidebarMode::Icons),
            "expanded" => Some(SidebarMode::Expanded),
            "hidden" => Some(SidebarMode::Hidden),
            _ => None,
        }
    }
}

/// Display density: compact (default), standard, or comfortable.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Density {
    Compact,
    Standard,
    Comfortable,
}

impl Default for Density {
    fn default() -> Self {
        Density::Compact
    }
}

impl Density {
    pub fn as_str(self) -> &'static str {
        match self {
            Density::Compact => "compact",
            Density::Standard => "standard",
            Density::Comfortable => "comfortable",
        }
    }

    pub fn from_str(s: &str) -> Option<Self> {
        match s.trim().to_ascii_lowercase().as_str() {
            "compact" => Some(Density::Compact),
            "standard" => Some(Density::Standard),
            "comfortable" => Some(Density::Comfortable),
            _ => None,
        }
    }
}

/// Pane layout: A (default 3-pane), B, C, or D.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Layout {
    A,
    B,
    C,
    D,
}

impl Default for Layout {
    fn default() -> Self {
        Layout::A
    }
}

impl Layout {
    pub fn as_str(self) -> &'static str {
        match self {
            Layout::A => "A",
            Layout::B => "B",
            Layout::C => "C",
            Layout::D => "D",
        }
    }

    pub fn from_str(s: &str) -> Option<Self> {
        match s.trim().to_ascii_uppercase().as_str() {
            "A" => Some(Layout::A),
            "B" => Some(Layout::B),
            "C" => Some(Layout::C),
            "D" => Some(Layout::D),
            _ => None,
        }
    }
}

/// User preferences: theme, mode, toolbar density, layout, sidebar rail, split
/// ratios, last navigation view and the display-filter history/favourites.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Preferences {
    pub theme: Theme,
    pub mode: Mode,
    pub density: Density,
    pub layout: Layout,
    /// Independent "Extended Toolbar" option: two-row toolbar (80 px).
    pub extended_toolbar: bool,
    /// Show optional engine columns such as Delta and Flags in the packet grid.
    pub show_extra_columns: bool,
    /// Manual sidebar rail override (`None` = mode default: Simple icons, Focus hidden).
    pub sidebar: Option<SidebarMode>,
    /// Last non-hidden rail presentation, restored when leaving Hidden.
    pub sidebar_remembered: SidebarMode,
    /// Fraction of the work area height used by the packet list (default 0.52).
    pub split_vertical: f32,
    /// Fraction of the work area width used by the protocol tree (default 0.5).
    pub split_bottom: f32,
    /// Manual bytes-per-row choice (8, 16 or 32); `None` = automatic.
    pub bytes_per_row: Option<u8>,
    pub view: View,
    /// Most recently applied non-empty filters, newest first.
    pub filter_history: Vec<String>,
    /// Filters the user pinned as favourites.
    pub filter_favorites: Vec<String>,
}

pub const DEFAULT_SPLIT_VERTICAL: f32 = 0.52;
pub const DEFAULT_SPLIT_BOTTOM: f32 = 0.5;

impl Default for Preferences {
    fn default() -> Self {
        Self {
            theme: Theme::Dark,
            mode: Mode::Compact,
            density: Density::Compact,
            layout: Layout::A,
            extended_toolbar: false,
            show_extra_columns: false,
            sidebar: None,
            sidebar_remembered: SidebarMode::Icons,
            split_vertical: DEFAULT_SPLIT_VERTICAL,
            split_bottom: DEFAULT_SPLIT_BOTTOM,
            bytes_per_row: None,
            view: View::Packets,
            filter_history: Vec::new(),
            filter_favorites: Vec::new(),
        }
    }
}

/// Wire form used to read preferences, including the legacy `professional`
/// mode alias that becomes Simple + Extended Toolbar.
#[derive(Deserialize)]
struct PreferencesRepr {
    #[serde(default)]
    theme: Option<Theme>,
    #[serde(default)]
    mode: Option<String>,
    #[serde(default)]
    density: Option<Density>,
    #[serde(default)]
    layout: Option<Layout>,
    #[serde(default)]
    extended_toolbar: Option<bool>,
    #[serde(default)]
    show_extra_columns: Option<bool>,
    #[serde(default)]
    sidebar: Option<SidebarMode>,
    #[serde(default)]
    sidebar_hidden: Option<bool>,
    #[serde(default)]
    sidebar_remembered: Option<SidebarMode>,
    #[serde(default)]
    split_vertical: Option<f32>,
    #[serde(default)]
    split_bottom: Option<f32>,
    #[serde(default)]
    bytes_per_row: Option<u8>,
    #[serde(default)]
    view: Option<View>,
    #[serde(default)]
    filter_history: Vec<String>,
    #[serde(default)]
    filter_favorites: Vec<String>,
}

impl<'de> Deserialize<'de> for Preferences {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let raw = PreferencesRepr::deserialize(deserializer)?;
        let default = Preferences::default();
        let legacy_professional = raw
            .mode
            .as_deref()
            .is_some_and(|m| m.trim().eq_ignore_ascii_case("professional"));
        let mode = raw
            .mode
            .as_deref()
            .and_then(Mode::from_str)
            .unwrap_or(default.mode);
        let sidebar = match raw.sidebar {
            Some(s) => Some(s),
            None if raw.sidebar_hidden == Some(true) => Some(SidebarMode::Hidden),
            None => None,
        };
        let remembered = raw
            .sidebar_remembered
            .or_else(|| match sidebar {
                Some(SidebarMode::Hidden) | None => None,
                Some(s) => Some(s),
            })
            .unwrap_or(default.sidebar_remembered);
        let bytes_per_row = raw.bytes_per_row.filter(|n| matches!(n, 8 | 16 | 32));
        Ok(Preferences {
            theme: raw.theme.unwrap_or(default.theme),
            mode,
            density: raw.density.unwrap_or(default.density),
            layout: raw.layout.unwrap_or(default.layout),
            extended_toolbar: raw.extended_toolbar.unwrap_or(legacy_professional),
            show_extra_columns: raw.show_extra_columns.unwrap_or(false),
            sidebar,
            sidebar_remembered: remembered,
            split_vertical: raw
                .split_vertical
                .filter(|v| v.is_finite())
                .map(|v| v.clamp(0.25, 0.8))
                .unwrap_or(default.split_vertical),
            split_bottom: raw
                .split_bottom
                .filter(|v| v.is_finite())
                .map(|v| v.clamp(0.25, 0.75))
                .unwrap_or(default.split_bottom),
            bytes_per_row,
            view: raw.view.unwrap_or(default.view),
            filter_history: raw.filter_history,
            filter_favorites: raw.filter_favorites,
        })
    }
}

impl Preferences {
    pub const MAX_FILTER_HISTORY: usize = 20;
    pub const MAX_FILTER_FAVORITES: usize = 20;

    /// Remember an applied filter as the newest history entry. Empty filters
    /// and consecutive duplicates are ignored. Returns true when the list
    /// changed.
    pub fn record_filter(&mut self, filter: &str) -> bool {
        let filter = filter.trim();
        if filter.is_empty() {
            return false;
        }
        if self.filter_history.first().map(String::as_str) == Some(filter) {
            return false;
        }
        self.filter_history.retain(|f| f != filter);
        self.filter_history.insert(0, filter.to_string());
        self.filter_history.truncate(Self::MAX_FILTER_HISTORY);
        true
    }

    pub fn is_favorite(&self, filter: &str) -> bool {
        let filter = filter.trim();
        !filter.is_empty() && self.filter_favorites.iter().any(|f| f == filter)
    }

    /// Pin or unpin a filter. Returns the new favourite state; an empty filter
    /// is never added and returns false.
    pub fn toggle_favorite(&mut self, filter: &str) -> bool {
        let filter = filter.trim();
        if filter.is_empty() {
            return false;
        }
        if self.is_favorite(filter) {
            self.filter_favorites.retain(|f| f != filter);
            false
        } else {
            self.filter_favorites.insert(0, filter.to_string());
            self.filter_favorites.truncate(Self::MAX_FILTER_FAVORITES);
            true
        }
    }

    pub fn remove_favorite(&mut self, filter: &str) -> bool {
        let before = self.filter_favorites.len();
        self.filter_favorites.retain(|f| f != filter.trim());
        self.filter_favorites.len() != before
    }

    /// The rail presentation actually rendered for a mode: a manual override
    /// wins, otherwise Simple shows icons and Focus hides the rail.
    pub fn effective_sidebar(&self) -> SidebarMode {
        match self.sidebar {
            Some(override_mode) => override_mode,
            None => match self.mode {
                Mode::Compact => SidebarMode::Icons,
                Mode::Focus => SidebarMode::Hidden,
            },
        }
    }

    /// Apply a rail choice. Hidden remembers the last visible presentation so
    /// the split button can restore it. Returns true when anything changed.
    pub fn set_sidebar(&mut self, sidebar: SidebarMode) -> bool {
        let mut changed = self.sidebar != Some(sidebar);
        self.sidebar = Some(sidebar);
        if sidebar != SidebarMode::Hidden && self.sidebar_remembered != sidebar {
            self.sidebar_remembered = sidebar;
            changed = true;
        }
        changed
    }

    /// Drop the manual override so the mode default applies again.
    pub fn clear_sidebar_override(&mut self) -> bool {
        let changed = self.sidebar.is_some();
        self.sidebar = None;
        changed
    }

    /// Load preferences from the config file or return defaults.
    /// Safe: malformed files fall back to defaults.
    pub fn load() -> Self {
        match config_path() {
            Some(path) => Self::load_from(&path),
            None => Self::default(),
        }
    }

    pub fn load_from(path: &std::path::Path) -> Self {
        match fs::read_to_string(path) {
            Ok(json) => serde_json::from_str(&json).unwrap_or_default(),
            Err(_) => Self::default(),
        }
    }

    /// Save preferences to the config file.
    /// Uses temp+rename for atomicity; logs errors but does not fail.
    pub fn save(&self) {
        if let Some(path) = config_path() {
            let _ = self.save_to(&path);
        }
    }

    pub fn save_to(&self, path: &std::path::Path) -> std::io::Result<()> {
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent)?;
        }
        let json = serde_json::to_string_pretty(self)
            .map_err(|e| std::io::Error::new(std::io::ErrorKind::InvalidData, e))?;
        let temp = path.with_extension("tmp");
        let mut file = fs::File::create(&temp)?;
        file.write_all(json.as_bytes())?;
        file.flush()?;
        fs::rename(&temp, path)
    }
}

/// Determine the config file path, respecting $DEEPSEA_GPUI_CONFIG.
fn config_path() -> Option<PathBuf> {
    if let Ok(custom) = std::env::var("DEEPSEA_GPUI_CONFIG") {
        return Some(PathBuf::from(custom));
    }
    if cfg!(target_os = "windows") {
        std::env::var_os("APPDATA").map(|appdata| {
            PathBuf::from(appdata)
                .join("deepsea")
                .join("gpui-preferences.json")
        })
    } else {
        // Linux/macOS: ~/.config/deepsea/gpui-preferences.json
        std::env::var_os("XDG_CONFIG_HOME")
            .map(PathBuf::from)
            .or_else(|| {
                std::env::var_os("HOME").map(|home| PathBuf::from(home).join(".config"))
            })
            .map(|base| base.join("deepsea").join("gpui-preferences.json"))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn mode_roundtrip() {
        assert_eq!(Mode::from_str("compact"), Some(Mode::Compact));
        assert_eq!(Mode::from_str("simple"), Some(Mode::Compact));
        // Compatibility alias: the legacy id still parses, as Simple.
        assert_eq!(Mode::from_str("Professional"), Some(Mode::Compact));
        assert_eq!(Mode::from_str("FOCUS"), Some(Mode::Focus));
        assert_eq!(Mode::from_str("unknown"), None);
        assert_eq!(Mode::Compact.as_str(), "compact");
        assert_eq!(Mode::Compact.display_name(), "Simple");
        assert_eq!(Mode::Focus.display_name(), "Focus");
    }

    #[test]
    fn density_roundtrip() {
        assert_eq!(Density::from_str("compact"), Some(Density::Compact));
        assert_eq!(Density::from_str("Standard"), Some(Density::Standard));
        assert_eq!(Density::from_str("COMFORTABLE"), Some(Density::Comfortable));
        assert_eq!(Density::from_str("unknown"), None);
        assert_eq!(Density::Standard.as_str(), "standard");
    }

    #[test]
    fn layout_roundtrip() {
        assert_eq!(Layout::from_str("a"), Some(Layout::A));
        assert_eq!(Layout::from_str("B"), Some(Layout::B));
        assert_eq!(Layout::from_str("c"), Some(Layout::C));
        assert_eq!(Layout::from_str("D"), Some(Layout::D));
        assert_eq!(Layout::from_str("E"), None);
        assert_eq!(Layout::A.as_str(), "A");
    }

    #[test]
    fn sidebar_mode_roundtrip() {
        assert_eq!(SidebarMode::from_str("icons"), Some(SidebarMode::Icons));
        assert_eq!(SidebarMode::from_str("Expanded"), Some(SidebarMode::Expanded));
        assert_eq!(SidebarMode::from_str("HIDDEN"), Some(SidebarMode::Hidden));
        assert_eq!(SidebarMode::from_str("wide"), None);
        assert_eq!(SidebarMode::Hidden.as_str(), "hidden");
    }

    #[test]
    fn preferences_defaults() {
        let prefs = Preferences::default();
        assert_eq!(prefs.theme, Theme::Dark);
        assert_eq!(prefs.mode, Mode::Compact);
        assert_eq!(prefs.density, Density::Compact);
        assert_eq!(prefs.layout, Layout::A);
        assert_eq!(prefs.view, View::Packets);
        assert!(!prefs.extended_toolbar, "Simple one-row toolbar is the default");
        assert_eq!(prefs.sidebar, None, "no manual rail override by default");
        assert_eq!(prefs.effective_sidebar(), SidebarMode::Icons);
        assert_eq!(prefs.split_vertical, DEFAULT_SPLIT_VERTICAL);
        assert_eq!(prefs.split_bottom, DEFAULT_SPLIT_BOTTOM);
        assert_eq!(prefs.bytes_per_row, None);
    }

    #[test]
    fn sidebar_override_is_independent_of_mode_toolbar_and_theme() {
        let mut prefs = Preferences::default();
        prefs.mode = Mode::Focus;
        assert_eq!(prefs.effective_sidebar(), SidebarMode::Hidden);
        assert!(prefs.set_sidebar(SidebarMode::Expanded));
        assert_eq!(prefs.effective_sidebar(), SidebarMode::Expanded);
        // Toggling the Extended Toolbar or the theme never touches the rail.
        let mut toggled = prefs.clone();
        toggled.extended_toolbar = true;
        toggled.theme = Theme::Light;
        toggled.layout = Layout::C;
        assert_eq!(toggled.effective_sidebar(), SidebarMode::Expanded);
        assert_eq!(toggled.sidebar_remembered, SidebarMode::Expanded);
        // Hidden remembers the last visible presentation.
        assert!(prefs.set_sidebar(SidebarMode::Hidden));
        assert_eq!(prefs.effective_sidebar(), SidebarMode::Hidden);
        assert_eq!(prefs.sidebar_remembered, SidebarMode::Expanded);
        assert!(prefs.clear_sidebar_override());
        assert_eq!(prefs.effective_sidebar(), SidebarMode::Hidden, "Focus default");
    }

    #[test]
    fn preferences_json_roundtrip() {
        let prefs = Preferences {
            theme: Theme::Light,
            mode: Mode::Compact,
            density: Density::Standard,
            layout: Layout::B,
            extended_toolbar: true,
            sidebar: Some(SidebarMode::Expanded),
            sidebar_remembered: SidebarMode::Expanded,
            split_vertical: 0.6,
            split_bottom: 0.4,
            bytes_per_row: Some(8),
            view: View::Statistics,
            ..Preferences::default()
        };
        let json = serde_json::to_string(&prefs).unwrap();
        let parsed: Preferences = serde_json::from_str(&json).unwrap();
        assert_eq!(parsed, prefs);
        // The saved mode id stays `compact`; there is no professional mode to write.
        assert!(json.contains("\"mode\":\"compact\""), "{json}");
        assert!(!json.contains("professional"), "{json}");
    }

    #[test]
    fn preferences_malformed_json_fallback() {
        let parsed: Preferences = serde_json::from_str("{\"invalid\": true}").unwrap_or_default();
        assert_eq!(parsed, Preferences::default());
        assert_eq!(Preferences::load_from(std::path::Path::new("/nonexistent/deepsea.json")), Preferences::default());
    }

    #[test]
    fn preferences_save_and_load_roundtrip() {
        let dir = std::env::temp_dir().join(format!(
            "deepsea-prefs-test-{}",
            std::process::id()
        ));
        let path = dir.join("gpui-preferences.json");
        let _ = std::fs::remove_dir_all(&dir);
        let prefs = Preferences {
            theme: Theme::Light,
            mode: Mode::Focus,
            density: Density::Comfortable,
            layout: Layout::D,
            extended_toolbar: true,
            sidebar: Some(SidebarMode::Icons),
            sidebar_remembered: SidebarMode::Icons,
            split_vertical: 0.45,
            split_bottom: 0.55,
            bytes_per_row: Some(32),
            view: View::Preferences,
            ..Preferences::default()
        };
        prefs.save_to(&path).expect("save preferences");
        assert_eq!(Preferences::load_from(&path), prefs);
        // Malformed persisted file must fall back safely.
        std::fs::write(&path, "{not json").unwrap();
        assert_eq!(Preferences::load_from(&path), Preferences::default());
        // Missing file returns defaults.
        std::fs::remove_dir_all(&dir).unwrap();
        assert_eq!(Preferences::load_from(&path), Preferences::default());
    }

    #[test]
    fn legacy_professional_preference_maps_to_simple_with_extended_toolbar() {
        let parsed: Preferences = serde_json::from_str(
            "{\"mode\":\"professional\",\"layout\":\"C\",\"density\":\"comfortable\",\"sidebar\":\"expanded\"}",
        )
        .unwrap();
        assert_eq!(parsed.mode, Mode::Compact, "legacy alias resolves to Simple");
        assert!(parsed.extended_toolbar, "legacy alias keeps the two-row toolbar");
        // The user's own layout, density and rail setting are retained.
        assert_eq!(parsed.layout, Layout::C);
        assert_eq!(parsed.density, Density::Comfortable);
        assert_eq!(parsed.effective_sidebar(), SidebarMode::Expanded);

        // An explicit Extended Toolbar choice wins over the alias, either way.
        let parsed: Preferences =
            serde_json::from_str("{\"mode\":\"professional\",\"extended_toolbar\":false}").unwrap();
        assert!(!parsed.extended_toolbar);
        let parsed: Preferences =
            serde_json::from_str("{\"mode\":\"compact\",\"extended_toolbar\":true}").unwrap();
        assert_eq!(parsed.mode, Mode::Compact);
        assert!(parsed.extended_toolbar);
    }

    #[test]
    fn preferences_partial_json_uses_defaults() {
        let parsed: Preferences = serde_json::from_str("{\"mode\":\"focus\"}").unwrap();
        assert_eq!(parsed.mode, Mode::Focus);
        assert!(!parsed.extended_toolbar);
        assert_eq!(parsed.theme, Theme::Dark);
        assert_eq!(parsed.density, Density::Compact);
        assert_eq!(parsed.layout, Layout::A);
        assert_eq!(parsed.view, View::Packets);

        let parsed: Preferences = serde_json::from_str("{\"view\":\"statistics\"}").unwrap();
        assert_eq!(parsed.view, View::Statistics);
        assert_eq!(parsed.mode, Mode::Compact);
    }

    #[test]
    fn out_of_range_split_and_bytes_values_fall_back() {
        let parsed: Preferences = serde_json::from_str(
            "{\"split_vertical\":0.0,\"split_bottom\":9.0,\"bytes_per_row\":7}",
        )
        .unwrap();
        assert_eq!(parsed.split_vertical, 0.25);
        assert_eq!(parsed.split_bottom, 0.75);
        assert_eq!(parsed.bytes_per_row, None, "only 8, 16 and 32 are accepted");
    }

    #[test]
    fn filter_history_records_newest_first_without_duplicates() {
        let mut prefs = Preferences::default();
        assert!(!prefs.record_filter("   "));
        assert!(prefs.record_filter(" dns "));
        assert!(!prefs.record_filter("dns"), "consecutive duplicate ignored");
        assert!(prefs.record_filter("tcp"));
        assert!(prefs.record_filter("dns"), "re-applied filter moves to front");
        assert_eq!(prefs.filter_history, vec!["dns".to_string(), "tcp".to_string()]);
        for i in 0..50 {
            prefs.record_filter(&format!("frame.number == {i}"));
        }
        assert_eq!(prefs.filter_history.len(), Preferences::MAX_FILTER_HISTORY);
        assert_eq!(prefs.filter_history[0], "frame.number == 49");
    }

    #[test]
    fn filter_favorites_toggle_and_persist() {
        let mut prefs = Preferences::default();
        assert!(!prefs.toggle_favorite("  "));
        assert!(!prefs.is_favorite("dns"));
        assert!(prefs.toggle_favorite("dns"));
        assert!(prefs.is_favorite("dns"));
        assert!(prefs.toggle_favorite("tcp.flags.syn == 1"));
        assert_eq!(
            prefs.filter_favorites,
            vec!["tcp.flags.syn == 1".to_string(), "dns".to_string()]
        );
        assert!(!prefs.toggle_favorite("dns"));
        assert!(!prefs.is_favorite("dns"));
        assert!(prefs.remove_favorite("tcp.flags.syn == 1"));
        assert!(!prefs.remove_favorite("tcp.flags.syn == 1"));
        assert!(prefs.filter_favorites.is_empty());

        for i in 0..40 {
            prefs.toggle_favorite(&format!("ip.addr == 10.0.0.{i}"));
        }
        assert_eq!(prefs.filter_favorites.len(), Preferences::MAX_FILTER_FAVORITES);
    }

    #[test]
    fn filter_history_and_favorites_roundtrip_in_json() {
        let mut prefs = Preferences::default();
        prefs.record_filter("dns");
        prefs.record_filter("http");
        prefs.toggle_favorite("dns");
        let json = serde_json::to_string(&prefs).unwrap();
        let parsed: Preferences = serde_json::from_str(&json).unwrap();
        assert_eq!(parsed, prefs);
        assert_eq!(parsed.filter_history, vec!["http".to_string(), "dns".to_string()]);
        assert_eq!(parsed.filter_favorites, vec!["dns".to_string()]);
        // Older files without the fields still load with empty lists.
        let old: Preferences = serde_json::from_str("{\"mode\":\"focus\"}").unwrap();
        assert!(old.filter_history.is_empty());
        assert!(old.filter_favorites.is_empty());
    }
}
