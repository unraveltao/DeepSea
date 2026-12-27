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
