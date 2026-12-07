// MultiHear-authored portions: GPL-3.0-only with the permission in LICENSE-EXCEPTION.md.
use super::{Discovery, Result, Watcher, WithStage, property_address};
use std::{
    collections::{BTreeMap, BTreeSet},
    sync::{Arc, Mutex},
};
use windows::{
    Devices::Bluetooth::BluetoothDevice,
    Devices::Enumeration::{
        DeviceInformation, DeviceInformationKind, DeviceInformationUpdate, DeviceWatcher,
    },
    Foundation::TypedEventHandler,
    core::{HSTRING, IInspectable},
};
use windows_collections::IIterable;

pub const RECEIVER_ADDRESS: &str = "System.DeviceInterface.Bluetooth.DeviceAddress";
const PAIRED_ADDRESS: &str = "System.Devices.Aep.DeviceAddress";

fn pairing_properties() -> IIterable<HSTRING> {
    vec![
        HSTRING::from(PAIRED_ADDRESS),
        HSTRING::from("System.Devices.Aep.IsPaired"),
    ]
    .into()
}

pub fn parse_address(text: &str) -> Option<u64> {
    let compact = text.replace([':', '-'], "");
    (compact.len() == 12 && compact.as_bytes().iter().all(u8::is_ascii_hexdigit))
        .then(|| u64::from_str_radix(&compact, 16).ok())
        .flatten()
        .filter(|address| *address != 0)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn native_and_legacy_addresses_share_a_stable_key() {
        let legacy = r"\\?\BTHENUM#{0000110a-0000-1000-8000-00805f9b34fb}_VID&0001004c#7&26335934&0&020000000001_C00000000#{6994ad04-93ef-11d0-a3cc-00a0c9223196}\SNK";
        assert_eq!(legacy_receiver_address(legacy), Some(0x0200_0000_0001));
        assert_eq!(
            parse_address("02:00:00:00:00:01"),
            legacy_receiver_address(legacy)
        );
        assert_eq!(
            legacy_receiver_address(&legacy.replace("BTHENUM", "USB")),
            None
        );
        assert_eq!(parse_address("00:00:00:00:00:00"), None);
    }
}

pub fn legacy_receiver_address(id: &str) -> Option<u64> {
    // Older policy files stored only the audio interface ID. Restrict this
    // fallback to the BTHENUM instance suffix used by the Classic receiver.
    let mut parts = id.split('#');
    if !parts.next()?.eq_ignore_ascii_case(r"\\?\BTHENUM") {
        return None;
    }
    parts.next()?;
    let instance = parts.next()?;
    let suffix = instance.rsplit('&').next()?;
    let (address, transport) = suffix.split_once('_')?;
    if transport.len() != 9 || !transport.as_bytes().iter().all(u8::is_ascii_hexdigit) {
        return None;
    }
    parse_address(address)
}

pub fn paired_addresses() -> Result<BTreeSet<u64>> {
    let devices = DeviceInformation::FindAllAsyncWithKindAqsFilterAndAdditionalProperties(
        &BluetoothDevice::GetDeviceSelectorFromPairingState(true).stage("discover")?,
        &pairing_properties(),
        DeviceInformationKind::AssociationEndpoint,
    )
    .stage("discover")?
    .join()
    .stage("discover")?;
    addresses(devices)
}

fn addresses(devices: impl IntoIterator<Item = DeviceInformation>) -> Result<BTreeSet<u64>> {
    let mut addresses = BTreeSet::new();
    for device in devices {
        if device
            .Pairing()
            .and_then(|pairing| pairing.IsPaired())
            .stage("discover")?
        {
            let address = property_address(&device, PAIRED_ADDRESS).ok_or(super::AudioError {
                stage: "discover",
                code: None,
            })?;
            addresses.insert(address);
        }
    }
    Ok(addresses)
}

#[derive(Default)]
struct Inventory {
    devices: BTreeMap<HSTRING, DeviceInformation>,
    ready: bool,
    last: Option<BTreeSet<u64>>,
}

impl Inventory {
    fn publish(&mut self, callback: &dyn Fn(Discovery)) {
        if self.ready {
            // An unresolved endpoint is not evidence that a saved pairing ended.
            match addresses(self.devices.values().cloned()) {
                Ok(addresses) if self.last.as_ref() != Some(&addresses) => {
                    self.last = Some(addresses.clone());
                    callback(Discovery::Pairings(addresses));
                }
                Err(_) => {
                    self.last = None;
                    callback(Discovery::PairingStopped);
                }
                _ => {}
            }
        }
    }
}

pub fn watch(callback: Arc<impl Fn(Discovery) + Send + Sync + 'static>) -> Result<Watcher> {
    let mut subscription = Watcher {
        watcher: DeviceInformation::CreateWatcherWithKindAqsFilterAndAdditionalProperties(
            &BluetoothDevice::GetDeviceSelectorFromPairingState(true).stage("discover")?,
            &pairing_properties(),
            DeviceInformationKind::AssociationEndpoint,
        )
        .stage("discover")?,
        subscriptions: Vec::new(),
    };
    let watcher = &subscription.watcher;
    let inventory = Arc::new(Mutex::new(Inventory::default()));
    let added_inventory = inventory.clone();
    let added_callback = callback.clone();
    let added = watcher
        .Added(&TypedEventHandler::<DeviceWatcher, DeviceInformation>::new(
            move |_, device| {
                if let Some(device) = device.as_ref() {
                    let mut inventory = added_inventory
                        .lock()
                        .unwrap_or_else(|error| error.into_inner());
                    inventory.devices.insert(device.Id()?, device.clone());
                    inventory.publish(&*added_callback);
                }
                Ok(())
            },
        ))
        .stage("discover")?;
    subscription
        .subscriptions
        .push((DeviceWatcher::RemoveAdded, added));
    let updated_inventory = inventory.clone();
    let updated_callback = callback.clone();
    let updated = watcher
        .Updated(
            &TypedEventHandler::<DeviceWatcher, DeviceInformationUpdate>::new(move |_, update| {
                if let Some(update) = update.as_ref() {
                    let mut inventory = updated_inventory
                        .lock()
                        .unwrap_or_else(|error| error.into_inner());
                    if let Some(device) = inventory.devices.get(&update.Id()?) {
                        device.Update(update)?;
                        inventory.publish(&*updated_callback);
                    }
                }
                Ok(())
            }),
        )
        .stage("discover")?;
    subscription
        .subscriptions
        .push((DeviceWatcher::RemoveUpdated, updated));
    let removed_inventory = inventory.clone();
    let removed_callback = callback.clone();
    let removed = watcher
        .Removed(
            &TypedEventHandler::<DeviceWatcher, DeviceInformationUpdate>::new(move |_, device| {
                if let Some(device) = device.as_ref() {
                    let mut inventory = removed_inventory
                        .lock()
                        .unwrap_or_else(|error| error.into_inner());
                    inventory.devices.remove(&device.Id()?);
                    inventory.publish(&*removed_callback);
                }
                Ok(())
            }),
        )
        .stage("discover")?;
    subscription
        .subscriptions
        .push((DeviceWatcher::RemoveRemoved, removed));
    let ready_callback = callback.clone();
    let ready = watcher
        .EnumerationCompleted(&TypedEventHandler::<DeviceWatcher, IInspectable>::new(
            move |_, _| {
                let mut inventory = inventory.lock().unwrap_or_else(|error| error.into_inner());
                inventory.ready = true;
                inventory.publish(&*ready_callback);
                Ok(())
            },
        ))
        .stage("discover")?;
    subscription
        .subscriptions
        .push((DeviceWatcher::RemoveEnumerationCompleted, ready));
    let stopped = watcher
        .Stopped(&TypedEventHandler::<DeviceWatcher, IInspectable>::new(
            move |_, _| {
                callback(Discovery::PairingStopped);
                Ok(())
            },
        ))
        .stage("discover")?;
    subscription
        .subscriptions
        .push((DeviceWatcher::RemoveStopped, stopped));
    watcher.Start().stage("discover")?;
    Ok(subscription)
}
