// MultiHear-authored portions: GPL-3.0-only with the permission in LICENSE-EXCEPTION.md.
use multihear_audio::AudioSession;
use multihear_core::Failure;
use std::sync::atomic::{AtomicBool, Ordering::SeqCst};
use tauri::Emitter;

static RUNNING: AtomicBool = AtomicBool::new(false);
static STOP: AtomicBool = AtomicBool::new(true);
static MUTED: AtomicBool = AtomicBool::new(false);

pub fn stop() {
    STOP.store(true, SeqCst);
}

#[tauri::command]
pub fn stop_microphone_test() {
    stop();
}

#[tauri::command]
pub fn mute_microphone_test(muted: bool) {
    MUTED.store(muted, SeqCst);
}

fn failure(error: multihear_audio::AudioError) -> Failure {
    Failure {
        stage: error.stage.into(),
        code: error.code,
    }
}

#[tauri::command]
pub async fn output_signal(id: Option<String>) -> Result<serde_json::Value, Failure> {
    tauri::async_runtime::spawn_blocking(move || {
        let audio = AudioSession::initialize().map_err(failure)?;
        let (endpoint, peak) = audio.output_signal(id.as_deref()).map_err(failure)?;
        Ok(serde_json::json!({ "id": endpoint.id, "name": endpoint.name, "peak": peak }))
    })
    .await
    .map_err(|_| Failure::stage("outputSignal"))?
}

#[tauri::command]
pub async fn capture_endpoints() -> Result<serde_json::Value, Failure> {
    tauri::async_runtime::spawn_blocking(|| {
        let audio = AudioSession::initialize().map_err(failure)?;
        let inventory = audio.capture_inventory().map_err(failure)?;
        let endpoints = inventory.endpoints.map_err(failure)?;
        Ok(serde_json::json!({
            "defaultId": inventory.default.map(|endpoint| endpoint.id),
            "endpoints": endpoints.into_iter().map(|endpoint| serde_json::json!({
                "id": endpoint.id, "name": endpoint.name
            })).collect::<Vec<_>>()
        }))
    })
    .await
    .map_err(|_| Failure::stage("microphoneOpen"))?
}

struct TestGuard;
impl Drop for TestGuard {
    fn drop(&mut self) {
        STOP.store(true, SeqCst);
        RUNNING.store(false, SeqCst);
    }
}

#[tauri::command]
pub async fn test_microphone(
    app: tauri::AppHandle,
    window: tauri::WebviewWindow,
    id: Option<String>,
) -> Result<(), Failure> {
    if !window.is_visible().unwrap_or(false) || window.is_minimized().unwrap_or(true) {
        return Err(Failure::stage("microphoneHidden"));
    }
    if RUNNING
        .compare_exchange(false, true, SeqCst, SeqCst)
        .is_err()
    {
        return Err(Failure::stage("microphoneBusy"));
    }
    STOP.store(false, SeqCst);
    MUTED.store(false, SeqCst);
    let guard = TestGuard;
    tauri::async_runtime::spawn_blocking(move || {
        let _guard = guard;
        let audio = AudioSession::initialize().map_err(failure)?;
        audio
            .test_microphone(id.as_deref(), &STOP, &MUTED, |level| {
                let _ = app.emit("multihear-microphone-level", level);
            })
            .map_err(failure)
    })
    .await
    .map_err(|_| Failure::stage("microphoneOpen"))?
}
