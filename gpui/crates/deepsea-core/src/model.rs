//! Typed data model for data exchanged with the Wireshark `sharkd` engine.

use serde::{Deserialize, Serialize};

/// Response of sharkd `status`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Status {
    pub frames: u32,
    pub duration: f64,
    #[serde(default)]
    pub filename: Option<String>,
    #[serde(default)]
    pub filesize: Option<i64>,
    #[serde(default)]
    pub columns: Vec<String>,
    #[serde(default)]
    pub column_info: Vec<ColumnInfo>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ColumnInfo {
    #[serde(default)]
    pub title: String,
    #[serde(default)]
    pub format: String,
    #[serde(default)]
    pub visible: bool,
    #[serde(default)]
    pub display: String,
}

/// One row of the packet list (`frames` response item).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct FrameRow {
    pub num: u32,
    #[serde(default)]
    pub c: Vec<String>,
    #[serde(default)]
    pub bg: Option<String>,
    #[serde(default)]
    pub fg: Option<String>,
    /// True when the frame carries at least one packet comment (`ct`).
    #[serde(default)]
    pub ct: bool,
    /// Packet comments in capture order (`comments`).
    #[serde(default)]
    pub comments: Vec<String>,
    /// Marked packet flag (`m`), set by the engine session.
    #[serde(default, rename = "m")]
    pub marked: bool,
    /// Ignored packet flag (`i`), set by the engine session.
    #[serde(default, rename = "i")]
    pub ignored: bool,
}

impl FrameRow {
    pub fn has_comment(&self) -> bool {
        self.ct || !self.comments.is_empty()
    }

    /// Non-empty comments joined for display; `None` when there is nothing to show.
    pub fn comment_text(&self) -> Option<String> {
        let joined = self
            .comments
            .iter()
            .map(|c| c.trim())
            .filter(|c| !c.is_empty())
            .collect::<Vec<_>>()
            .join("; ");
        if joined.is_empty() {
            None
        } else {
            Some(joined)
        }
    }
}

/// A node in the protocol detail tree (`frame` response `tree` item).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct TreeNode {
    #[serde(default)]
    pub l: String,
    #[serde(default)]
    pub f: Option<String>,
    #[serde(default, rename = "fn")]
    pub fn_: Option<String>,
    #[serde(default, rename = "t")]
    pub node_type: Option<String>,
    #[serde(default, rename = "s")]
    pub severity: Option<String>,
    #[serde(default, rename = "e")]
    pub ett: Option<i64>,
    #[serde(default, rename = "n")]
    pub children: Option<Vec<TreeNode>>,
    #[serde(default, rename = "h")]
    pub hit: Option<[u32; 2]>,
    #[serde(default, rename = "i")]
    pub appendix: Option<[u32; 2]>,
    #[serde(default, rename = "g")]
    pub generated: Option<bool>,
    #[serde(default, rename = "v")]
    pub hidden: Option<bool>,
    #[serde(default)]
    pub fnum: Option<u32>,
    #[serde(default)]
    pub url: Option<String>,
}

impl TreeNode {
    pub fn field_name(&self) -> Option<&str> {
        self.fn_.as_deref().or_else(|| self.f.as_deref())
    }

    pub fn is_proto(&self) -> bool {
        self.node_type.as_deref() == Some("proto")
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Follower {
    pub protocol: String,
    /// Follow filter; sharkd emits `null` for protocols without a stream filter (e.g. TLS).
    #[serde(default)]
    pub filter: Option<String>,
    pub stream: u32,
    #[serde(default)]
    pub sub_stream: Option<u32>,
}

/// Decoded `frame` response.
#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
pub struct FrameDetail {
    #[serde(default)]
    pub frame: u32,
    #[serde(default)]
    pub tree: Vec<TreeNode>,
    #[serde(default)]
    pub col: Vec<String>,
    /// Raw captured frame bytes decoded from the engine's base64 payload.
    #[serde(skip)]
    pub bytes: Vec<u8>,
    #[serde(default)]
    pub bg: Option<String>,
    #[serde(default)]
    pub fg: Option<String>,
    /// First packet comment; sharkd returns `comment` as an array of strings.
    #[serde(skip)]
    pub comment: Option<String>,
    /// Every packet comment returned by the engine, in capture order.
    #[serde(skip)]
    pub comments: Vec<String>,
    /// `fol` is an array of `[protocol, filter]` pairs parsed by the engine adapter.
    #[serde(skip)]
    pub fol: Vec<(String, String)>,
    #[serde(default)]
    pub followers: Vec<Follower>,
    #[serde(default, rename = "m")]
    pub marked: bool,
    #[serde(default, rename = "i")]
    pub ignored: bool,
}

/// Decoded follow stream output (`follow` response).
///
/// sharkd returns `shost/sport/sbytes/chost/cport/cbytes` plus an optional
/// `payloads` array of `{n, d (base64), s}` records.
#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
pub struct FollowResult {
    #[serde(default)]
    pub shost: String,
    #[serde(default)]
    pub sport: String,
    #[serde(default)]
    pub sbytes: u64,
    #[serde(default)]
    pub chost: String,
    #[serde(default)]
    pub cport: String,
    #[serde(default)]
    pub cbytes: u64,
    #[serde(default)]
    pub payloads: Vec<FollowPayload>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct FollowPayload {
    #[serde(default)]
    pub n: u32,
    /// Raw payload bytes decoded from sharkd's base64 `d` field.
    #[serde(default)]
    pub data: Vec<u8>,
    #[serde(default)]
    pub server: bool,
}

/// Response of sharkd `info`.
#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
pub struct Info {
    #[serde(default)]
    pub version: String,
    #[serde(default)]
    pub columns: Vec<serde_json::Value>,
    #[serde(default)]
    pub ftypes: Vec<String>,
    #[serde(default)]
    pub protocols: Vec<serde_json::Value>,
    #[serde(default)]
    pub stats: Vec<TapDescriptor>,
    #[serde(default)]
    pub convs: Vec<TapDescriptor>,
    #[serde(default)]
    pub taps: Vec<TapDescriptor>,
    #[serde(default)]
    pub follow: Vec<TapDescriptor>,
}

#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
pub struct TapDescriptor {
    #[serde(default)]
    pub name: String,
    #[serde(default)]
    pub tap: String,
}

/// Result of the sharkd `analyse` method.
#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
pub struct Analyse {
    #[serde(default)]
    pub frames: u32,
    #[serde(default)]
    pub protocols: Vec<String>,
    #[serde(default)]
    pub first: f64,
    #[serde(default)]
    pub last: f64,
}

/// Response of sharkd `check` for a display filter.
#[derive(Debug, Clone, PartialEq)]
pub enum CheckResult {
    Ok { warning: Option<String> },
    Invalid(String),
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn frame_row_deserializes_engine_flags_and_comments() {
        let plain: FrameRow = serde_json::from_str(r#"{"num":1,"c":["1","TCP"]}"#).unwrap();
        assert!(!plain.ct);
        assert!(plain.comments.is_empty());
        assert!(!plain.marked);
        assert!(!plain.ignored);
        assert!(!plain.has_comment());
        assert_eq!(plain.comment_text(), None);

        let flagged: FrameRow = serde_json::from_str(
            r#"{"num":7,"c":[],"ct":true,"comments":["first","  "," second "],"m":true,"i":true}"#,
        )
        .unwrap();
        assert!(flagged.ct);
        assert!(flagged.marked);
        assert!(flagged.ignored);
        assert!(flagged.has_comment());
        assert_eq!(flagged.comment_text().as_deref(), Some("first; second"));
    }

    #[test]
    fn frame_row_comment_text_ignores_blank_comments() {
        let row = FrameRow {
            num: 2,
            c: Vec::new(),
            bg: None,
            fg: None,
            ct: true,
            comments: vec!["   ".into(), "".into()],
            marked: false,
            ignored: true,
        };
        assert!(row.has_comment(), "ct alone marks a commented frame");
        assert_eq!(row.comment_text(), None);
    }
}
