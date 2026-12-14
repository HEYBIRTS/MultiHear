// MultiHear-authored portions: GPL-3.0-only with the permission in LICENSE-EXCEPTION.md.
use multihear_ipc::Request;
use std::sync::atomic::{AtomicBool, Ordering::SeqCst};
use tauri::{AppHandle, Emitter, Manager, WebviewWindowBuilder};

static QUITTING: AtomicBool = AtomicBool::new(false);
static UPDATE_INTENT: AtomicBool = AtomicBool::new(false);

#[tauri::command]
pub fn take_update_intent() -> bool {
    UPDATE_INTENT.swap(false, SeqCst)
}

pub fn open(app: &AppHandle, check: bool) -> tauri::Result<()> {
    if QUITTING.load(SeqCst) {
        return Ok(());
    }
    if check {
        UPDATE_INTENT.store(true, SeqCst);
    }
    if let Some(window) = app.get_webview_window("main") {
        crate::set_native_visibility(&window, true)?;
        window.unminimize()?;
        window.set_focus()?;
        if check {
            let _ = window.emit("multihear-update-intent", ());
        }
        return Ok(());
    }
    let Some(config) = app.config().app.windows.first() else {
        return Ok(());
    };
    let window = WebviewWindowBuilder::from_config(app, config)?.build()?;
    round(&window);
    Ok(())
}

pub fn close_window(app: &AppHandle) {
    let Some(window) = app.get_webview_window("main") else {
        return;
    };
    let keep_window = multihear_config::load().is_ok_and(|loaded| loaded.preferences.close_to_tray);
    let _ = crate::set_native_visibility(&window, false);
    if !keep_window {
        let _ = window.destroy();
    }
}

pub fn round(window: &tauri::WebviewWindow) {
    use windows::Win32::Graphics::Dwm::{
        DWMWA_WINDOW_CORNER_PREFERENCE, DWMWCP_ROUND, DwmSetWindowAttribute,
    };
    if let Ok(hwnd) = window.hwnd() {
        let corner = DWMWCP_ROUND;
        let _ = unsafe {
            DwmSetWindowAttribute(
                hwnd,
                DWMWA_WINDOW_CORNER_PREFERENCE,
                (&raw const corner).cast(),
                size_of_val(&corner) as u32,
            )
        };
    }
}

pub fn ensure_agent(app: &AppHandle) {
    let app = app.clone();
    tauri::async_runtime::spawn(async move {
        let mut launch = true;
        let mut epoch = String::new();
        let mut revision = 0;
        let mut route = None;
        while !QUITTING.load(SeqCst) {
            match crate::agent::send(
                Request::Snapshot {
                    epoch: epoch.clone(),
                    revision,
                },
                launch,
            )
            .await
            {
                Ok(multihear_ipc::Response::Snapshot { snapshot }) => {
                    launch = false;
                    let next = (
                        crate::routing::phones(&snapshot),
                        snapshot.render_endpoints.clone(),
                    );
                    if route.as_ref() != Some(&next) && next.1.is_some() {
                        let ok = crate::routing::restore(next.0.clone()).await;
                        let _ = app.emit("multihear-route-error", !ok);
                        route = Some(next);
                    }
                    epoch = snapshot.epoch;
                    revision = snapshot.revision;
                    crate::tray::set_connections(&app, snapshot.connected);
                }
                _ => {
                    crate::tray::set_connections(&app, 0);
                    break;
                }
            }
        }
    });
}

pub fn quit(app: &AppHandle) {
    crate::microphone::stop();
    if QUITTING.swap(true, SeqCst) {
        return;
    }
    crate::agent::block_launches();
    let app = app.clone();
    tauri::async_runtime::spawn(async move {
        let stopped = crate::agent::send(Request::Shutdown, false).await.is_ok()
            || crate::agent::send(Request::Shutdown, false).await.is_ok();
        if stopped {
            if let Some(window) = app.get_webview_window("main") {
                let _ = window.destroy();
            }
            let _ = app.remove_tray_by_id("main");
            app.exit(0);
        } else {
            crate::agent::allow_launches();
            QUITTING.store(false, SeqCst);
            let _ = open(&app, false);
            let _ = app.emit("multihear-quit-error", ());
        }
    });
}
