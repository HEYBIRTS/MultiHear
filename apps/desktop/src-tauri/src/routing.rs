// MultiHear-authored portions: GPL-3.0-only with the permission in LICENSE-EXCEPTION.md.
use multihear_audio::AudioSession;
use multihear_core::{DeviceState, Snapshot};

static ROUTING: std::sync::Mutex<()> = std::sync::Mutex::new(());

pub fn phones(snapshot: &Snapshot) -> Vec<String> {
    snapshot
        .devices
        .iter()
        .filter(|d| d.state == DeviceState::Connected && d.paired == Some(true))
        .map(|d| d.id.clone())
        .collect()
}

fn apply(ids: &[String], selection: Option<Option<String>>) -> Result<(), &'static str> {
    let _guard = ROUTING.lock().map_err(|_| "routeFailed")?;
    let prefs = multihear_config::load()
        .map_err(|_| "saveSettings")?
        .preferences;
    let audio = AudioSession::initialize().map_err(|_| "routeFailed")?;
    let outputs = audio
        .output_inventory()
        .and_then(|i| i.endpoints)
        .map_err(|_| "routeFailed")?;
    let available = |id: &str| outputs.iter().any(|d| d.id == id);
    let previous = prefs
        .preferred_output_id
        .as_deref()
        .filter(|id| available(id));
    let target = selection.as_ref().map_or(previous, |s| s.as_deref());
    if target.is_some_and(|id| !available(id)) {
        return Err("routeFailed");
    }
    let phones: Vec<_> = ids.iter().map(String::as_str).collect();
    audio
        .route_phones(&phones, target)
        .map_err(|_| "routeFailed")?;
    if let Some(id) = selection {
        let previous = previous.map(str::to_owned);
        let mut updated = prefs;
        updated.preferred_output_id = id;
        if multihear_config::save(&updated).is_err() {
            let _ = audio.route_phones(&phones, previous.as_deref());
            return Err("saveSettings");
        }
    }
    Ok(())
}

pub async fn restore(ids: Vec<String>) -> bool {
    if ids.is_empty() {
        return true;
    }
    matches!(
        tokio::task::spawn_blocking(move || apply(&ids, None)).await,
        Ok(Ok(()))
    )
}

#[tauri::command]
pub async fn set_phone_output(id: Option<String>) -> Result<(), &'static str> {
    let snapshot = crate::agent_snapshot(String::new(), 0)
        .await
        .map_err(|_| "routeFailed")?;
    let ids = phones(&snapshot);
    tokio::task::spawn_blocking(move || apply(&ids, Some(id)))
        .await
        .map_err(|_| "routeFailed")?
}
