// MultiHear-authored portions: GPL-3.0-only with the permission in LICENSE-EXCEPTION.md.
use super::{AudioSession, Result, WithStage};
use windows::{
    ApplicationModel::Calls::{PhoneCallManager, PhoneLineTransport, PhoneLineTransportDevice},
    Devices::Enumeration::DeviceInformation,
    Foundation::Metadata::ApiInformation,
    Win32::Storage::Packaging::Appx::GetCurrentPackageFullName,
    core::HSTRING,
};

pub struct TelephonyProbe {
    pub package_query_code: u32,
    pub transport_api_present: bool,
    pub windows_call_active: std::result::Result<bool, i32>,
    pub bluetooth_transports: Vec<TransportProbe>,
}

pub struct TransportProbe {
    pub registration: std::result::Result<bool, i32>,
    pub audio_routing_status: std::result::Result<i32, i32>,
}

impl AudioSession {
    /// Read transport visibility and registration without requesting access or establishing SCO.
    pub fn telephony_probe(&self) -> Result<TelephonyProbe> {
        let mut length = 0;
        let code = unsafe { GetCurrentPackageFullName(&mut length, None) };
        let mut probe = TelephonyProbe {
            package_query_code: code.0,
            transport_api_present: ApiInformation::IsTypePresent(&HSTRING::from(
                "Windows.ApplicationModel.Calls.PhoneLineTransportDevice",
            ))
            .stage("phoneTransport")?,
            windows_call_active: PhoneCallManager::IsCallActive().map_err(|error| error.code().0),
            bluetooth_transports: Vec::new(),
        };
        if !probe.transport_api_present {
            return Ok(probe);
        }
        let selector = PhoneLineTransportDevice::GetDeviceSelectorForPhoneLineTransport(
            PhoneLineTransport::Bluetooth,
        )
        .stage("phoneTransport")?;
        let devices = DeviceInformation::FindAllAsyncAqsFilter(&selector)
            .stage("phoneTransport")?
            .join()
            .stage("phoneTransport")?;
        for device in &devices {
            let transport = device
                .Id()
                .and_then(|id| PhoneLineTransportDevice::FromId(&id));
            let report = match transport {
                Ok(transport) => TransportProbe {
                    registration: transport.IsRegistered().map_err(|error| error.code().0),
                    audio_routing_status: transport
                        .AudioRoutingStatus()
                        .map(|status| status.0)
                        .map_err(|error| error.code().0),
                },
                Err(error) => TransportProbe {
                    registration: Err(error.code().0),
                    audio_routing_status: Err(error.code().0),
                },
            };
            probe.bluetooth_transports.push(report);
        }
        Ok(probe)
    }
}
