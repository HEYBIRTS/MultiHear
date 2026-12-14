// MultiHear-authored portions: GPL-3.0-only with the permission in LICENSE-EXCEPTION.md.
#![cfg(windows)]

use std::{collections::BTreeSet, error::Error, fmt, marker::PhantomData, rc::Rc, sync::Arc};
use windows::{
    Devices::Enumeration::{DeviceInformation, DeviceInformationUpdate, DeviceWatcher},
    Foundation::{IPropertyValue, Metadata::ApiInformation, TypedEventHandler},
    Media::Audio::{
        AudioPlaybackConnection, AudioPlaybackConnectionOpenResultStatus as OpenStatus,
        AudioPlaybackConnectionState,
    },
    Win32::System::Com::{COINIT_MULTITHREADED, CoInitializeEx, CoUninitialize},
    core::{HSTRING, IInspectable, Interface},
};
use windows_collections::IIterable;

mod microphone;
mod output;
mod pairing;
mod telephony;
pub use output::{OutputInventory, RenderEndpoint};
pub use pairing::legacy_receiver_address;
pub use telephony::TelephonyProbe;

pub type Result<T> = std::result::Result<T, AudioError>;

#[derive(Debug)]
pub struct AudioError {
    pub stage: &'static str,
    pub code: Option<i32>,
}

impl AudioError {
    fn at(stage: &'static str, error: windows::core::Error) -> Self {
        Self {
            stage,
            code: Some(error.code().0),
        }
    }
}

impl fmt::Display for AudioError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.stage)?;
        if let Some(code) = self.code {
            write!(f, " (0x{:08X})", code as u32)?;
        }
        Ok(())
    }
}

impl Error for AudioError {}

trait WithStage<T> {
    fn stage(self, stage: &'static str) -> Result<T>;
}

impl<T> WithStage<T> for windows::core::Result<T> {
    fn stage(self, stage: &'static str) -> Result<T> {
        self.map_err(|error| AudioError::at(stage, error))
    }
}

#[derive(Clone, Debug)]
pub struct Source {
    /// Opaque Windows device interface identifier. Keep this out of diagnostic output.
    pub id: String,
    pub name: String,
    pub bluetooth_address: Option<u64>,
}

fn source_from(device: &DeviceInformation) -> Result<Source> {
    let id = device.Id().stage("discover")?.to_string_lossy();
    let bluetooth_address = property_address(device, pairing::RECEIVER_ADDRESS)
        .or_else(|| legacy_receiver_address(&id));
    Ok(Source {
        id,
        name: device.Name().stage("discover")?.to_string_lossy(),
        bluetooth_address,
    })
}

fn properties(key: &str) -> IIterable<HSTRING> {
    vec![HSTRING::from(key)].into()
}

fn property_address(device: &DeviceInformation, key: &str) -> Option<u64> {
    let value: IPropertyValue = device
        .Properties()
        .ok()?
        .Lookup(&HSTRING::from(key))
        .ok()?
        .cast()
        .ok()?;
    pairing::parse_address(&value.GetString().ok()?.to_string_lossy())
}

pub enum Discovery {
    Found(Source),
    Removed(String),
    Ready,
    Stopped,
    Pairings(BTreeSet<u64>),
    PairingStopped,
}

type WatcherSubscription = (fn(&DeviceWatcher, i64) -> windows::core::Result<()>, i64);

pub struct SourceWatcher {
    _pairing: Watcher,
    _receiver: Watcher,
}

struct Watcher {
    watcher: DeviceWatcher,
    subscriptions: Vec<WatcherSubscription>,
}

impl Drop for Watcher {
    fn drop(&mut self) {
        for (remove, token) in &self.subscriptions {
            let _ = remove(&self.watcher, *token);
        }
        let _ = self.watcher.Stop();
    }
}

/// A COM apartment tied to the current worker thread.
pub struct AudioSession(PhantomData<Rc<()>>);

impl AudioSession {
    pub fn initialize() -> Result<Self> {
        // This guard balances both S_OK and S_FALSE on the calling thread.
        unsafe { CoInitializeEx(None, COINIT_MULTITHREADED) }
            .ok()
            .stage("initialize")?;
        Ok(Self(PhantomData))
    }

    fn selector(&self) -> Result<HSTRING> {
        let api = HSTRING::from("Windows.Media.Audio.AudioPlaybackConnection");
        if !ApiInformation::IsTypePresent(&api).stage("availability")? {
            return Err(AudioError {
                stage: "unsupported",
                code: None,
            });
        }
        AudioPlaybackConnection::GetDeviceSelector().stage("selector")
    }

    pub fn sources(&self) -> Result<Vec<Source>> {
        let selector = self.selector()?;
        let paired = pairing::paired_addresses()?;
        let devices = DeviceInformation::FindAllAsyncAqsFilterAndAdditionalProperties(
            &selector,
            &properties(pairing::RECEIVER_ADDRESS),
        )
        .stage("discover")?
        .join()
        .stage("discover")?;
        let sources: Vec<_> = devices
            .into_iter()
            .map(|device| source_from(&device))
            .collect::<Result<_>>()?;
        Ok(sources
            .into_iter()
            .filter(|source| {
                source
                    .bluetooth_address
                    .is_some_and(|address| paired.contains(&address))
            })
            .collect())
    }

    pub fn watch_sources(
        &self,
        callback: impl Fn(Discovery) + Send + Sync + 'static,
    ) -> Result<SourceWatcher> {
        let callback = Arc::new(callback);
        let selector = self.selector()?;
        let paired = pairing::watch(callback.clone())?;
        let mut subscription = Watcher {
            watcher: DeviceInformation::CreateWatcherAqsFilterAndAdditionalProperties(
                &selector,
                &properties(pairing::RECEIVER_ADDRESS),
            )
            .stage("discover")?,
            subscriptions: Vec::new(),
        };
        let watcher = &subscription.watcher;
        let found = callback.clone();
        let added = watcher
            .Added(&TypedEventHandler::<DeviceWatcher, DeviceInformation>::new(
                move |_, device| {
                    if let Some(device) = device.as_ref()
                        && let Ok(source) = source_from(device)
                    {
                        found(Discovery::Found(source));
                    }
                    Ok(())
                },
            ))
            .stage("discover")?;
        subscription
            .subscriptions
            .push((DeviceWatcher::RemoveAdded, added));
        let gone = callback.clone();
        let removed = watcher
            .Removed(
                &TypedEventHandler::<DeviceWatcher, DeviceInformationUpdate>::new(
                    move |_, update| {
                        if let Some(update) = update.as_ref()
                            && let Ok(id) = update.Id()
                        {
                            gone(Discovery::Removed(id.to_string_lossy()));
                        }
                        Ok(())
                    },
                ),
            )
            .stage("discover")?;
        subscription
            .subscriptions
            .push((DeviceWatcher::RemoveRemoved, removed));
        let ready = callback.clone();
        let complete = watcher
            .EnumerationCompleted(&TypedEventHandler::<DeviceWatcher, IInspectable>::new(
                move |_, _| {
                    ready(Discovery::Ready);
                    Ok(())
                },
            ))
            .stage("discover")?;
        subscription
            .subscriptions
            .push((DeviceWatcher::RemoveEnumerationCompleted, complete));
        let stop = watcher
            .Stopped(&TypedEventHandler::<DeviceWatcher, IInspectable>::new(
                move |_, _| {
                    callback(Discovery::Stopped);
                    Ok(())
                },
            ))
            .stage("discover")?;
        subscription
            .subscriptions
            .push((DeviceWatcher::RemoveStopped, stop));
        watcher.Start().stage("discover")?;
        Ok(SourceWatcher {
            _pairing: paired,
            _receiver: subscription,
        })
    }

    pub fn connect(
        &self,
        source: &Source,
        on_state: impl Fn(AudioPlaybackConnectionState) + Send + 'static,
    ) -> Result<Connection<'_>> {
        let connection = self.prepare(source, on_state)?;
        connection
            .raw
            .StartAsync()
            .stage("start")?
            .join()
            .stage("start")?;
        let result = connection
            .raw
            .OpenAsync()
            .stage("open")?
            .join()
            .stage("open")?;
        check_open_result(&result)?;
        Ok(connection)
    }

    fn prepare(
        &self,
        source: &Source,
        on_state: impl Fn(ConnectionState) + Send + 'static,
    ) -> Result<Connection<'_>> {
        let raw = AudioPlaybackConnection::TryCreateFromId(&HSTRING::from(&source.id))
            .stage("createConnection")?;
        let mut connection = Connection {
            raw,
            token: None,
            closed: false,
            awaiting_native: false,
            _session: self,
        };
        let token = connection
            .raw
            .StateChanged(&TypedEventHandler::<
                AudioPlaybackConnection,
                windows::core::IInspectable,
            >::new(move |sender, _| {
                if let Some(sender) = sender.as_ref()
                    && let Ok(state) = sender.State()
                {
                    on_state(state);
                }
                Ok(())
            }))
            .stage("subscribe")?;
        connection.token = Some(token);
        Ok(connection)
    }

    pub async fn connect_async(
        &self,
        source: &Source,
        on_state: impl Fn(ConnectionState) + Send + 'static,
        mut cancelled: impl FnMut() -> bool,
    ) -> Result<Option<Connection<'_>>> {
        if cancelled() {
            return Ok(None);
        }
        let mut connection = self.prepare(source, on_state)?;
        let start = connection.raw.StartAsync().stage("start")?;
        connection.awaiting_native = true;
        let result = start.await;
        connection.awaiting_native = false;
        result.stage("start")?;
        // Closing immediately after WinRT Cancel can race Windows' background
        // operation. Drain each phase and check for cancellation before starting another.
        if cancelled() {
            return Ok(None);
        }
        let open = connection.raw.OpenAsync().stage("open")?;
        connection.awaiting_native = true;
        let result = open.await;
        connection.awaiting_native = false;
        let result = result.stage("open")?;
        if cancelled() {
            return Ok(None);
        }
        check_open_result(&result)?;
        Ok(Some(connection))
    }
}

fn check_open_result(
    result: &windows::Media::Audio::AudioPlaybackConnectionOpenResult,
) -> Result<()> {
    let status = result.Status().stage("openStatus")?;
    if status != OpenStatus::Success {
        let stage = match status {
            OpenStatus::RequestTimedOut => "openTimedOut",
            OpenStatus::DeniedBySystem => "openDenied",
            _ => "openFailed",
        };
        let code = result
            .ExtendedError()
            .ok()
            .filter(|hr| hr.is_err())
            .map(|hr| hr.0);
        return Err(AudioError { stage, code });
    }
    Ok(())
}

impl Drop for AudioSession {
    fn drop(&mut self) {
        unsafe { CoUninitialize() };
    }
}

pub use windows::Media::Audio::AudioPlaybackConnectionState as ConnectionState;

pub struct Connection<'a> {
    raw: AudioPlaybackConnection,
    token: Option<i64>,
    closed: bool,
    awaiting_native: bool,
    _session: &'a AudioSession,
}

impl Connection<'_> {
    pub fn state(&self) -> Result<ConnectionState> {
        self.raw.State().stage("connectionState")
    }

    pub fn close(mut self) -> Result<()> {
        self.unsubscribe();
        self.raw.Close().stage("close")?;
        self.closed = true;
        Ok(())
    }

    fn unsubscribe(&mut self) {
        if let Some(token) = self.token.take() {
            let _ = self.raw.RemoveStateChanged(token);
        }
    }
}

impl Drop for Connection<'_> {
    fn drop(&mut self) {
        if self.awaiting_native {
            // An outer timeout or process shutdown can still drop the future.
            // Release our COM reference without closing a native object in use.
            return;
        }
        self.unsubscribe();
        if !self.closed {
            let _ = self.raw.Close();
        }
    }
}
mod routing;
