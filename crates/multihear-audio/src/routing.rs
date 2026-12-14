// MultiHear-authored portions: GPL-3.0-only with the permission in LICENSE-EXCEPTION.md.
//! Windows hides A2DP SNK capture interfaces from ordinary endpoint enumeration.
//! Discover IDs read-only. Use Core Audio only on the connected receiver's
//! existing Listen stream. Never enable Listen or change system defaults.
use super::{AudioError, AudioSession, Result, WithStage};
use windows::{
    Win32::{
        Foundation::PROPERTYKEY,
        Media::Audio::{DEVICE_STATE_ACTIVE, IMMDeviceEnumerator, MMDeviceEnumerator},
        System::{
            Com::{CLSCTX_ALL, CoCreateInstance, STGM_READWRITE, StructuredStorage::*},
            Variant::{VT_EMPTY, VT_LPWSTR},
        },
        UI::Shell::PropertiesSystem::IPropertyStore,
    },
    core::{GUID, HSTRING},
};
use winreg::{RegKey, enums::HKEY_LOCAL_MACHINE};

const CAPTURE: &str = r"SOFTWARE\Microsoft\Windows\CurrentVersion\MMDevices\Audio\Capture";
const INSTANCE: &str = "{b3f8fa53-0004-438e-9003-51a46e139bfc},2";
// Undocumented Listen destination. Treat missing support as a routing failure.
const TARGET: PROPERTYKEY = PROPERTYKEY {
    fmtid: GUID::from_u128(0x24dbb0fc_9311_4b3d_9cf0_18ff155639d4),
    pid: 0,
};
const LISTEN: PROPERTYKEY = PROPERTYKEY { pid: 1, ..TARGET };
fn unavailable() -> AudioError {
    AudioError {
        stage: "phoneOutput",
        code: None,
    }
}

fn instance(id: &str) -> Option<String> {
    let id = id.to_ascii_lowercase();
    let mut parts = id.split('#');
    if parts.next()? != r"\\?\bthenum" || !id.ends_with(r"\snk") {
        return None;
    }
    let service = parts.next()?;
    let device = parts.next()?;
    if !service.starts_with("{0000110a-0000-1000-8000-00805f9b34fb}")
        || super::legacy_receiver_address(&id).is_none()
    {
        return None;
    }
    Some(format!(r"{{1}}.BTHENUM\{service}\{device}"))
}

fn store(e: &IMMDeviceEnumerator, root: &RegKey, id: &str) -> Result<IPropertyStore> {
    let expected = instance(id).ok_or_else(unavailable)?;
    let mut found = None;
    for guid in root.enum_keys().flatten() {
        let Ok(key) = root.open_subkey(&guid) else {
            continue;
        };
        if key.get_value::<u32, _>("DeviceState").ok() != Some(1) {
            continue;
        }
        let Ok(path) = key
            .open_subkey("Properties")
            .and_then(|p| p.get_value::<String, _>(INSTANCE))
        else {
            continue;
        };
        if !path.eq_ignore_ascii_case(&expected) {
            continue;
        }
        if found.is_some() {
            return Err(unavailable());
        }
        let endpoint = HSTRING::from(format!("{{0.0.1.00000000}}.{guid}"));
        unsafe {
            let device = e.GetDevice(&endpoint).stage("phoneOutput")?;
            if device.GetState().stage("phoneOutput")? != DEVICE_STATE_ACTIVE {
                return Err(unavailable());
            }
            let properties = device
                .OpenPropertyStore(STGM_READWRITE)
                .stage("phoneOutput")?;
            let enabled = properties.GetValue(&LISTEN).stage("phoneOutput")?;
            if bool::try_from(&enabled).ok() != Some(true) {
                return Err(unavailable());
            }
            found = Some(properties);
        }
    }
    found.ok_or_else(unavailable)
}

fn target(s: &IPropertyStore) -> Result<Option<String>> {
    let value = unsafe { s.GetValue(&TARGET) }.stage("phoneOutput")?;
    match unsafe { value.Anonymous.Anonymous.vt } {
        VT_EMPTY => Ok(None),
        VT_LPWSTR => super::output::take_string(
            unsafe { PropVariantToStringAlloc(&value) }.stage("phoneOutput")?,
        )
        .map(Some),
        _ => Err(unavailable()),
    }
}
fn write(s: &IPropertyStore, id: Option<&str>) -> Result<()> {
    let mut value = PROPVARIANT::default();
    unsafe {
        if let Some(id) = id {
            PropVariantChangeType(
                &mut value,
                &PROPVARIANT::from(id),
                PROPVAR_CHANGE_FLAGS(0),
                VT_LPWSTR,
            )
            .stage("phoneOutput")?;
        }
        s.SetValue(&TARGET, &value).stage("phoneOutput")?;
        s.Commit().stage("phoneOutput")?;
    }
    if target(s)?.as_deref() != id {
        return Err(unavailable());
    }
    Ok(())
}
impl AudioSession {
    pub fn route_phones(&self, phones: &[&str], output: Option<&str>) -> Result<()> {
        if phones.is_empty() {
            return Ok(());
        }
        if let Some(id) = output
            && !self
                .output_inventory()?
                .endpoints?
                .iter()
                .any(|d| d.id == id)
        {
            return Err(unavailable());
        }
        let e: IMMDeviceEnumerator =
            unsafe { CoCreateInstance(&MMDeviceEnumerator, None, CLSCTX_ALL) }
                .stage("phoneOutput")?;
        let root = RegKey::predef(HKEY_LOCAL_MACHINE)
            .open_subkey(CAPTURE)
            .map_err(|_| unavailable())?;
        let mut changes = Vec::new();
        for phone in phones {
            let s = store(&e, &root, phone)?;
            let old = target(&s)?;
            if old.as_deref() != output {
                changes.push((s, old))
            }
        }
        for (i, (s, _)) in changes.iter().enumerate() {
            if let Err(error) = write(s, output) {
                for (s, old) in changes[..=i].iter().rev() {
                    let _ = write(s, old.as_deref());
                }
                return Err(error);
            }
        }
        Ok(())
    }
}

#[test]
fn matches_only_classic_phone_sink() {
    let id = r"\\?\BTHENUM#{0000110a-0000-1000-8000-00805f9b34fb}_VID&0001004C#7&123&0&020000000001_C00000000#{test}\SNK";
    assert_eq!(
        instance(id).unwrap(),
        r"{1}.BTHENUM\{0000110a-0000-1000-8000-00805f9b34fb}_vid&0001004c\7&123&0&020000000001_c00000000"
    );
    assert!(instance(&id.replace("110a", "111e")).is_none());
    assert!(instance(&id.replace("SNK", "MIC")).is_none());
}
