// MultiHear-authored portions: GPL-3.0-only with the permission in LICENSE-EXCEPTION.md.
use base64::{Engine, engine::general_purpose::STANDARD};
use minisign_verify::{PublicKey, Signature};
use multihear_config::{Preferences, UpdateChannel};
use multihear_ipc::Request;
use semver::Version;
use serde::Serialize;
use std::{
    sync::Mutex,
    time::{Duration, SystemTime, UNIX_EPOCH},
};
use tauri::{AppHandle, Emitter, Manager, State, Url};
use tauri_plugin_updater::{Update, UpdaterExt};
use tokio::sync::{Mutex as AsyncMutex, oneshot};

const CHECK_INTERVAL: u64 = 24 * 60 * 60;
const MANIFEST_LIMIT: usize = 256 * 1024;
const INSTALLER_LIMIT: usize = 96 * 1024 * 1024;
const REPOSITORY_URL: &str = env!("CARGO_PKG_REPOSITORY");

#[derive(Clone, Default, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct UpdateView {
    stage: &'static str,
    channel: &'static str,
    configured: bool,
    portable: bool,
    repository: Option<String>,
    last_check: Option<u64>,
    release: Option<Release>,
    received: usize,
    total: Option<u64>,
}

#[derive(Clone, Serialize)]
struct Release {
    version: String,
    title: String,
    notes: String,
    date: Option<String>,
    size: Option<u64>,
}

struct Candidate {
    update: Update,
    size: Option<u64>,
    channel: UpdateChannel,
    bytes: Option<Vec<u8>>,
}

#[derive(Default)]
pub struct Updates {
    operation: AsyncMutex<()>,
    session: Mutex<(UpdateView, Option<Candidate>)>,
    cancel: Mutex<Option<oneshot::Sender<()>>>,
}

fn locked<T>(mutex: &Mutex<T>) -> std::sync::MutexGuard<'_, T> {
    mutex.lock().unwrap_or_else(|error| error.into_inner())
}

// A copied executable must never launch the registered application's installer.
fn installed() -> bool {
    use winreg::{RegKey, enums::HKEY_CURRENT_USER};
    let Ok(key) = RegKey::predef(HKEY_CURRENT_USER)
        .open_subkey(r"Software\Microsoft\Windows\CurrentVersion\Uninstall\MultiHear")
    else {
        return false;
    };
    let Ok(location) = key.get_value::<String, _>("InstallLocation") else {
        return false;
    };
    let Ok(uninstall) = key.get_value::<String, _>("UninstallString") else {
        return false;
    };
    let folder = std::path::Path::new(location.trim_matches('"'));
    let expected = folder.join("multihear-desktop.exe");
    folder.is_absolute()
        && folder.join("uninstall.exe").is_file()
        && folder.join("uninstall.exe") == std::path::Path::new(uninstall.trim_matches('"'))
        && expected.canonicalize().is_ok_and(|path| {
            std::env::current_exe()
                .and_then(|p| p.canonicalize())
                .is_ok_and(|exe| path == exe)
        })
}

fn source() -> Option<(&'static str, &'static str)> {
    let (repo, key) = (
        REPOSITORY_URL.strip_prefix("https://github.com/")?,
        include_str!("../updater.pub").trim(),
    );
    let (owner, name) = repo.split_once('/')?;
    if ![owner, name].iter().all(|part| {
        !part.is_empty()
            && *part != "."
            && *part != ".."
            && part
                .bytes()
                .all(|c| c.is_ascii_alphanumeric() || b"_.-".contains(&c))
    }) || decode_key(key).is_err()
    {
        return None;
    }
    Some((repo, key))
}

fn decode_text(value: &str) -> Result<String, &'static str> {
    STANDARD
        .decode(value.trim())
        .ok()
        .and_then(|bytes| String::from_utf8(bytes).ok())
        .ok_or("updateSignatureError")
}

fn decode_key(key: &str) -> Result<PublicKey, &'static str> {
    PublicKey::decode(&decode_text(key)?).map_err(|_| "updateSignatureError")
}

fn verify_manifest(
    bytes: &[u8],
    signature: &[u8],
    key: &str,
) -> Result<serde_json::Value, &'static str> {
    let signature = std::str::from_utf8(signature).map_err(|_| "updateSignatureError")?;
    let signature =
        Signature::decode(&decode_text(signature)?).map_err(|_| "updateSignatureError")?;
    decode_key(key)?
        .verify(bytes, &signature, true)
        .map_err(|_| "updateSignatureError")?;
    serde_json::from_slice(bytes).map_err(|_| "updateManifestError")
}

fn accepted_version(current: &Version, proposed: &Version, channel: UpdateChannel) -> bool {
    proposed.cmp_precedence(current).is_gt()
        && (channel == UpdateChannel::Beta || proposed.pre.is_empty())
}

fn approved_host(url: &Url) -> bool {
    url.scheme() == "https"
        && url.port().is_none()
        && url.username().is_empty()
        && url.password().is_none()
        && matches!(
            url.host_str(),
            Some(
                "github.com"
                    | "release-assets.githubusercontent.com"
                    | "objects.githubusercontent.com"
                    | "github-releases.githubusercontent.com"
            )
        )
}

fn client() -> Result<reqwest::Client, &'static str> {
    client_builder()
        .https_only(true)
        .timeout(Duration::from_secs(12))
        .user_agent(concat!("MultiHear/", env!("CARGO_PKG_VERSION")))
        .redirect(reqwest::redirect::Policy::custom(|attempt| {
            if attempt.previous().len() < 5 && approved_host(attempt.url()) {
                attempt.follow()
            } else {
                attempt.error("unapproved update redirect")
            }
        }))
        .build()
        .map_err(|_| "updateUnable")
}

fn client_builder() -> reqwest::ClientBuilder {
    static TLS: std::sync::Once = std::sync::Once::new();
    TLS.call_once(|| {
        #[expect(
            deprecated,
            reason = "Use the same ring backend as the pinned Tauri updater"
        )]
        let _ = rustls::crypto::ring::default_provider().install_default();
    });
    reqwest::Client::builder()
}

async fn fetch(
    client: &reqwest::Client,
    url: Url,
    limit: usize,
    on_chunk: impl FnMut(usize, Option<u64>),
    seconds: u64,
) -> Result<Vec<u8>, &'static str> {
    if !approved_host(&url) {
        return Err("updateManifestError");
    }
    let response = client
        .get(url)
        .timeout(Duration::from_secs(seconds))
        .send()
        .await
        .map_err(|e| {
            if e.is_connect() {
                "updateConnectionError"
            } else {
                "updateUnable"
            }
        })?;
    if response.status() == reqwest::StatusCode::NOT_FOUND
        && response.url().path().contains("/multihear-stable/")
    {
        return Err("updateNoStable");
    }
    let response = response.error_for_status().map_err(|_| "updateUnable")?;
    receive(response, limit, on_chunk).await
}

async fn receive(
    mut response: reqwest::Response,
    limit: usize,
    mut on_chunk: impl FnMut(usize, Option<u64>),
) -> Result<Vec<u8>, &'static str> {
    let size = response.content_length();
    if size.is_some_and(|length| length > limit as u64) {
        return Err("updateManifestError");
    }
    let mut bytes = Vec::new();
    while let Some(chunk) = response.chunk().await.map_err(|_| "updateUnable")? {
        if chunk.len() > limit.saturating_sub(bytes.len()) {
            return Err("updateManifestError");
        }
        bytes.extend_from_slice(&chunk);
        on_chunk(bytes.len(), size);
    }
    Ok(bytes)
}

async fn download_with_cancel(
    stopped: oneshot::Receiver<()>,
    download: impl Future<Output = Result<Vec<u8>, &'static str>>,
) -> Result<Vec<u8>, &'static str> {
    tokio::select! {
        biased;
        _ = stopped => Err("updateCancelled"),
        result = download => result,
    }
}

fn now() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs()
}

fn prefs() -> Preferences {
    multihear_config::load()
        .map(|entry| entry.preferences)
        .unwrap_or_default()
}

fn initial(channel: UpdateChannel) -> UpdateView {
    let configured = source().is_some();
    UpdateView {
        stage: if configured {
            "updateUnchecked"
        } else {
            "updateUnconfigured"
        },
        channel: channel.name(),
        configured,
        portable: !installed(),
        repository: Some(REPOSITORY_URL.to_owned()),
        last_check: multihear_config::update_history().last(channel),
        ..UpdateView::default()
    }
}

impl Updates {
    fn publish(&self, app: &AppHandle, stage: &'static str) -> UpdateView {
        let view = {
            let mut session = locked(&self.session);
            session.0.stage = stage;
            session.0.clone()
        };
        let _ = app.emit("multihear-update", &view);
        crate::tray::set_update_available(
            app,
            matches!(stage, "updateAvailable" | "updateReady" | "updateAudioBusy"),
        );
        view
    }
}

#[tauri::command]
pub fn update_status(state: State<'_, Updates>) -> UpdateView {
    let channel = prefs().update_channel;
    let session = locked(&state.session);
    if session.0.channel != channel.name() {
        initial(channel)
    } else {
        session.0.clone()
    }
}

async fn signed_check(
    app: &AppHandle,
    channel: UpdateChannel,
) -> Result<Option<(Candidate, Release)>, &'static str> {
    let (repo, key) = source().ok_or("updateUnconfigured")?;
    let url = format!(
        "https://github.com/{repo}/releases/download/multihear-{}/latest.json",
        channel.name()
    );
    let client = client()?;
    let endpoint = Url::parse(&url).map_err(|_| "updateManifestError")?;
    let detached = Url::parse(&format!("{url}.sig")).map_err(|_| "updateManifestError")?;
    let (bytes, signature) = tokio::try_join!(
        fetch(&client, endpoint.clone(), MANIFEST_LIMIT, |_, _| {}, 12),
        fetch(&client, detached, 8192, |_, _| {}, 12),
    )?;
    let metadata = verify_manifest(&bytes, &signature, key)?;
    if metadata.get("channel").and_then(|entry| entry.as_str()) != Some(channel.name()) {
        return Err("updateManifestError");
    }
    let version = metadata
        .get("version")
        .and_then(|entry| entry.as_str())
        .and_then(|entry| Version::parse(entry).ok())
        .ok_or("updateManifestError")?;
    if channel == UpdateChannel::Stable && !version.pre.is_empty() {
        return Err("updateManifestError");
    }
    let updater = app
        .updater_builder()
        .pubkey(key)
        .endpoints(vec![endpoint])
        .and_then(|builder| {
            builder
                .version_comparator(move |current, remote| {
                    accepted_version(&current, &remote.version, channel)
                })
                .build()
        })
        .map_err(|_| "updateManifestError")?;
    let Some(update) = updater
        .restore_update(metadata)
        .map_err(|_| "updateManifestError")?
    else {
        return Ok(None);
    };
    let path = format!("/{repo}/releases/download/v{version}/MultiHear_{version}_x64-setup.exe");
    if !approved_host(&update.download_url)
        || update.download_url.host_str() != Some("github.com")
        || update.download_url.path() != path
        || update.download_url.query().is_some()
        || update.download_url.fragment().is_some()
    {
        return Err("updateManifestError");
    }
    let size = update.raw_json.get("size").and_then(|item| item.as_u64());
    if size.is_some_and(|value| value == 0 || value > INSTALLER_LIMIT as u64) {
        return Err("updateManifestError");
    }
    let release = Release {
        version: update.version.clone(),
        title: update
            .raw_json
            .get("title")
            .and_then(|item| item.as_str())
            .unwrap_or_default()
            .chars()
            .take(160)
            .collect(),
        notes: update
            .body
            .as_deref()
            .unwrap_or_default()
            .chars()
            .take(32_000)
            .collect(),
        date: update
            .raw_json
            .get("pub_date")
            .and_then(|item| item.as_str())
            .map(str::to_owned),
        size,
    };
    Ok(Some((
        Candidate {
            update,
            channel,
            size,
            bytes: None,
        },
        release,
    )))
}

#[tauri::command]
pub async fn check_update(app: AppHandle, manual: bool) -> Result<UpdateView, &'static str> {
    let state = app.state::<Updates>();
    let _operation = state.operation.try_lock().map_err(|_| "updateBusy")?;
    let prefs = prefs();
    let channel = prefs.update_channel;
    let view = initial(channel);
    let configured = view.configured;
    *locked(&state.session) = (view, None);
    if !configured {
        return Ok(state.publish(&app, "updateUnconfigured"));
    }
    state.publish(&app, "updateChecking");
    let mut result = signed_check(&app, channel).await;
    if matches!(result, Err("updateUnable" | "updateConnectionError")) {
        tokio::time::sleep(Duration::from_millis(600)).await;
        result = signed_check(&app, channel).await;
    }
    match result {
        Ok(candidate) => {
            let timestamp = now();
            let _ = multihear_config::record_update_check(channel, timestamp);
            let stage = {
                let mut session = locked(&state.session);
                session.0.last_check = Some(timestamp);
                match candidate {
                    Some((candidate, release)) => {
                        let skipped = !manual
                            && prefs.skipped_update.as_deref() == Some(release.version.as_str());
                        session.0.release = Some(release);
                        if skipped {
                            "updateSkipped"
                        } else {
                            session.1 = Some(candidate);
                            "updateAvailable"
                        }
                    }
                    None => "updateCurrent",
                }
            };
            Ok(state.publish(&app, stage))
        }
        Err(error) => Ok(state.publish(&app, error)),
    }
}

#[tauri::command]
pub async fn download_update(app: AppHandle) -> Result<UpdateView, &'static str> {
    let state = app.state::<Updates>();
    let _operation = state.operation.try_lock().map_err(|_| "updateBusy")?;
    if !installed() {
        return Ok(state.publish(&app, "updatePortable"));
    }
    let channel = prefs().update_channel;
    let (update, size) = {
        let mut session = locked(&state.session);
        let candidate = session
            .1
            .as_ref()
            .filter(|release| release.channel == channel)
            .ok_or("updateUnchecked")?;
        if candidate.bytes.is_some() {
            return Ok(session.0.clone());
        }
        let info = (candidate.update.clone(), candidate.size);
        session.0.received = 0;
        session.0.total = info.1;
        info
    };
    let client = client()?;
    let (cancel, stopped) = oneshot::channel();
    *locked(&state.cancel) = Some(cancel);
    state.publish(&app, "updateDownloading");
    let mut notified = std::time::Instant::now();
    let bytes = download_with_cancel(
        stopped,
        fetch(
            &client,
            update.download_url.clone(),
            INSTALLER_LIMIT,
            |received, actual| {
                if notified.elapsed() >= Duration::from_millis(70) {
                    {
                        let mut session = locked(&state.session);
                        session.0.received = received;
                        session.0.total = size.or(actual);
                    }
                    state.publish(&app, "updateDownloading");
                    notified = std::time::Instant::now();
                }
            },
            120,
        ),
    )
    .await;
    locked(&state.cancel).take();
    let bytes = match bytes {
        Ok(bytes) if size.is_none_or(|expected| expected == bytes.len() as u64) => bytes,
        Ok(_) => return Ok(state.publish(&app, "updateSignatureError")),
        Err("updateConnectionError") => return Ok(state.publish(&app, "updateConnectionError")),
        Err("updateCancelled") => return Ok(state.publish(&app, "updateCancelled")),
        Err(_) => return Ok(state.publish(&app, "updateFailed")),
    };
    state.publish(&app, "updateVerifying");
    let (bytes, verified) = tokio::task::spawn_blocking(move || {
        let verified = update.verify(&bytes).is_ok();
        (bytes, verified)
    })
    .await
    .map_err(|_| "updateFailed")?;
    if !verified {
        return Ok(state.publish(&app, "updateSignatureError"));
    }
    if let Some(candidate) = locked(&state.session).1.as_mut() {
        candidate.bytes = Some(bytes);
    }
    Ok(state.publish(&app, "updateReady"))
}

#[tauri::command]
pub fn cancel_update(state: State<'_, Updates>) {
    if let Some(cancel) = locked(&state.cancel).take() {
        let _ = cancel.send(());
    }
}

#[tauri::command]
pub async fn install_update(
    app: AppHandle,
    disconnect_sources: Option<bool>,
) -> Result<UpdateView, &'static str> {
    let state = app.state::<Updates>();
    let _operation = state.operation.try_lock().map_err(|_| "updateBusy")?;
    if !installed() {
        return Ok(state.publish(&app, "updatePortable"));
    }
    let channel = prefs().update_channel;
    let (update, bytes) = {
        let mut session = locked(&state.session);
        let candidate = session
            .1
            .as_mut()
            .filter(|release| release.channel == channel)
            .ok_or("updateUnchecked")?;
        (
            candidate.update.clone(),
            candidate.bytes.take().ok_or("updateUnchecked")?,
        )
    };
    crate::agent::pause_for_update(true);
    if let Err(error) = crate::agent::send(
        if disconnect_sources == Some(true) {
            Request::Shutdown
        } else {
            Request::ShutdownIfIdle
        },
        false,
    )
    .await
    {
        crate::agent::pause_for_update(false);
        if let Some(candidate) = locked(&state.session).1.as_mut() {
            candidate.bytes = Some(bytes);
        }
        return Ok(state.publish(
            &app,
            if error.stage == "updateAudioBusy" {
                "updateAudioBusy"
            } else {
                "updateFailed"
            },
        ));
    }
    state.publish(&app, "updateInstalling");
    let result = tokio::task::spawn_blocking(move || update.install(bytes)).await;
    // On Windows Tauri hands off to NSIS and exits. Returning here indicates a failure.
    let _ = result;
    crate::agent::pause_for_update(false);
    crate::desktop::ensure_agent(&app);
    Ok(state.publish(&app, "updateFailed"))
}

#[tauri::command]
pub fn open_portable_release(state: State<'_, Updates>) -> Result<(), &'static str> {
    let session = locked(&state.session);
    let candidate = session
        .1
        .as_ref()
        .filter(|c| c.channel == prefs().update_channel)
        .ok_or("updateUnchecked")?;
    crate::open_target(&format!(
        "{REPOSITORY_URL}/releases/download/v{}/MultiHear.Portable.exe",
        candidate.update.version
    ))
    .map_err(|_| "updateUnable")
}

#[tauri::command]
pub fn open_update_repository() -> Result<(), &'static str> {
    crate::open_target(REPOSITORY_URL).map_err(|_| "updateUnable")
}

pub fn schedule(app: AppHandle) {
    if source().is_none() {
        return;
    }
    tauri::async_runtime::spawn(async move {
        tokio::time::sleep(Duration::from_secs(3)).await;
        loop {
            let settings = prefs();
            let last = multihear_config::update_history().last(settings.update_channel);
            if settings.auto_check_updates
                && last.is_none_or(|time| now().saturating_sub(time) >= CHECK_INTERVAL)
                && check_update(app.clone(), false)
                    .await
                    .is_ok_and(|view| view.stage == "updateAvailable")
                && installed()
                && (settings.auto_download_updates || settings.auto_install_updates)
                && download_update(app.clone())
                    .await
                    .is_ok_and(|view| view.stage == "updateReady")
                && settings.auto_install_updates
                && prefs().auto_install_updates
            {
                let _ = install_update(app.clone(), None).await;
            }
            tokio::time::sleep(Duration::from_secs(CHECK_INTERVAL)).await;
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    #[ignore = "Requires locally signed candidate artifacts; set MULTIHEAR_VERIFY_RELEASE_DIR"]
    fn local_candidate_signatures_match_the_embedded_production_key() {
        let directory = std::path::PathBuf::from(
            std::env::var_os("MULTIHEAR_VERIFY_RELEASE_DIR").expect("artifact directory"),
        );
        let key = include_str!("../updater.pub").trim();
        let manifest = std::fs::read(directory.join("latest.json")).unwrap();
        let signature = std::fs::read(directory.join("latest.json.sig")).unwrap();
        let verified = verify_manifest(&manifest, &signature, key).expect("signed metadata");
        assert_eq!(verified["version"], env!("CARGO_PKG_VERSION"));
        assert!(matches!(
            verified["channel"].as_str(),
            Some("beta" | "stable")
        ));
        let mut context = tauri::test::mock_context(tauri::test::noop_assets());
        context.config_mut().plugins.0.insert(
            "updater".into(),
            serde_json::json!({"pubkey": "", "requireSignedVersion": true}),
        );
        let app = tauri::test::mock_builder()
            .plugin(tauri_plugin_updater::Builder::new().build())
            .build(context)
            .unwrap();
        let updater = app
            .updater_builder()
            .pubkey(key)
            .target("windows-x86_64")
            .endpoints(vec![
                Url::parse("https://github.com/HEYBIRTS/MultiHear").unwrap(),
            ])
            .unwrap()
            .build()
            .unwrap();
        let update = updater
            .restore_update(verified.clone())
            .unwrap()
            .expect("newer candidate");
        let mut installer = std::fs::read(directory.join(format!(
            "MultiHear_{}_x64-setup.exe",
            env!("CARGO_PKG_VERSION")
        )))
        .unwrap();
        assert_eq!(verified["size"].as_u64(), Some(installer.len() as u64));
        update
            .verify(&installer)
            .expect("production signed installer");
        installer[0] ^= 1;
        assert!(update.verify(&installer).is_err());
        installer[0] ^= 1;
        let mut substituted = verified;
        substituted["version"] = serde_json::json!("999.0.0");
        assert!(
            updater
                .restore_update(substituted)
                .unwrap()
                .expect("substituted candidate")
                .verify(&installer)
                .is_err()
        );
        let mut changed_manifest = manifest;
        changed_manifest[0] ^= 1;
        assert!(verify_manifest(&changed_manifest, &signature, key).is_err());
    }

    // Public signed test vector from tauri-plugin-updater 2.14.1, offline_tests.
    const KEY: &str = "untrusted comment: minisign public key: A49EF4746FA6E6D7\nRWTX5qZvdPSepDGWg2bz8n6ArQnBMwgQK1geVosorcbLzcunD+KJ+cYe";
    const SIGNATURE: &str = "untrusted comment: signature from tauri secret key\nRUTX5qZvdPSepPF2zsjvP/L/TQtBLRnWRvaq+4omK1UEugtQp/USrGiI1v762sDy3id3aor7bRC9ETyeot6lMHHrWoZ5hjUM1Qc=\ntrusted comment: timestamp:1791649051\tfile:payload\tversion:2.0.0\nDDq2CLOEl5cQmC2eJRHlnZPVViOZsu1CjpPKQoei4A/XBfkDqGO0B+QMrcrHgEQ5qV3mne75tdFWhJpqUXh9AA==";

    #[test]
    fn malformed_and_unsigned_metadata_are_rejected_before_use() {
        let key = STANDARD.encode(KEY);
        let signature = STANDARD.encode(SIGNATURE);
        assert_eq!(
            verify_manifest(b"test", signature.as_bytes(), &key),
            Err("updateManifestError")
        );
        assert_eq!(
            verify_manifest(b"{}", signature.as_bytes(), &key),
            Err("updateSignatureError")
        );
        assert_eq!(
            verify_manifest(b"{}", b"damaged", &key),
            Err("updateSignatureError")
        );
    }

    #[test]
    fn tauri_accepts_signed_bytes_and_rejects_tampering_and_version_substitution() {
        let mut context = tauri::test::mock_context(tauri::test::noop_assets());
        context
            .config_mut()
            .plugins
            .0
            .insert("updater".into(), serde_json::json!({"pubkey": ""}));
        let app = tauri::test::mock_builder()
            .plugin(tauri_plugin_updater::Builder::new().build())
            .build(context)
            .unwrap();
        let updater = app
            .updater_builder()
            .pubkey(STANDARD.encode(KEY))
            .target("test-target")
            .endpoints(vec![
                Url::parse("https://github.com/example/multihear").unwrap(),
            ])
            .unwrap()
            .build()
            .unwrap();
        let create = |version: &str| {
            updater.restore_update(serde_json::json!({
            "version": version,
            "platforms": {
                "test-target": {
                    "url": "https://github.com/example/multihear/releases/download/v2.0.0/update.exe",
                    "signature": STANDARD.encode(SIGNATURE)
                }
            }
        })).unwrap().unwrap()
        };
        assert!(create("2.0.0").verify(b"test").is_ok());
        assert!(create("2.0.0").verify(b"tampered").is_err());
        assert!(create("2.0.1").verify(b"test").is_err());
    }

    async fn loopback_response(
        length: usize,
        contents: &'static [u8],
        keep_open: bool,
    ) -> reqwest::Response {
        use tokio::io::{AsyncReadExt, AsyncWriteExt};
        let server = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let address = server.local_addr().unwrap();
        tokio::spawn(async move {
            let (mut stream, _) = server.accept().await.unwrap();
            let mut request = [0; 2048];
            let _ = stream.read(&mut request).await.unwrap();
            stream
                .write_all(
                    format!(
                        "HTTP/1.1 200 OK\r\nContent-Length: {length}\r\nConnection: close\r\n\r\n"
                    )
                    .as_bytes(),
                )
                .await
                .unwrap();
            stream.write_all(contents).await.unwrap();
            if keep_open {
                std::future::pending::<()>().await;
            }
        });
        client_builder()
            .no_proxy()
            .build()
            .unwrap()
            .get(format!("http://{address}"))
            .send()
            .await
            .unwrap()
    }

    #[tokio::test]
    async fn interrupted_download_is_rejected_and_stream_can_be_cancelled() {
        assert_eq!(
            receive(loopback_response(3, b"abc", false).await, 3, |_, _| {}).await,
            Ok(b"abc".to_vec())
        );
        assert_eq!(
            receive(loopback_response(10, b"abc", false).await, 10, |_, _| {}).await,
            Err("updateUnable")
        );
        assert_eq!(
            receive(loopback_response(10, b"abc", false).await, 3, |_, _| {}).await,
            Err("updateManifestError")
        );
        let (cancel, stopped) = oneshot::channel();
        let mut cancel = Some(cancel);
        let response = loopback_response(10, b"abc", true).await;
        let result = download_with_cancel(
            stopped,
            receive(response, 10, move |_, _| {
                if let Some(cancel) = cancel.take() {
                    let _ = cancel.send(());
                }
            }),
        );
        assert_eq!(
            tokio::time::timeout(Duration::from_secs(2), result)
                .await
                .unwrap(),
            Err("updateCancelled")
        );
    }

    #[test]
    fn stable_and_beta_compare_precedence_without_downgrades() {
        let current = Version::parse("0.1.0").unwrap();
        for (value, stable, beta) in [
            ("0.0.9", false, false),
            ("0.1.0+rebuild", false, false),
            ("0.1.1-beta.2", false, true),
            ("0.1.1", true, true),
        ] {
            let proposed = Version::parse(value).unwrap();
            assert_eq!(
                accepted_version(&current, &proposed, UpdateChannel::Stable),
                stable
            );
            assert_eq!(
                accepted_version(&current, &proposed, UpdateChannel::Beta),
                beta
            );
        }
    }

    #[test]
    fn only_https_github_release_hosts_are_accepted() {
        assert!(approved_host(
            &Url::parse("https://release-assets.githubusercontent.com/x").unwrap()
        ));
        for url in [
            "http://github.com/x",
            "https://github.com.attacker.test/x",
            "https://github.com:8443/x",
        ] {
            assert!(!approved_host(&Url::parse(url).unwrap()));
        }
    }
}
