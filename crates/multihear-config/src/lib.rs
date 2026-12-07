// MultiHear-authored portions: GPL-3.0-only with the permission in LICENSE-EXCEPTION.md.
use serde::{Deserialize, Serialize};
use std::{
    collections::BTreeMap,
    fs,
    io::{self, Read, Write},
    path::{Path, PathBuf},
};

#[derive(Clone, Copy, Default, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum Language {
    #[default]
    System,
    En,
    Tr,
}

#[derive(Clone, Copy, Default, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum Theme {
    #[default]
    System,
    Light,
    Dark,
}

#[derive(Clone, Copy, Default, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum VisualQuality {
    Ultra,
    #[default]
    High,
    Balanced,
    Low,
    Off,
}

#[derive(Clone, Copy, Default, Deserialize, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub enum UpdateChannel {
    #[default]
    Stable,
    Beta,
}

impl UpdateChannel {
    pub fn name(self) -> &'static str {
        match self {
            Self::Stable => "stable",
            Self::Beta => "beta",
        }
    }
}

#[derive(Deserialize, Serialize)]
#[serde(default, rename_all = "camelCase")]
pub struct Preferences {
    pub language: Language,
    pub theme: Theme,
    pub reduce_motion: bool,
    pub visual_quality: VisualQuality,
    pub ambient_motion: bool,
    pub reduce_transparency: bool,
    pub battery_saver: bool,
    pub close_to_tray: bool,
    pub preferred_output_id: Option<String>,
    pub fallback_output_id: Option<String>,
    pub auto_check_updates: bool,
    pub auto_download_updates: bool,
    pub auto_install_updates: bool,
    pub update_channel: UpdateChannel,
    pub skipped_update: Option<String>,
    pub onboarding_version: u32,
    pub onboarding_page: u8,
    pub onboarding_skipped: bool,
    pub last_seen_version: Option<String>,
    pub start_in_tray: bool,
}

impl Default for Preferences {
    fn default() -> Self {
        Self {
            language: Language::default(),
            theme: Theme::default(),
            reduce_motion: false,
            visual_quality: VisualQuality::default(),
            ambient_motion: true,
            reduce_transparency: false,
            battery_saver: true,
            close_to_tray: false,
            preferred_output_id: None,
            fallback_output_id: None,
            auto_check_updates: true,
            auto_download_updates: false,
            auto_install_updates: false,
            update_channel: if option_env!("MULTIHEAR_RELEASE_CHANNEL") == Some("beta") {
                UpdateChannel::Beta
            } else {
                UpdateChannel::Stable
            },
            skipped_update: None,
            onboarding_version: 0,
            onboarding_page: 0,
            onboarding_skipped: false,
            last_seen_version: None,
            start_in_tray: true,
        }
    }
}

#[derive(Serialize)]
pub struct LoadedPreferences {
    pub preferences: Preferences,
    pub recovered: bool,
    pub legacy: bool,
}

#[derive(Default, Deserialize, Serialize)]
#[serde(default, rename_all = "camelCase")]
pub struct UpdateHistory {
    pub stable: Option<u64>,
    pub beta: Option<u64>,
}

impl UpdateHistory {
    pub fn last(&self, channel: UpdateChannel) -> Option<u64> {
        match channel {
            UpdateChannel::Stable => self.stable,
            UpdateChannel::Beta => self.beta,
        }
    }
}

pub fn update_history() -> UpdateHistory {
    config_path()
        .and_then(|path| read_json(&path.with_file_name("update-history.json")))
        .ok()
        .and_then(|bytes| serde_json::from_slice(&bytes).ok())
        .unwrap_or_default()
}

pub fn record_update_check(channel: UpdateChannel, timestamp: u64) -> io::Result<()> {
    let mut history = update_history();
    match channel {
        UpdateChannel::Stable => history.stable = Some(timestamp),
        UpdateChannel::Beta => history.beta = Some(timestamp),
    }
    save_json(
        &config_path()?.with_file_name("update-history.json"),
        &history,
    )
}

fn config_path() -> io::Result<PathBuf> {
    let directory = std::env::var_os("LOCALAPPDATA")
        .filter(|directory| !directory.is_empty())
        .ok_or_else(|| io::Error::new(io::ErrorKind::NotFound, "LOCALAPPDATA is unavailable"))?;
    Ok(PathBuf::from(directory)
        .join("MultiHear")
        .join("settings.json"))
}

#[derive(Clone, Copy, Default, Deserialize, Serialize, PartialEq, Eq)]
#[serde(default, rename_all = "camelCase")]
pub struct DevicePolicy {
    pub trusted: bool,
    pub auto_connect: bool,
}

pub type DevicePolicies = BTreeMap<String, DevicePolicy>;

const MAX_JSON_BYTES: usize = 256 * 1024;

fn check_size(length: usize) -> io::Result<()> {
    if length > MAX_JSON_BYTES {
        Err(io::Error::new(
            io::ErrorKind::InvalidData,
            "MultiHear JSON file is too large",
        ))
    } else {
        Ok(())
    }
}

fn read_json(path: &Path) -> io::Result<Vec<u8>> {
    let mut bytes = Vec::new();
    fs::File::open(path)?
        .take((MAX_JSON_BYTES + 1) as u64)
        .read_to_end(&mut bytes)?;
    check_size(bytes.len())?;
    Ok(bytes)
}

pub fn load_policies() -> io::Result<DevicePolicies> {
    match read_json(&config_path()?.with_file_name("devices.json")) {
        Ok(bytes) => serde_json::from_slice(&bytes)
            .map_err(|error| io::Error::new(io::ErrorKind::InvalidData, error)),
        Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(BTreeMap::new()),
        Err(error) => Err(error),
    }
}

pub fn save_policies(policies: &DevicePolicies) -> io::Result<()> {
    save_json(&config_path()?.with_file_name("devices.json"), policies)
}

pub fn save_diagnostics(value: &impl Serialize) -> io::Result<String> {
    let path = config_path()?.with_file_name("diagnostics.json");
    save_json(&path, value)?;
    Ok(path.to_string_lossy().into_owned())
}

pub fn save_event_log(value: &impl Serialize) -> io::Result<()> {
    save_json(&config_path()?.with_file_name("recent-events.json"), value)
}

pub fn load() -> io::Result<LoadedPreferences> {
    load_from(&config_path()?)
}

fn load_from(path: &Path) -> io::Result<LoadedPreferences> {
    let contents = match read_json(path) {
        Ok(contents) => contents,
        Err(error) if error.kind() == io::ErrorKind::NotFound => {
            return Ok(LoadedPreferences {
                preferences: Preferences::default(),
                recovered: false,
                legacy: false,
            });
        }
        Err(error) if error.kind() == io::ErrorKind::InvalidData => {
            return Ok(LoadedPreferences {
                preferences: Preferences::default(),
                recovered: true,
                legacy: false,
            });
        }
        Err(error) => return Err(error),
    };
    let legacy = serde_json::from_slice::<serde_json::Value>(&contents)
        .is_ok_and(|value| value.is_object() && value.get("onboardingVersion").is_none());
    Ok(match serde_json::from_slice(&contents) {
        Ok(preferences) => LoadedPreferences {
            preferences,
            recovered: false,
            legacy,
        },
        Err(_) => LoadedPreferences {
            preferences: Preferences::default(),
            recovered: true,
            legacy: false,
        },
    })
}

pub fn save(preferences: &Preferences) -> io::Result<()> {
    save_to(&config_path()?, preferences)
}

fn save_to(destination: &Path, preferences: &Preferences) -> io::Result<()> {
    save_json(destination, preferences)
}

fn save_json(destination: &Path, value: &impl Serialize) -> io::Result<()> {
    let contents = serde_json::to_vec_pretty(value)?;
    check_size(contents.len())?;
    let directory = destination.parent().ok_or_else(|| {
        io::Error::new(io::ErrorKind::InvalidInput, "Settings path has no parent")
    })?;
    fs::create_dir_all(directory)?;
    let temporary = tempfile::NamedTempFile::new_in(directory)?;
    temporary.as_file().write_all(&contents)?;
    temporary.as_file().sync_all()?;
    temporary
        .persist(destination)
        .map_err(|error| error.error)?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn release_channel_seeds_missing_preferences_and_respects_existing_choices() {
        let directory = tempfile::tempdir().unwrap();
        let path = directory.path().join("settings.json");
        let expected = option_env!("MULTIHEAR_RELEASE_CHANNEL").unwrap_or("stable");
        assert_eq!(
            load_from(&path).unwrap().preferences.update_channel.name(),
            expected
        );
        assert!(load_from(&path).unwrap().preferences.auto_check_updates);
        for channel in ["stable", "beta"] {
            fs::write(
                &path,
                format!(r#"{{"updateChannel":"{channel}","autoCheckUpdates":false}}"#),
            )
            .unwrap();
            let saved = load_from(&path).unwrap().preferences;
            assert_eq!(saved.update_channel.name(), channel);
            assert!(!saved.auto_check_updates);
        }
    }

    #[test]
    fn oversized_settings_recover_without_overwriting_original() {
        let directory = tempfile::tempdir().unwrap();
        let path = directory.path().join("settings.json");
        let file = fs::File::create(&path).unwrap();
        file.set_len((MAX_JSON_BYTES + 1) as u64).unwrap();
        drop(file);
        assert!(load_from(&path).unwrap().recovered);
        assert_eq!(
            fs::metadata(&path).unwrap().len(),
            (MAX_JSON_BYTES + 1) as u64
        );
        assert!(save_json(&path, &"a".repeat(MAX_JSON_BYTES)).is_err());
        save_to(&path, &Preferences::default()).unwrap();
        assert!(!load_from(&path).unwrap().recovered);
    }

    #[test]
    fn legacy_preferences_keep_their_values_and_get_visual_defaults() {
        let directory = tempfile::tempdir().unwrap();
        let path = directory.path().join("settings.json");
        fs::write(
            &path,
            r#"{"language":"tr","theme":"dark","reduceMotion":true}"#,
        )
        .unwrap();
        let loaded = load_from(&path).unwrap();
        assert!(!loaded.recovered);
        assert!(matches!(loaded.preferences.language, Language::Tr));
        assert!(matches!(loaded.preferences.theme, Theme::Dark));
        assert!(loaded.preferences.reduce_motion);
        assert!(matches!(
            loaded.preferences.visual_quality,
            VisualQuality::High
        ));
        assert!(loaded.preferences.ambient_motion);
        assert!(loaded.preferences.preferred_output_id.is_none());
        assert!(loaded.preferences.fallback_output_id.is_none());
    }

    #[test]
    fn explicit_save_replaces_corrupted_preferences() {
        let directory = tempfile::tempdir().unwrap();
        let path = directory.path().join("settings.json");
        fs::write(&path, "{broken").unwrap();
        assert!(load_from(&path).unwrap().recovered);
        assert_eq!(fs::read_to_string(&path).unwrap(), "{broken");
        save_to(
            &path,
            &Preferences {
                visual_quality: VisualQuality::Off,
                ambient_motion: false,
                reduce_transparency: true,
                preferred_output_id: Some("{0.0.0.00000000}.{preferred}".into()),
                fallback_output_id: Some("{0.0.0.00000000}.{fallback}".into()),
                ..Preferences::default()
            },
        )
        .unwrap();
        let loaded = load_from(&path).unwrap();
        assert!(!loaded.recovered);
        assert!(matches!(
            loaded.preferences.visual_quality,
            VisualQuality::Off
        ));
        assert!(!loaded.preferences.ambient_motion);
        assert!(loaded.preferences.reduce_transparency);
        assert_eq!(
            loaded.preferences.preferred_output_id.as_deref(),
            Some("{0.0.0.00000000}.{preferred}")
        );
        assert_eq!(
            loaded.preferences.fallback_output_id.as_deref(),
            Some("{0.0.0.00000000}.{fallback}")
        );
    }
}
