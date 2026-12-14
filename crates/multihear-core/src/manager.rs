// MultiHear-authored portions: GPL-3.0-only with the permission in LICENSE-EXCEPTION.md.
use crate::{Action, Device, DeviceState, Diagnostic, Failure, Snapshot};
use multihear_audio::{
    AudioError, AudioSession, ConnectionState, Discovery, Source, SourceWatcher,
    legacy_receiver_address,
};
use multihear_config::{DevicePolicies, load_policies, save_policies};
use std::{
    collections::{BTreeMap, BTreeSet, VecDeque},
    io,
    time::{Duration, SystemTime, UNIX_EPOCH},
};
mod power;
use tokio::{
    sync::{mpsc, oneshot, watch},
    task::LocalSet,
    time::Instant,
};

const MAX_CONNECTIONS: usize = 8;
const MAX_RETRIES: u32 = 6;
const STABLE_CONNECTION: Duration = Duration::from_secs(30);

impl From<AudioError> for Failure {
    fn from(error: AudioError) -> Self {
        Self {
            stage: error.stage.into(),
            code: error.code,
        }
    }
}

#[derive(Clone)]
pub struct Manager {
    requests: mpsc::Sender<Event>,
    updates: watch::Receiver<Snapshot>,
}

impl Manager {
    pub fn start() -> io::Result<Self> {
        let (requests, queue) = mpsc::channel(48);
        let (updates, snapshots) = watch::channel(Snapshot {
            scanning: true,
            ..Snapshot::default()
        });
        let (native, events) = mpsc::unbounded_channel();
        let runtime = tokio::runtime::Builder::new_current_thread()
            .enable_time()
            .build()?;
        std::thread::Builder::new()
            .name("multihear-device-manager".into())
            .spawn(move || {
                let tasks = LocalSet::new();
                runtime.block_on(tasks.run_until(run(queue, events, native, updates)));
                // Drop outstanding local connection tasks and their WinRT objects on the owning thread.
                drop(tasks);
            })?;
        Ok(Self {
            requests,
            updates: snapshots,
        })
    }

    pub fn subscribe(&self) -> watch::Receiver<Snapshot> {
        self.updates.clone()
    }

    pub async fn action(&self, action: Action) -> Result<(), Failure> {
        let (reply, result) = oneshot::channel();
        self.requests
            .send(Event::Request(action, reply))
            .await
            .map_err(|_| Failure::stage("worker"))?;
        result.await.map_err(|_| Failure::stage("worker"))?
    }

    pub async fn shutdown(&self) {
        let _ = self.request_shutdown(false).await;
    }

    pub async fn shutdown_if_idle(&self) -> Result<bool, Failure> {
        self.request_shutdown(true).await
    }

    async fn request_shutdown(&self, only_if_idle: bool) -> Result<bool, Failure> {
        let (reply, finished) = oneshot::channel();
        self.requests
            .send(Event::Shutdown {
                reply,
                only_if_idle,
            })
            .await
            .map_err(|_| Failure::stage("worker"))?;
        finished.await.map_err(|_| Failure::stage("worker"))
    }
}

enum Event {
    Request(Action, oneshot::Sender<Result<(), Failure>>),
    Shutdown {
        reply: oneshot::Sender<bool>,
        only_if_idle: bool,
    },
    Discovery(u64, Discovery),
    OutputChanged,
    Resumed,
    Opened(String, u64),
    Finished(String, u64, Result<(), Failure>),
}

struct Entry {
    source: Source,
    available: bool,
    state: DeviceState,
    error: Option<Failure>,
    task: Option<ConnectionTask>,
    pending_connect: Option<bool>,
    suppressed: bool,
    attempt: u32,
    opened_at: Option<Instant>,
    retry: Option<Instant>,
}

struct ConnectionTask {
    generation: u64,
    cancel: Option<oneshot::Sender<()>>,
}

impl Entry {
    fn stop(&mut self) {
        if let Some(cancel) = self.task.as_mut().and_then(|task| task.cancel.take()) {
            let _ = cancel.send(());
        }
        self.pending_connect = None;
        self.opened_at = None;
        self.retry = None;
        self.error = None;
        self.state = DeviceState::Disconnected;
    }
}

struct State {
    snapshot: Snapshot,
    devices: BTreeMap<String, Entry>,
    policies: DevicePolicies,
    discovery: Option<SourceWatcher>,
    restart: Option<Instant>,
    watcher_generation: u64,
    found_in_scan: BTreeSet<String>,
    paired: BTreeSet<u64>,
    pairing_ready: bool,
    sources_ready: bool,
    operation_generation: u64,
    logs: VecDeque<Diagnostic>,
    native: mpsc::UnboundedSender<Event>,
}

impl State {
    fn log(&mut self, event: &str, code: Option<i32>) {
        if self.logs.len() == 80 {
            self.logs.pop_front();
        }
        self.logs.push_back(Diagnostic {
            time: SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .unwrap_or_default()
                .as_secs(),
            event: event.into(),
            code,
        });
    }

    fn publish(&mut self, updates: &watch::Sender<Snapshot>) {
        self.snapshot.revision += 1;
        self.snapshot.devices = self
            .devices
            .iter()
            .filter(|(_, entry)| {
                entry
                    .source
                    .bluetooth_address
                    .is_some_and(|address| self.paired.contains(&address))
            })
            .map(|(id, entry)| Device {
                id: id.clone(),
                name: entry.source.name.clone(),
                paired: Some(true),
                available: entry.available && self.pairing_ready,
                state: entry.state,
                policy: self.policies.get(id).copied().unwrap_or_default(),
                error: entry.error.clone(),
            })
            .collect();
        self.snapshot
            .devices
            .sort_by(|left, right| left.name.cmp(&right.name).then(left.id.cmp(&right.id)));
        self.snapshot.connected = self
            .snapshot
            .devices
            .iter()
            .filter(|d| d.state == DeviceState::Connected)
            .count();
        self.snapshot.diagnostics = self.logs.iter().cloned().collect();
        updates.send_replace(self.snapshot.clone());
    }

    fn watch(&mut self, session: &AudioSession) {
        self.discovery.take();
        self.watcher_generation += 1;
        self.found_in_scan.clear();
        self.pairing_ready = false;
        self.sources_ready = false;
        let generation = self.watcher_generation;
        let native = self.native.clone();
        self.restart = None;
        match session.watch_sources(move |event| {
            let _ = native.send(Event::Discovery(generation, event));
        }) {
            Ok(watcher) => {
                self.discovery = Some(watcher);
                self.snapshot.scanning = true;
                self.snapshot.discovery_error = None;
            }
            Err(error) => {
                self.snapshot.scanning = false;
                self.log(error.stage, error.code);
                if error.stage != "unsupported" {
                    self.restart = Some(Instant::now() + Duration::from_secs(30));
                }
                self.snapshot.discovery_error = Some(error.into());
            }
        }
    }

    fn refresh_output(&mut self, session: &AudioSession) -> bool {
        let (input_id, inputs, input_error) = match session.capture_inventory() {
            Ok(inventory) => (
                inventory.default.map(|endpoint| endpoint.id),
                inventory.endpoints.map(|endpoints| {
                    endpoints
                        .into_iter()
                        .map(|endpoint| crate::RenderEndpoint {
                            id: endpoint.id,
                            name: endpoint.name,
                        })
                        .collect()
                }),
                None,
            ),
            Err(error) => (None, Ok(Vec::new()), Some(Failure::from(error))),
        };
        let (inputs, input_error) = match inputs {
            Ok(inputs) => (Some(inputs), input_error),
            Err(error) => (None, Some(Failure::from(error))),
        };
        let (active, endpoints, error) = match session.output_inventory() {
            Ok(inventory) => match inventory.endpoints {
                Ok(endpoints) => (
                    inventory.default,
                    Some(
                        endpoints
                            .into_iter()
                            .map(|endpoint| crate::RenderEndpoint {
                                id: endpoint.id,
                                name: endpoint.name,
                            })
                            .collect(),
                    ),
                    None,
                ),
                Err(error) => (inventory.default, None, Some(Failure::from(error))),
            },
            Err(error) => (None, None, Some(Failure::from(error))),
        };
        let (id, output) = active
            .map(|endpoint| (Some(endpoint.id), Some(endpoint.name)))
            .unwrap_or_default();
        let changed = self.snapshot.default_output_id != id
            || self.snapshot.output != output
            || self.snapshot.render_endpoints != endpoints
            || self.snapshot.output_error != error
            || self.snapshot.audio_input.as_ref().is_none_or(|input| {
                input.default_id != input_id
                    || input.endpoints != inputs
                    || input.error != input_error
            });
        self.snapshot.audio_input = Some(Box::new(crate::CaptureInventory {
            default_id: input_id,
            endpoints: inputs,
            error: input_error,
        }));
        self.snapshot.default_output_id = id;
        self.snapshot.output = output;
        self.snapshot.render_endpoints = endpoints;
        self.snapshot.output_error = error;
        changed
    }

    fn may_reconnect(&self, id: &str) -> bool {
        self.policies
            .get(id)
            .is_some_and(|policy| policy.trusted && policy.auto_connect)
            && self.devices.get(id).is_some_and(|device| {
                !device.suppressed && device.available && self.is_paired(&device.source)
            })
    }

    fn is_paired(&self, source: &Source) -> bool {
        self.pairing_ready
            && source
                .bluetooth_address
                .is_some_and(|address| self.paired.contains(&address))
    }

    fn connect(&mut self, id: &str, retry: bool) -> Result<(), Failure> {
        let busy = self
            .devices
            .values()
            .filter(|device| device.task.is_some())
            .count();
        if !self
            .devices
            .get(id)
            .is_some_and(|entry| entry.available && self.is_paired(&entry.source))
        {
            return Err(Failure::stage("sourceUnavailable"));
        }
        let entry = self.devices.get_mut(id).expect("eligible source exists");
        if let Some(task) = &entry.task {
            if task.cancel.is_none() {
                if !retry {
                    entry.suppressed = false;
                    entry.attempt = 0;
                }
                // Preserve a manual request if discovery also requested a reconnect.
                entry.pending_connect = Some(entry.pending_connect.unwrap_or(true) && retry);
                entry.state = if retry && entry.pending_connect != Some(false) {
                    DeviceState::Reconnecting
                } else {
                    DeviceState::Connecting
                };
            }
            return Ok(());
        }
        if busy >= MAX_CONNECTIONS {
            return Err(Failure::stage("connectionLimit"));
        }
        if !retry {
            entry.suppressed = false;
            entry.attempt = 0;
        }
        entry.retry = None;
        entry.opened_at = None;
        entry.error = None;
        entry.state = if retry {
            DeviceState::Reconnecting
        } else {
            DeviceState::Connecting
        };
        self.operation_generation += 1;
        let generation = self.operation_generation;
        let native = self.native.clone();
        let source = entry.source.clone();
        let (cancel, cancelled) = oneshot::channel();
        tokio::task::spawn_local(async move {
            let result = hold(&source, generation, &native, cancelled).await;
            let _ = native.send(Event::Finished(source.id, generation, result));
        });
        entry.task = Some(ConnectionTask {
            generation,
            cancel: Some(cancel),
        });
        self.log(if retry { "reconnecting" } else { "connecting" }, None);
        Ok(())
    }

    fn apply(&mut self, action: Action, session: &AudioSession) -> Result<(), Failure> {
        match action {
            Action::Connect { id } => self.connect(&id, false)?,
            Action::Disconnect { id } => {
                let entry = self
                    .devices
                    .get_mut(&id)
                    .ok_or_else(|| Failure::stage("sourceUnavailable"))?;
                entry.suppressed = true;
                entry.stop();
                self.log("disconnected", None);
            }
            Action::DisconnectAll => {
                for entry in self.devices.values_mut() {
                    entry.suppressed = true;
                    entry.stop();
                }
                self.log("disconnected", None);
            }
            Action::SetPolicy { id, mut policy } => {
                if !self
                    .devices
                    .get(&id)
                    .is_some_and(|entry| self.is_paired(&entry.source))
                {
                    return Err(Failure::stage("sourceUnavailable"));
                }
                let entry = self
                    .devices
                    .get_mut(&id)
                    .ok_or_else(|| Failure::stage("sourceUnavailable"))?;
                policy.auto_connect &= policy.trusted;
                let mut next = self.policies.clone();
                if policy.trusted {
                    next.insert(id.clone(), policy);
                } else {
                    next.remove(&id);
                }
                save_policies(&next).map_err(|_| Failure::stage("savePolicy"))?;
                self.policies = next;
                if !policy.auto_connect {
                    entry.retry = None;
                    if entry.state == DeviceState::Reconnecting {
                        entry.stop();
                    }
                } else if self.may_reconnect(&id) {
                    // Persistence and connection limits are independent outcomes.
                    if let Err(error) = self.connect(&id, true) {
                        self.log(&error.stage, error.code);
                    }
                }
            }
            Action::ConnectTrusted => {
                let trusted: Vec<_> = self
                    .policies
                    .iter()
                    .filter(|(id, policy)| {
                        policy.trusted
                            && self.devices.get(*id).is_some_and(|device| {
                                device.available
                                    && device.task.is_none()
                                    && self.is_paired(&device.source)
                            })
                    })
                    .map(|(id, _)| id.clone())
                    .collect();
                for id in trusted {
                    self.connect(&id, false)?;
                }
            }
            Action::Refresh => {
                self.watch(session);
                self.refresh_output(session);
            }
        }
        Ok(())
    }

    fn found(&mut self, source: Source) {
        let id = source.id.clone();
        self.found_in_scan.insert(id.clone());
        let entry = self.devices.entry(id.clone()).or_insert_with(|| Entry {
            source: source.clone(),
            available: false,
            state: DeviceState::Available,
            error: None,
            task: None,
            pending_connect: None,
            suppressed: false,
            attempt: 0,
            opened_at: None,
            retry: None,
        });
        let arrived = !entry.available;
        entry.source = source;
        entry.available = true;
        if arrived && !entry.suppressed {
            entry.state = DeviceState::Available;
            entry.attempt = 0;
        }
        if arrived && self.may_reconnect(&id) {
            let _ = self.connect(&id, true);
        }
    }

    fn removed(&mut self, id: &str) {
        self.found_in_scan.remove(id);
        if let Some(entry) = self.devices.get_mut(id) {
            entry.available = false;
            entry.stop();
        }
    }

    fn reconcile_pairings(&mut self, paired: BTreeSet<u64>) -> bool {
        let previous = std::mem::replace(&mut self.paired, paired);
        let first = !std::mem::replace(&mut self.pairing_ready, true);
        self.snapshot.scanning = !self.sources_ready;
        for entry in self.devices.values_mut() {
            if !entry
                .source
                .bluetooth_address
                .is_some_and(|address| self.paired.contains(&address))
            {
                // Keep any retiring operation owned until its WinRT task finishes.
                entry.stop();
                entry.suppressed = false;
            }
        }
        let count = self.policies.len();
        self.policies.retain(|id, _| {
            self.devices
                .get(id)
                .and_then(|entry| entry.source.bluetooth_address)
                .or_else(|| legacy_receiver_address(id))
                .is_none_or(|address| self.paired.contains(&address))
        });
        let newly_eligible: Vec<_> = self
            .devices
            .iter()
            .filter(|(id, entry)| {
                entry
                    .source
                    .bluetooth_address
                    .is_some_and(|address| first || !previous.contains(&address))
                    && entry.task.is_none()
                    && entry.retry.is_none()
                    && entry.state == DeviceState::Available
                    && self.may_reconnect(id)
            })
            .map(|(id, _)| id.clone())
            .collect();
        for id in newly_eligible {
            let _ = self.connect(&id, true);
        }
        count != self.policies.len()
    }

    fn finished(&mut self, id: &str, generation: u64, result: Result<(), Failure>) {
        let reconnect = self.may_reconnect(id);
        let Some(entry) = self.devices.get_mut(id) else {
            return;
        };
        let Some(task) = &entry.task else { return };
        if task.generation != generation {
            return;
        }
        let cancelled = task.cancel.is_none();
        entry.task.take();
        if entry
            .opened_at
            .take()
            .is_some_and(|opened| opened.elapsed() >= STABLE_CONNECTION)
        {
            entry.attempt = 0;
        }
        if cancelled {
            match entry.pending_connect.take() {
                Some(false) => {
                    let _ = self.connect(id, false);
                }
                Some(true) if reconnect => {
                    let _ = self.connect(id, true);
                }
                _ => {
                    entry.state = DeviceState::Disconnected;
                }
            }
            return;
        }
        entry.error = result.err();
        entry.state = if entry.error.is_some() {
            DeviceState::Error
        } else {
            DeviceState::Disconnected
        };
        let event = entry
            .error
            .clone()
            .unwrap_or_else(|| Failure::stage("disconnected"));
        if reconnect && entry.attempt < MAX_RETRIES {
            let jitter = getrandom::u32().unwrap_or_default() % 750;
            entry.retry = Some(
                Instant::now()
                    + Duration::from_millis((2_000 << entry.attempt) + u64::from(jitter)),
            );
            entry.attempt += 1;
            entry.state = DeviceState::Reconnecting;
        }
        self.log(&event.stage, event.code);
    }

    fn tick(&mut self, session: &AudioSession) {
        let now = Instant::now();
        if self.restart.is_some_and(|time| time <= now) {
            self.watch(session);
        }
        let due: Vec<_> = self
            .devices
            .iter_mut()
            .filter_map(|(id, entry)| {
                if entry.retry.is_some_and(|retry| retry <= now) {
                    entry.retry = None;
                    Some(id.clone())
                } else {
                    None
                }
            })
            .collect();
        for id in due {
            if self.may_reconnect(&id)
                && let Err(error) = self.connect(&id, true)
            {
                self.devices.get_mut(&id).expect("retry entry exists").state = DeviceState::Error;
                self.log(&error.stage, error.code);
            }
        }
    }
}

async fn hold(
    source: &Source,
    generation: u64,
    events: &mpsc::UnboundedSender<Event>,
    mut cancel: oneshot::Receiver<()>,
) -> Result<(), Failure> {
    let session = AudioSession::initialize()?;
    let (state_changed, mut states) = mpsc::unbounded_channel();
    let connection = tokio::time::timeout(
        Duration::from_secs(25),
        session.connect_async(
            source,
            move |state| {
                let _ = state_changed.send(state);
            },
            || !matches!(cancel.try_recv(), Err(oneshot::error::TryRecvError::Empty)),
        ),
    )
    .await
    .map_err(|_| Failure::stage("openTimedOut"))??;
    let Some(connection) = connection else {
        return Ok(());
    };
    let opening = tokio::time::timeout(Duration::from_secs(10), async {
        loop {
            if connection.state()? == ConnectionState::Opened {
                return Ok::<_, Failure>(());
            }
            if states.recv().await.is_none() {
                return Err(Failure::stage("openFailed"));
            }
        }
    });
    tokio::select! {
        biased;
        _ = &mut cancel => { connection.close()?; return Ok(()); }
        result = opening => { result.map_err(|_| Failure::stage("openTimedOut"))??; }
    }
    let _ = events.send(Event::Opened(source.id.clone(), generation));
    loop {
        tokio::select! {
            biased;
            _ = &mut cancel => break,
            state = states.recv() => {
                if state.is_none() || connection.state()? == ConnectionState::Closed { break; }
            }
        }
    }
    connection.close()?;
    Ok(())
}

async fn run(
    mut queue: mpsc::Receiver<Event>,
    mut events: mpsc::UnboundedReceiver<Event>,
    native: mpsc::UnboundedSender<Event>,
    updates: watch::Sender<Snapshot>,
) {
    let epoch = getrandom::u64()
        .unwrap_or_else(|_| u64::from(std::process::id()))
        .to_string();
    let session = match AudioSession::initialize() {
        Ok(session) => session,
        Err(error) => {
            updates.send_replace(Snapshot {
                epoch,
                revision: 1,
                discovery_error: Some(error.into()),
                ..Snapshot::default()
            });
            while let Some(event) = queue.recv().await {
                match event {
                    Event::Request(_, reply) => {
                        let _ = reply.send(Err(Failure::stage("initialize")));
                    }
                    Event::Shutdown { reply, .. } => {
                        let _ = reply.send(true);
                        break;
                    }
                    _ => {}
                }
            }
            return;
        }
    };
    let policies = load_policies();
    let policy_error = policies.is_err();
    let mut state = State {
        snapshot: Snapshot {
            epoch,
            ..Snapshot::default()
        },
        devices: BTreeMap::new(),
        policies: policies.unwrap_or_default(),
        discovery: None,
        restart: None,
        watcher_generation: 0,
        found_in_scan: BTreeSet::new(),
        paired: BTreeSet::new(),
        pairing_ready: false,
        sources_ready: false,
        operation_generation: 0,
        logs: VecDeque::new(),
        native: native.clone(),
    };
    if policy_error {
        state.log("loadPolicy", None);
    }
    let power_events = native.clone();
    let _power = power::ResumeNotification::register(move || {
        let _ = power_events.send(Event::Resumed);
    });
    if _power.is_err() {
        state.log("powerNotification", None);
    }
    let _output = session
        .watch_output(move || {
            let _ = native.send(Event::OutputChanged);
        })
        .map_err(|error| state.log(error.stage, error.code))
        .ok();
    state.refresh_output(&session);
    state.watch(&session);
    state.publish(&updates);
    loop {
        let due = state
            .devices
            .values()
            .filter_map(|entry| entry.retry)
            .chain(state.restart)
            .min();
        let event = tokio::select! {
            event = queue.recv() => { if event.is_none() { break; } event }
            event = events.recv() => event,
            _ = async { if let Some(due) = due { tokio::time::sleep_until(due).await; } else { std::future::pending::<()>().await; } } => None,
        };
        match event {
            None => state.tick(&session),
            Some(Event::Shutdown {
                reply,
                only_if_idle,
            }) => {
                if only_if_idle
                    && state
                        .devices
                        .values()
                        .any(|entry| entry.task.is_some() || entry.retry.is_some())
                {
                    let _ = reply.send(false);
                    continue;
                }
                for entry in state.devices.values_mut() {
                    entry.stop();
                }
                state.discovery.take();
                // Keep the COM apartment alive while in-flight WinRT phases drain.
                while state.devices.values().any(|entry| entry.task.is_some()) {
                    if let Some(Event::Finished(id, generation, _)) = events.recv().await
                        && let Some(entry) = state.devices.get_mut(&id)
                        && entry
                            .task
                            .as_ref()
                            .is_some_and(|task| task.generation == generation)
                    {
                        entry.task.take();
                    }
                }
                let _ = multihear_config::save_event_log(&state.logs);
                let _ = reply.send(true);
                break;
            }
            Some(Event::Request(action, reply)) => {
                let result = state.apply(action, &session);
                let _ = reply.send(result);
            }
            Some(Event::Discovery(generation, event)) if generation == state.watcher_generation => {
                match event {
                    Discovery::Found(source) => state.found(source),
                    Discovery::Removed(id) => state.removed(&id),
                    Discovery::Ready => {
                        state.sources_ready = true;
                        state.snapshot.scanning = !state.pairing_ready;
                        for (id, entry) in &mut state.devices {
                            if entry.available && !state.found_in_scan.contains(id) {
                                entry.available = false;
                                entry.stop();
                            }
                        }
                    }
                    Discovery::Pairings(paired) => {
                        if state.reconcile_pairings(paired)
                            && save_policies(&state.policies).is_err()
                        {
                            state.log("savePolicy", None);
                        }
                    }
                    Discovery::PairingStopped => {
                        state.pairing_ready = false;
                        state.snapshot.scanning = false;
                        state.restart = Some(Instant::now() + Duration::from_secs(30));
                        state.log("pairingWatcherStopped", None);
                    }
                    Discovery::Stopped => {
                        state.discovery.take();
                        state.watcher_generation += 1;
                        state.pairing_ready = false;
                        for entry in state.devices.values_mut() {
                            entry.available = false;
                            entry.stop();
                        }
                        state.snapshot.scanning = false;
                        state.snapshot.discovery_error = Some(Failure::stage("watcherStopped"));
                        state.restart = Some(Instant::now() + Duration::from_secs(3));
                        state.log("watcherStopped", None);
                    }
                }
            }
            Some(Event::Discovery(..)) => continue,
            Some(Event::OutputChanged) => {
                if !state.refresh_output(&session) {
                    continue;
                }
            }
            Some(Event::Resumed) => {
                state.log("resumed", None);
                state.refresh_output(&session);
                state.watch(&session);
            }
            Some(Event::Opened(id, generation)) => {
                if let Some(entry) = state.devices.get_mut(&id)
                    && entry
                        .task
                        .as_ref()
                        .is_some_and(|task| task.generation == generation && task.cancel.is_some())
                {
                    entry.state = DeviceState::Connected;
                    entry.opened_at = Some(Instant::now());
                    state.log("connected", None);
                }
            }
            Some(Event::Finished(id, generation, result)) => {
                state.finished(&id, generation, result)
            }
        }
        state.publish(&updates);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use multihear_config::DevicePolicy;

    fn fixture() -> (State, Source) {
        let (native, _) = mpsc::unbounded_channel();
        let mut state = State {
            snapshot: Snapshot::default(),
            devices: BTreeMap::new(),
            policies: DevicePolicies::new(),
            discovery: None,
            restart: None,
            watcher_generation: 0,
            found_in_scan: BTreeSet::new(),
            paired: BTreeSet::from([1, 2]),
            pairing_ready: true,
            sources_ready: true,
            operation_generation: 0,
            logs: VecDeque::new(),
            native,
        };
        let source = Source {
            id: "one".into(),
            name: "Fixture".into(),
            bluetooth_address: Some(1),
        };
        state.found(source.clone());
        (state, source)
    }

    #[test]
    fn discovery_requires_explicit_trust_and_respects_suppression() {
        let (mut state, source) = fixture();
        assert!(!state.may_reconnect(&source.id));
        state.policies.insert(
            source.id.clone(),
            DevicePolicy {
                trusted: false,
                auto_connect: true,
            },
        );
        assert!(!state.may_reconnect(&source.id));
        state.policies.get_mut(&source.id).unwrap().trusted = true;
        assert!(state.may_reconnect(&source.id));
        state.devices.get_mut(&source.id).unwrap().suppressed = true;
        state.removed(&source.id);
        state.found(source.clone());
        assert!(!state.may_reconnect(&source.id));
        assert!(state.devices[&source.id].task.is_none());
    }

    #[tokio::test]
    async fn unpaired_receiver_is_hidden_and_releases_only_its_own_task() {
        LocalSet::new()
            .run_until(async {
                let (mut state, source) = fixture();
                state.found(Source {
                    id: "two".into(),
                    name: "Second phone".into(),
                    bluetooth_address: Some(2),
                });
                state.connect(&source.id, false).unwrap();
                state.connect("two", false).unwrap();
                state.devices.get_mut("two").unwrap().state = DeviceState::Connected;
                let trusted = DevicePolicy {
                    trusted: true,
                    auto_connect: true,
                };
                state.policies.insert(source.id.clone(), trusted);
                state.policies.insert("two".into(), trusted);
                assert!(state.reconcile_pairings(BTreeSet::from([2])));
                // Windows can still advertise the retired audio interface.
                state.found(source.clone());
                let (updates, snapshot) = watch::channel(Snapshot::default());
                state.publish(&updates);
                assert_eq!(snapshot.borrow().devices[0].id, "two");
                assert_eq!(snapshot.borrow().devices.len(), 1);
                assert_eq!(snapshot.borrow().connected, 1);
                assert_eq!(state.policies.len(), 1);
                assert!(!state.policies.contains_key(&source.id));
                assert!(
                    state.devices[&source.id]
                        .task
                        .as_ref()
                        .unwrap()
                        .cancel
                        .is_none()
                );
                assert!(state.devices["two"].task.as_ref().unwrap().cancel.is_some());
                assert!(state.connect(&source.id, false).is_err());
                let retired = state.devices[&source.id].task.as_ref().unwrap().generation;
                state.finished(&source.id, retired, Ok(()));
                assert!(state.devices[&source.id].task.is_none());
                assert!(!state.reconcile_pairings(BTreeSet::from([1, 2])));
                state.publish(&updates);
                assert_eq!(snapshot.borrow().devices.len(), 2);
                assert!(!state.may_reconnect(&source.id));
            })
            .await;
    }

    #[test]
    fn discovery_loss_retains_pairing_but_restart_prunes_old_unpaired_trust() {
        let (mut state, source) = fixture();
        let trusted = DevicePolicy {
            trusted: true,
            auto_connect: false,
        };
        state.policies.insert(source.id.clone(), trusted);
        state.removed(&source.id);
        assert!(!state.reconcile_pairings(BTreeSet::from([1, 2])));
        assert_eq!(
            state.policies.get(&source.id).map(|policy| policy.trusted),
            Some(true)
        );
        let (updates, snapshot) = watch::channel(Snapshot::default());
        state.publish(&updates);
        assert!(!snapshot.borrow().devices[0].available);
        state.found(source);
        state.publish(&updates);
        assert!(snapshot.borrow().devices[0].available);

        let legacy_id = r"\\?\BTHENUM#{0000110a-0000-1000-8000-00805f9b34fb}#7&0&0&020000000002_C00000000#{6994ad04-93ef-11d0-a3cc-00a0c9223196}\SNK";
        // Simulate loading a previous policy before Windows advertises this receiver.
        state.policies.insert(legacy_id.into(), trusted);
        assert!(state.reconcile_pairings(BTreeSet::from([1])));
        assert!(!state.policies.contains_key(legacy_id));
    }

    #[tokio::test]
    async fn rapid_reconnect_waits_for_retired_generation() {
        LocalSet::new()
            .run_until(async {
                let (mut state, source) = fixture();
                let id = &source.id;
                state.connect(id, false).unwrap();
                let first = state.devices[id].task.as_ref().unwrap().generation;
                state.connect(id, false).unwrap();
                assert_eq!(state.operation_generation, first);
                state.devices.get_mut(id).unwrap().stop();
                state.connect(id, false).unwrap();
                assert_eq!(state.operation_generation, first);
                assert_eq!(state.devices[id].pending_connect, Some(false));
                state.finished(id, first, Ok(()));
                let second = state.devices[id].task.as_ref().unwrap().generation;
                assert!(second > first);
                state.finished(id, first, Ok(()));
                assert_eq!(state.devices[id].task.as_ref().unwrap().generation, second);
                state.removed(id);
                state.finished(id, second, Ok(()));
                assert!(state.devices[id].task.is_none());
                assert!(!state.devices[id].available);
            })
            .await;
    }

    #[tokio::test]
    async fn retry_exhaustion_is_terminal_until_a_new_request() {
        LocalSet::new()
            .run_until(async {
                let (mut state, source) = fixture();
                let id = &source.id;
                state.policies.insert(
                    id.clone(),
                    DevicePolicy {
                        trusted: true,
                        auto_connect: true,
                    },
                );
                for attempt in 0..=MAX_RETRIES {
                    state.connect(id, true).unwrap();
                    let generation = state.devices[id].task.as_ref().unwrap().generation;
                    state.finished(id, generation, Err(Failure::stage("openFailed")));
                    assert_eq!(state.devices[id].retry.is_some(), attempt < MAX_RETRIES);
                }
                assert_eq!(state.devices[id].state, DeviceState::Error);
            })
            .await;
    }

    #[tokio::test]
    async fn removing_one_source_keeps_the_other_task_owned() {
        LocalSet::new()
            .run_until(async {
                let (mut state, source) = fixture();
                state.found(Source {
                    id: "two".into(),
                    name: source.name.clone(),
                    bluetooth_address: Some(2),
                });
                state.connect(&source.id, false).unwrap();
                state.connect("two", false).unwrap();
                state.removed(&source.id);
                assert!(
                    state.devices[&source.id]
                        .task
                        .as_ref()
                        .unwrap()
                        .cancel
                        .is_none()
                );
                assert!(state.devices["two"].task.as_ref().unwrap().cancel.is_some());
                assert!(state.devices["two"].available);
            })
            .await;
    }
}
