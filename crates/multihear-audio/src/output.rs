// MultiHear-authored portions: GPL-3.0-only with the permission in LICENSE-EXCEPTION.md.
use super::{AudioError, AudioSession, Result, WithStage};
use windows::{
    Win32::{
        Devices::FunctionDiscovery::PKEY_Device_FriendlyName,
        Foundation::PROPERTYKEY,
        Media::Audio::{
            DEVICE_STATE, DEVICE_STATE_ACTIVE, EDataFlow, ERole, IMMDevice, IMMDeviceEnumerator,
            IMMNotificationClient, IMMNotificationClient_Impl, MMDeviceEnumerator, eCapture,
            eCommunications, eConsole, eMultimedia, eRender,
        },
        System::Com::{
            CLSCTX_ALL, CoCreateInstance, CoTaskMemFree, STGM_READ,
            StructuredStorage::PropVariantToStringAlloc,
        },
    },
    core::{HRESULT, PCWSTR, PWSTR, implement},
};

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RenderEndpoint {
    pub id: String,
    pub name: String,
}

pub struct OutputInventory {
    pub default: Option<RenderEndpoint>,
    pub endpoints: Result<Vec<RenderEndpoint>>,
}

#[implement(IMMNotificationClient)]
struct OutputNotifications(Box<dyn Fn() + Send + Sync>);

impl IMMNotificationClient_Impl for OutputNotifications_Impl {
    fn OnDeviceStateChanged(&self, _: &PCWSTR, _: DEVICE_STATE) -> windows::core::Result<()> {
        (self.0)();
        Ok(())
    }

    fn OnDeviceAdded(&self, _: &PCWSTR) -> windows::core::Result<()> {
        (self.0)();
        Ok(())
    }

    fn OnDeviceRemoved(&self, _: &PCWSTR) -> windows::core::Result<()> {
        (self.0)();
        Ok(())
    }

    fn OnDefaultDeviceChanged(
        &self,
        flow: EDataFlow,
        role: ERole,
        _: &PCWSTR,
    ) -> windows::core::Result<()> {
        if (flow == eRender || flow == eCapture)
            && (role == eConsole || role == eMultimedia || role == eCommunications)
        {
            (self.0)();
        }
        Ok(())
    }

    fn OnPropertyValueChanged(&self, _: &PCWSTR, key: &PROPERTYKEY) -> windows::core::Result<()> {
        if *key == PKEY_Device_FriendlyName {
            (self.0)();
        }
        Ok(())
    }
}

pub struct OutputWatcher<'session> {
    enumerator: IMMDeviceEnumerator,
    callback: IMMNotificationClient,
    _session: &'session AudioSession,
}

impl Drop for OutputWatcher<'_> {
    fn drop(&mut self) {
        let _ = unsafe {
            self.enumerator
                .UnregisterEndpointNotificationCallback(&self.callback)
        };
    }
}

pub(super) fn enumerator() -> Result<IMMDeviceEnumerator> {
    unsafe { CoCreateInstance(&MMDeviceEnumerator, None, CLSCTX_ALL) }.stage("defaultOutput")
}

pub(super) fn take_string(string: PWSTR) -> Result<String> {
    let text = unsafe { string.to_string() };
    unsafe { CoTaskMemFree(Some(string.0.cast())) };
    text.map_err(|_| AudioError {
        stage: "defaultOutput",
        code: None,
    })
}

fn endpoint(device: IMMDevice) -> Result<RenderEndpoint> {
    let id = take_string(unsafe { device.GetId() }.stage("defaultOutput")?)?;
    let name = (|| {
        let properties = unsafe { device.OpenPropertyStore(STGM_READ) }.stage("defaultOutput")?;
        let value =
            unsafe { properties.GetValue(&PKEY_Device_FriendlyName) }.stage("defaultOutput")?;
        take_string(unsafe { PropVariantToStringAlloc(&value) }.stage("defaultOutput")?)
    })()
    .unwrap_or_default();
    Ok(RenderEndpoint { id, name })
}

fn default_endpoint(
    enumerator: &IMMDeviceEnumerator,
    flow: EDataFlow,
    role: ERole,
) -> Result<Option<RenderEndpoint>> {
    match unsafe { enumerator.GetDefaultAudioEndpoint(flow, role) } {
        Ok(device) => endpoint(device).map(Some),
        Err(error) if error.code() == HRESULT(0x80070490_u32 as i32) => Ok(None),
        Err(error) => Err(AudioError::at("defaultOutput", error)),
    }
}

fn active_endpoints(
    enumerator: &IMMDeviceEnumerator,
    flow: EDataFlow,
) -> Result<Vec<RenderEndpoint>> {
    let devices = unsafe { enumerator.EnumAudioEndpoints(flow, DEVICE_STATE_ACTIVE) }
        .stage("defaultOutput")?;
    let count = unsafe { devices.GetCount() }.stage("defaultOutput")?;
    let mut endpoints = Vec::new();
    for index in 0..count {
        // An endpoint may disappear between enumeration and reading its ID.
        if let Ok(device) = unsafe { devices.Item(index) }
            && let Ok(endpoint) = endpoint(device)
        {
            endpoints.push(endpoint);
        }
    }
    endpoints.sort_by(|left, right| {
        left.name
            .cmp(&right.name)
            .then_with(|| left.id.cmp(&right.id))
    });
    Ok(endpoints)
}

impl AudioSession {
    /// Read the selected render endpoint's aggregate peak; this cannot attribute Bluetooth audio.
    pub fn output_signal(&self, id: Option<&str>) -> Result<(RenderEndpoint, f32)> {
        use windows::Win32::Media::Audio::Endpoints::IAudioMeterInformation;
        let inventory = self.output_inventory()?;
        let selected = id
            .map(str::to_owned)
            .or_else(|| inventory.default.map(|endpoint| endpoint.id));
        let endpoint = inventory
            .endpoints?
            .into_iter()
            .find(|endpoint| Some(&endpoint.id) == selected.as_ref())
            .ok_or(AudioError {
                stage: "outputUnavailable",
                code: None,
            })?;
        let device =
            unsafe { enumerator()?.GetDevice(&windows::core::HSTRING::from(&endpoint.id)) }
                .stage("outputSignal")?;
        let meter: IAudioMeterInformation =
            unsafe { device.Activate(CLSCTX_ALL, None) }.stage("outputSignal")?;
        let mut peak = 0.0_f32;
        for _ in 0..20 {
            peak = peak.max(unsafe { meter.GetPeakValue() }.stage("outputSignal")?);
            std::thread::sleep(std::time::Duration::from_millis(50));
        }
        Ok((endpoint, peak.clamp(0.0, 1.0)))
    }

    pub fn default_output(&self) -> Result<Option<String>> {
        Ok(default_endpoint(&enumerator()?, eRender, eConsole)?.map(|endpoint| endpoint.name))
    }

    pub fn communications_defaults(&self) -> Result<[Option<String>; 2]> {
        let enumerator = enumerator()?;
        Ok([
            default_endpoint(&enumerator, eRender, eCommunications)?.map(|endpoint| endpoint.name),
            default_endpoint(&enumerator, eCapture, eCommunications)?.map(|endpoint| endpoint.name),
        ])
    }

    pub fn output_inventory(&self) -> Result<OutputInventory> {
        let enumerator = enumerator()?;
        Ok(OutputInventory {
            default: default_endpoint(&enumerator, eRender, eConsole)?,
            endpoints: active_endpoints(&enumerator, eRender),
        })
    }

    pub fn capture_inventory(&self) -> Result<OutputInventory> {
        let enumerator = enumerator()?;
        Ok(OutputInventory {
            default: default_endpoint(&enumerator, eCapture, eCommunications)?,
            endpoints: active_endpoints(&enumerator, eCapture),
        })
    }

    pub fn watch_output(
        &self,
        callback: impl Fn() + Send + Sync + 'static,
    ) -> Result<OutputWatcher<'_>> {
        let enumerator = enumerator()?;
        let callback = OutputNotifications(Box::new(callback)).into();
        unsafe { enumerator.RegisterEndpointNotificationCallback(&callback) }
            .stage("defaultOutput")?;
        Ok(OutputWatcher {
            enumerator,
            callback,
            _session: self,
        })
    }
}
