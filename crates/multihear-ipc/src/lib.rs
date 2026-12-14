// MultiHear-authored portions: GPL-3.0-only with the permission in LICENSE-EXCEPTION.md.
use multihear_core::{Action, Failure, Snapshot};
use serde::{Deserialize, Serialize};

#[derive(Deserialize, Serialize)]
#[serde(tag = "type", rename_all = "camelCase")]
pub enum Request {
    Snapshot { epoch: String, revision: u64 },
    Action { action: Action },
    Shutdown,
    ShutdownIfIdle,
}

#[derive(Deserialize, Serialize)]
#[serde(tag = "type", rename_all = "camelCase")]
pub enum Response {
    Snapshot { snapshot: Box<Snapshot> },
    Accepted,
    Error { error: Failure },
}

#[cfg(windows)]
mod pipe;
#[cfg(windows)]
pub use pipe::*;
