// MultiHear-authored portions: GPL-3.0-only with the permission in LICENSE-EXCEPTION.md.
use multihear_core::Failure;
use multihear_ipc::{Endpoint, Request, Response};
use std::{
    io,
    os::windows::process::CommandExt,
    process::{Child, Command},
    sync::Mutex,
    time::Duration,
};

struct LaunchState {
    closing: bool,
    updating: bool,
    child: Option<Child>,
}

static LAUNCH: Mutex<LaunchState> = Mutex::new(LaunchState {
    closing: false,
    updating: false,
    child: None,
});

pub fn pause_for_update(paused: bool) {
    LAUNCH
        .lock()
        .unwrap_or_else(|error| error.into_inner())
        .updating = paused;
}

pub fn block_launches() {
    LAUNCH
        .lock()
        .unwrap_or_else(|error| error.into_inner())
        .closing = true;
}

pub fn allow_launches() {
    LAUNCH
        .lock()
        .unwrap_or_else(|error| error.into_inner())
        .closing = false;
}

fn child_is_running(state: &mut LaunchState) -> bool {
    match state.child.as_mut().map(Child::try_wait) {
        Some(Ok(None)) => true,
        _ => {
            state.child = None;
            false
        }
    }
}

fn launch_agent() -> io::Result<()> {
    let mut state = LAUNCH
        .lock()
        .map_err(|_| io::Error::other("Agent launch lock unavailable"))?;
    if state.closing || state.updating {
        return Err(io::Error::new(
            io::ErrorKind::Interrupted,
            "Desktop is closing",
        ));
    }
    if !child_is_running(&mut state) {
        state.child = Some(
            Command::new(std::env::current_exe()?)
                .arg("--agent")
                .creation_flags(0x0800_0000)
                .spawn()?,
        );
    }
    Ok(())
}

pub async fn send(request: Request, launch: bool) -> Result<Response, Failure> {
    let endpoint = Endpoint::current().map_err(|_| Failure::stage("agentUnavailable"))?;
    let mut spawned = !launch;
    for _ in 0..24 {
        match endpoint.request(&request).await {
            Ok(Response::Error { error }) => return Err(error),
            Ok(response) => return Ok(response),
            Err(error) if error.raw_os_error() == Some(231) => {}
            Err(error) if error.kind() == io::ErrorKind::NotFound && launch => {
                if !spawned {
                    launch_agent().map_err(|_| Failure::stage("agentUnavailable"))?;
                    spawned = true;
                }
            }
            Err(error)
                if error.kind() == io::ErrorKind::NotFound
                    && matches!(request, Request::Shutdown | Request::ShutdownIfIdle) =>
            {
                if !child_is_running(&mut LAUNCH.lock().unwrap_or_else(|error| error.into_inner()))
                {
                    return Ok(Response::Accepted);
                }
            }
            Err(error) => {
                return Err(Failure {
                    stage: "agentUnavailable".into(),
                    code: error.raw_os_error(),
                });
            }
        }
        tokio::time::sleep(Duration::from_millis(120)).await;
    }
    Err(Failure::stage("agentUnavailable"))
}

const RUN_KEY: &str = r"Software\Microsoft\Windows\CurrentVersion\Run";
const STARTUP_VALUE: &str = "MultiHear";

pub fn startup_enabled() -> bool {
    use winreg::{RegKey, enums::HKEY_CURRENT_USER};
    RegKey::predef(HKEY_CURRENT_USER)
        .open_subkey(RUN_KEY)
        .and_then(|key| key.get_value::<String, _>(STARTUP_VALUE))
        .is_ok()
}

pub fn set_startup(enabled: bool) -> io::Result<()> {
    use winreg::{RegKey, enums::HKEY_CURRENT_USER};
    let (key, _) = RegKey::predef(HKEY_CURRENT_USER).create_subkey(RUN_KEY)?;
    if enabled {
        let path = std::env::current_exe()?;
        key.set_value(STARTUP_VALUE, &format!("\"{}\" --startup", path.display()))
    } else {
        match key.delete_value(STARTUP_VALUE) {
            Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(()),
            result => result,
        }
    }
}

pub fn migrate_startup() {
    use winreg::{
        RegKey,
        enums::{HKEY_CURRENT_USER, KEY_READ, KEY_SET_VALUE},
    };
    if let Ok(path) = std::env::current_exe()
        && let Ok(key) = RegKey::predef(HKEY_CURRENT_USER)
            .open_subkey_with_flags(RUN_KEY, KEY_READ | KEY_SET_VALUE)
        && key
            .get_value::<String, _>(STARTUP_VALUE)
            .is_ok_and(|value| value == format!("\"{}\" --agent", path.display()))
    {
        let _ = key.set_value(STARTUP_VALUE, &format!("\"{}\" --startup", path.display()));
    }
}
