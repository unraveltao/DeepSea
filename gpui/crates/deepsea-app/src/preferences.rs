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

/// UI mode: compact (default), professional, or focus.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Mode {
    Compact,
    Professional,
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
            Mode::Professional => "professional",
            Mode::Focus => "focus",
        }
    }

    pub fn from_str(s: &str) -> Option<Self> {
        match s.trim().to_ascii_lowercase().as_str() {
            "compact" => Some(Mode::Compact),
            "professional" => Some(Mode::Professional),
            "focus" => Some(Mode::Focus),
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

/// User preferences: theme, mode, density, layout, last navigation view and
/// the display-filter history/favourites.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Preferences {
    #[serde(default)]
    pub theme: Theme,
    #[serde(default)]
    pub mode: Mode,
    #[serde(default)]
    pub density: Density,
    #[serde(default)]
    pub layout: Layout,
    #[serde(default)]
    pub view: View,
    /// Most recently applied non-empty filters, newest first.
    #[serde(default)]
    pub filter_history: Vec<String>,
    /// Filters the user pinned as favourites.
    #[serde(default)]
    pub filter_favorites: Vec<String>,
}

impl Default for Preferences {
    fn default() -> Self {
        Self {
            theme: Theme::Dark,
            mode: Mode::Compact,
            density: Density::Compact,
            layout: Layout::A,
            view: View::Packets,
            filter_history: Vec::new(),
            filter_favorites: Vec::new(),
        }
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
        assert_eq!(Mode::from_str("Professional"), Some(Mode::Professional));
        assert_eq!(Mode::from_str("FOCUS"), Some(Mode::Focus));
        assert_eq!(Mode::from_str("unknown"), None);
        assert_eq!(Mode::Compact.as_str(), "compact");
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
    fn preferences_defaults() {
        let prefs = Preferences::default();
        assert_eq!(prefs.theme, Theme::Dark);
        assert_eq!(prefs.mode, Mode::Compact);
        assert_eq!(prefs.density, Density::Compact);
        assert_eq!(prefs.layout, Layout::A);
        assert_eq!(prefs.view, View::Packets);
    }

    #[test]
    fn preferences_json_roundtrip() {
        let prefs = Preferences {
            theme: Theme::Light,
            mode: Mode::Professional,
            density: Density::Standard,
            layout: Layout::B,
            view: View::Statistics,
            ..Preferences::default()
        };
        let json = serde_json::to_string(&prefs).unwrap();
        let parsed: Preferences = serde_json::from_str(&json).unwrap();
        assert_eq!(parsed, prefs);
    }

    #[test]
    fn preferences_malformed_json_fallback() {
        let parsed: Preferences = serde_json::from_str("{\"invalid\": true}").unwrap_or_default();
        assert_eq!(parsed, Preferences::default());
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

    #[test]
    fn preferences_partial_json_uses_defaults() {
        let parsed: Preferences = serde_json::from_str("{\"mode\":\"professional\"}").unwrap();
        assert_eq!(parsed.mode, Mode::Professional);
        assert_eq!(parsed.theme, Theme::Dark);
        assert_eq!(parsed.density, Density::Compact);
        assert_eq!(parsed.layout, Layout::A);
        assert_eq!(parsed.view, View::Packets);

        let parsed: Preferences = serde_json::from_str("{\"view\":\"statistics\"}").unwrap();
        assert_eq!(parsed.view, View::Statistics);
    }
}
