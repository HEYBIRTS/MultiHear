// MultiHear-authored portions: GPL-3.0-only with the permission in LICENSE-EXCEPTION.md.
use multihear_ipc::{Endpoint, Request};
use std::{
    env, fs, io,
    os::windows::fs::MetadataExt,
    path::{Path, PathBuf},
    thread,
    time::Duration,
};
use windows::Win32::{
    Foundation::{CloseHandle, ERROR_NO_MORE_FILES, HANDLE},
    System::{
        Diagnostics::ToolHelp::{
            CreateToolhelp32Snapshot, PROCESSENTRY32W, Process32FirstW, Process32NextW,
            TH32CS_SNAPPROCESS,
        },
        RemoteDesktop::ProcessIdToSessionId,
    },
};

const PROFILE_FILES: &[&str] = &[
    "settings.json",
    "devices.json",
    "diagnostics.json",
    "recent-events.json",
    "update-history.json",
];
const WEBVIEW_PROFILE: &str = "app.multihear.desktop";
const REPARSE_POINT: u32 = 0x400;

struct Snapshot(HANDLE);

impl Drop for Snapshot {
    fn drop(&mut self) {
        let _ = unsafe { CloseHandle(self.0) };
    }
}

fn session(pid: u32) -> io::Result<u32> {
    let mut id = 0;
    unsafe { ProcessIdToSessionId(pid, &mut id) }.map_err(io::Error::other)?;
    Ok(id)
}

fn ensure_profile_idle() -> io::Result<()> {
    let current = session(std::process::id())?;
    let snapshot = Snapshot(
        unsafe { CreateToolhelp32Snapshot(TH32CS_SNAPPROCESS, 0) }.map_err(io::Error::other)?,
    );
    let mut entry = PROCESSENTRY32W {
        dwSize: size_of::<PROCESSENTRY32W>() as u32,
        ..Default::default()
    };
    unsafe { Process32FirstW(snapshot.0, &mut entry) }.map_err(io::Error::other)?;
    loop {
        let length = entry
            .szExeFile
            .iter()
            .position(|&ch| ch == 0)
            .unwrap_or(entry.szExeFile.len());
        if entry.th32ProcessID != std::process::id()
            && String::from_utf16_lossy(&entry.szExeFile[..length])
                .eq_ignore_ascii_case("multihear-desktop.exe")
            && session(entry.th32ProcessID).is_ok_and(|id| id == current)
        {
            return Err(io::Error::new(
                io::ErrorKind::WouldBlock,
                "A MultiHear process is still using the profile",
            ));
        }
        if let Err(error) = unsafe { Process32NextW(snapshot.0, &mut entry) } {
            if error.code() == ERROR_NO_MORE_FILES.to_hresult() {
                break;
            }
            return Err(io::Error::other(error));
        }
    }
    // A renamed portable executable can still own the same audio-agent pipe.
    let endpoint = Endpoint::current()?;
    let runtime = tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()?;
    match runtime.block_on(async {
        tokio::time::timeout(
            Duration::from_secs(2),
            endpoint.request(&Request::Snapshot {
                epoch: String::new(),
                revision: 0,
            }),
        )
        .await
    }) {
        Ok(Err(error)) if error.kind() == io::ErrorKind::NotFound => Ok(()),
        _ => Err(io::Error::new(
            io::ErrorKind::WouldBlock,
            "A MultiHear agent is still using the profile",
        )),
    }
}

fn profile_root(variable: &str) -> io::Result<PathBuf> {
    let path = env::var_os(variable)
        .map(PathBuf::from)
        .filter(|path| path.is_absolute())
        .ok_or_else(|| io::Error::other("Windows profile path unavailable"))?;
    let path = path.canonicalize()?;
    if path.parent().is_none() {
        return Err(io::Error::other("Profile path must not be a volume root"));
    }
    Ok(path)
}

fn metadata(path: &Path) -> io::Result<Option<fs::Metadata>> {
    match fs::symlink_metadata(path) {
        Ok(info) if info.file_attributes() & REPARSE_POINT == 0 => Ok(Some(info)),
        Ok(_) => Err(io::Error::new(
            io::ErrorKind::PermissionDenied,
            "Setup will not follow a profile link",
        )),
        Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(None),
        Err(error) => Err(error),
    }
}

fn verify_tree(path: &Path) -> io::Result<bool> {
    let Some(info) = metadata(path)? else {
        return Ok(false);
    };
    if info.is_dir() {
        for child in fs::read_dir(path)? {
            verify_tree(&child?.path())?;
        }
    }
    Ok(true)
}

fn delete_with_retry(path: &Path, directory: bool) -> io::Result<()> {
    for attempt in 0..12 {
        if !verify_tree(path)? {
            return Ok(());
        }
        let result = if directory {
            fs::remove_dir_all(path)
        } else {
            fs::remove_file(path)
        };
        match result {
            Err(error) if matches!(error.raw_os_error(), Some(5 | 32 | 145)) && attempt < 11 => {
                thread::sleep(Duration::from_millis(250));
            }
            result => return result,
        }
    }
    unreachable!()
}

pub fn remove_profile() -> io::Result<()> {
    ensure_profile_idle()?;
    let local = profile_root("LOCALAPPDATA")?;
    let roaming = profile_root("APPDATA")?;
    let profile = local.join("MultiHear");
    let files: Vec<_> = PROFILE_FILES
        .iter()
        .map(|name| profile.join(name))
        .collect();
    let caches = [local.join(WEBVIEW_PROFILE), roaming.join(WEBVIEW_PROFILE)];
    let _ = metadata(&profile)?;
    for file in &files {
        if metadata(file)?.is_some_and(|info| !info.is_file()) {
            return Err(io::Error::other(
                "Unexpected item at a MultiHear data file path",
            ));
        }
    }
    for path in &caches {
        if metadata(path)?.is_some_and(|info| !info.is_dir()) {
            return Err(io::Error::other(
                "Unexpected item at a MultiHear cache path",
            ));
        }
        verify_tree(path)?;
    }
    // Remove WebView data first so a locked browser profile does not erase preferences.
    for path in &caches {
        delete_with_retry(path, true)?;
    }
    for file in &files {
        delete_with_retry(file, false)?;
    }
    match fs::remove_dir(&profile) {
        Ok(()) => {}
        Err(error)
            if matches!(
                error.kind(),
                io::ErrorKind::NotFound | io::ErrorKind::DirectoryNotEmpty
            ) => {}
        Err(error) => return Err(error),
    }
    remove_update_payloads()
}

fn remove_update_payloads() -> io::Result<()> {
    for entry in fs::read_dir(env::temp_dir())? {
        let entry = entry?;
        let name = entry.file_name();
        let Some((version, nonce)) = name
            .to_str()
            .and_then(|name| name.strip_prefix("MultiHear-"))
            .and_then(|name| name.rsplit_once("-updater-"))
        else {
            continue;
        };
        if nonce.len() != 6
            || !nonce.bytes().all(|byte| byte.is_ascii_alphanumeric())
            || semver::Version::parse(version).is_err()
            || !entry.file_type()?.is_dir()
        {
            continue;
        }
        let folder = entry.path();
        if !metadata(&folder)?.is_some_and(|info| info.is_dir()) {
            continue;
        }
        let payload = folder.join(format!("MultiHear-{version}-installer.exe"));
        if metadata(&payload)?.is_some_and(|info| info.is_file()) {
            delete_with_retry(&payload, false)?;
        }
        match fs::remove_dir(folder) {
            Ok(()) => {}
            Err(error) if error.kind() == io::ErrorKind::DirectoryNotEmpty => {}
            Err(error) => return Err(error),
        }
    }
    Ok(())
}
