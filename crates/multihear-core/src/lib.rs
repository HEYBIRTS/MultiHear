// MultiHear-authored portions: GPL-3.0-only with the permission in LICENSE-EXCEPTION.md.
use multihear_config::DevicePolicy;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Failure {
    pub stage: String,
    pub code: Option<i32>,
}

impl Failure {
    pub fn stage(stage: &str) -> Self {
        Self {
            stage: stage.into(),
            code: None,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum DeviceState {
    Available,
    Connecting,
    Connected,
    Reconnecting,
    Disconnected,
    Error,
}

#[derive(Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Device {
    pub id: String,
    pub name: String,
    pub paired: Option<bool>,
    pub available: bool,
    pub state: DeviceState,
    pub policy: DevicePolicy,
    pub error: Option<Failure>,
}

#[derive(Clone, Serialize, Deserialize)]
pub struct Diagnostic {
    pub time: u64,
    pub event: String,
    pub code: Option<i32>,
}

#[derive(Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RenderEndpoint {
    pub id: String,
    pub name: String,
}

#[derive(Clone, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CaptureInventory {
    pub default_id: Option<String>,
    pub endpoints: Option<Vec<RenderEndpoint>>,
    pub error: Option<Failure>,
}

#[derive(Clone, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Snapshot {
    pub epoch: String,
    pub revision: u64,
    pub scanning: bool,
    pub devices: Vec<Device>,
    pub connected: usize,
    pub output: Option<String>,
    #[serde(default)]
    pub default_output_id: Option<String>,
    #[serde(default)]
    pub render_endpoints: Option<Vec<RenderEndpoint>>,
    #[serde(default)]
    pub audio_input: Option<Box<CaptureInventory>>,
    pub discovery_error: Option<Failure>,
    pub output_error: Option<Failure>,
    pub diagnostics: Vec<Diagnostic>,
}

#[derive(Clone, Deserialize, Serialize)]
#[serde(tag = "type", rename_all = "camelCase")]
pub enum Action {
    Connect { id: String },
    Disconnect { id: String },
    SetPolicy { id: String, policy: DevicePolicy },
    Refresh,
    DisconnectAll,
    ConnectTrusted,
}

#[cfg(windows)]
mod manager;
#[cfg(windows)]
pub use manager::Manager;
