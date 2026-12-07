// MultiHear-authored portions: GPL-3.0-only with the permission in LICENSE-EXCEPTION.md.
use crate::agent;
use multihear_core::Action;
use multihear_ipc::Request;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering::Relaxed};
use tauri::{
    AppHandle,
    menu::{Menu, MenuItem},
    tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent},
};

fn labels(language: &str) -> serde_json::Value {
    let catalog = if language == "tr" {
        include_str!("../../src/locales/tr.json")
    } else {
        include_str!("../../src/locales/en.json")
    };
    serde_json::from_str(catalog).expect("bundled tray translations")
}

static CONNECTIONS: AtomicUsize = AtomicUsize::new(usize::MAX);
static UPDATE_AVAILABLE: AtomicBool = AtomicBool::new(false);

fn menu(app: &AppHandle, language: &str, status: &str) -> tauri::Result<Menu<tauri::Wry>> {
    let labels = labels(language);
    let text = |key: &str| labels[key].as_str().unwrap_or_default();
    let show = MenuItem::with_id(app, "show", text("trayShow"), true, None::<&str>)?;
    let status = MenuItem::with_id(app, "status", status, false, None::<&str>)?;
    let connect = MenuItem::with_id(
        app,
        "trusted",
        text("trayConnectTrusted"),
        true,
        None::<&str>,
    )?;
    let disconnect =
        MenuItem::with_id(app, "disconnect", text("disconnectAll"), true, None::<&str>)?;
    let check = MenuItem::with_id(app, "update", text("checkForUpdates"), true, None::<&str>)?;
    let quit = MenuItem::with_id(app, "quit", text("trayQuit"), true, None::<&str>)?;
    Menu::with_items(app, &[&show, &status, &connect, &disconnect, &check, &quit])
}

fn show(app: &AppHandle) {
    let _ = crate::desktop::open(app, false);
}

fn native_language() -> &'static str {
    use multihear_config::Language;
    match multihear_config::load()
        .map(|entry| entry.preferences.language)
        .unwrap_or_default()
    {
        Language::Tr => "tr",
        Language::En => "en",
        Language::System => {
            let language = unsafe { windows::Win32::Globalization::GetUserDefaultUILanguage() };
            if language & 0x3ff == 0x1f { "tr" } else { "en" }
        }
    }
}

pub fn set_connections(app: &AppHandle, connected: usize) {
    if CONNECTIONS.swap(connected, Relaxed) != connected {
        let _ = update_tray(app.clone(), native_language().to_owned(), connected);
    }
}

pub fn set_update_available(app: &AppHandle, available: bool) {
    if UPDATE_AVAILABLE.swap(available, Relaxed) != available {
        let connected = CONNECTIONS.load(Relaxed);
        if connected != usize::MAX {
            let _ = update_tray(app.clone(), native_language().to_owned(), connected);
        }
    }
}

pub fn setup(app: &AppHandle) -> tauri::Result<()> {
    let Some(icon) = app.default_window_icon() else {
        return Ok(());
    };
    TrayIconBuilder::with_id("main")
        .icon(icon.clone())
        .tooltip("MultiHear")
        .menu(&menu(app, native_language(), "MultiHear")?)
        .show_menu_on_left_click(false)
        .on_tray_icon_event(|tray, event| {
            if matches!(
                event,
                TrayIconEvent::Click {
                    button: MouseButton::Left,
                    button_state: MouseButtonState::Up,
                    ..
                }
            ) {
                show(tray.app_handle());
            }
        })
        .on_menu_event(|app, event| match event.id().as_ref() {
            "show" => show(app),
            "update" => {
                let _ = crate::desktop::open(app, true);
            }
            "trusted" => {
                tauri::async_runtime::spawn(async {
                    let _ = agent::send(
                        Request::Action {
                            action: Action::ConnectTrusted,
                        },
                        true,
                    )
                    .await;
                });
            }
            "disconnect" => {
                tauri::async_runtime::spawn(async {
                    let _ = agent::send(
                        Request::Action {
                            action: Action::DisconnectAll,
                        },
                        false,
                    )
                    .await;
                });
            }
            "quit" => {
                crate::desktop::quit(app);
            }
            _ => {}
        })
        .build(app)?;
    Ok(())
}

#[tauri::command]
pub fn update_tray(app: AppHandle, language: String, connected: usize) -> Result<(), String> {
    #[cfg(feature = "native-profile")]
    crate::profile::TRAY.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
    let Some(tray) = app.tray_by_id("main") else {
        return Ok(());
    };
    let labels = labels(&language);
    let mut hint = labels[if connected == 1 {
        "trayCountOne"
    } else {
        "trayCountOther"
    }]
    .as_str()
    .unwrap_or_default()
    .replace("{count}", &connected.to_string());
    if UPDATE_AVAILABLE.load(Relaxed)
        && let Some(available) = labels["updateAvailable"].as_str()
    {
        hint.push_str(" · ");
        hint.push_str(available);
    }
    tray.set_menu(Some(
        menu(&app, &language, &hint).map_err(|error| error.to_string())?,
    ))
    .and_then(|_| tray.set_tooltip(Some(hint)))
    .map_err(|error| error.to_string())
}
