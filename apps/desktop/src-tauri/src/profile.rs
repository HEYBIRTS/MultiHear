// MultiHear-authored portions: GPL-3.0-only with the permission in LICENSE-EXCEPTION.md.
//! Opt-in native QA probe. The shipping build excludes this module.
use serde_json::{Value, json};
use std::{
    fs::OpenOptions,
    io::Write,
    path::PathBuf,
    sync::atomic::{AtomicU64, Ordering::Relaxed},
    thread,
    time::{Duration, Instant},
};
use tauri::{Context, WebviewWindow, WebviewWindowBuilder, Wry};
use webview2_com::CallDevToolsProtocolMethodCompletedHandler;
use windows::core::HSTRING;

pub static SNAPSHOTS: AtomicU64 = AtomicU64::new(0);
pub static BATTERY: AtomicU64 = AtomicU64::new(0);
pub static TRAY: AtomicU64 = AtomicU64::new(0);

pub fn configure(mut context: Context<Wry>) -> Context<Wry> {
    if std::env::var_os("MULTIHEAR_PROFILE").is_some() {
        let visibility_test = matches!(
            std::env::var("MULTIHEAR_PROFILE_WINDOW").as_deref(),
            Ok("minimized" | "hidden")
        );
        for window in &mut context.config_mut().app.windows {
            window.create = false;
            if visibility_test {
                window.skip_taskbar = true;
            }
        }
    }
    context
}

fn call(
    window: &WebviewWindow,
    name: &'static str,
    args: &'static str,
    reply: impl FnOnce(Value) + Send + 'static,
) {
    let _ = window.with_webview(move |webview| {
        let Ok(core) = (unsafe { webview.controller().CoreWebView2() }) else {
            return;
        };
        let completed =
            CallDevToolsProtocolMethodCompletedHandler::create(Box::new(move |result, text| {
                if result.is_ok()
                    && let Ok(value) = serde_json::from_str(&text)
                {
                    reply(value);
                }
                Ok(())
            }));
        let _ = unsafe {
            core.CallDevToolsProtocolMethod(&HSTRING::from(name), &HSTRING::from(args), &completed)
        };
    });
}

fn write(path: &PathBuf, value: Value) {
    if let Ok(mut file) = OpenOptions::new().append(true).create(true).open(path) {
        let _ = writeln!(file, "{value}");
    }
}

pub fn setup(app: &tauri::App) -> tauri::Result<()> {
    let Some(path) = std::env::var_os("MULTIHEAR_PROFILE").map(PathBuf::from) else {
        return Ok(());
    };
    let Some(config) = app.config().app.windows.first() else {
        return Ok(());
    };
    let window = WebviewWindowBuilder::from_config(app, config)?
        .initialization_script(include_str!("profile-init.js"))
        .build()?;
    let phase = std::env::var("MULTIHEAR_PROFILE_WINDOW").unwrap_or_default();
    thread::spawn(move || {
        let start = Instant::now();
        call(&window, "Performance.enable", "{}", |_| {});
        for index in 0..=14 {
            if index == 3 {
                match phase.as_str() {
                    "minimized" => {
                        let _ = window.minimize();
                    }
                    "hidden" => {
                        let _ = crate::set_native_visibility(&window, false);
                    }
                    _ => {}
                }
            }
            if index == 10 {
                match phase.as_str() {
                    "minimized" => {
                        let _ = window.unminimize();
                    }
                    "hidden" => {
                        let _ = crate::set_native_visibility(&window, true);
                    }
                    _ => {}
                }
            }
            let elapsed = start.elapsed().as_millis();
            write(
                &path,
                json!({"ms": elapsed, "nativeVisible": window.is_visible().ok(),
                "nativeMinimized": window.is_minimized().ok(), "pid": std::process::id(),
                "snapshots": SNAPSHOTS.load(Relaxed), "powerQueries": BATTERY.load(Relaxed), "trayUpdates": TRAY.load(Relaxed)}),
            );
            let data = path.clone();
            call(&window, "Performance.getMetrics", "{}", move |entry| {
                write(&data, json!({"ms": elapsed, "cdp": entry}));
            });
            let data = path.clone();
            call(
                &window,
                "Runtime.evaluate",
                r#"{"expression":"window.__multihearProfile?.()","returnByValue":true}"#,
                move |entry| {
                    if let Some(value) = entry.pointer("/result/value") {
                        write(&data, json!({"ms": elapsed, "javascript": value}));
                    }
                },
            );
            thread::sleep(Duration::from_secs(5));
        }
    });
    Ok(())
}
