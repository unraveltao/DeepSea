//! DeepSea core: engine adapter, typed model and capture session state (no UI deps).

pub mod engine;
pub mod model;
pub mod session;

pub use engine::{Engine, EngineError, SharkdClient};
pub use model::CheckResult;
pub use model::*;
pub use session::*;
