// MultiHear-authored portions: GPL-3.0-only with the permission in LICENSE-EXCEPTION.md.
use std::{ffi::c_void, io, sync::Mutex};
use windows::Win32::{
    Foundation::HANDLE,
    System::Power::{
        DEVICE_NOTIFY_SUBSCRIBE_PARAMETERS, HPOWERNOTIFY, PowerRegisterSuspendResumeNotification,
        PowerUnregisterSuspendResumeNotification,
    },
    UI::WindowsAndMessaging::{DEVICE_NOTIFY_CALLBACK, PBT_APMRESUMEAUTOMATIC},
};

type Callback = Box<dyn Fn() + Send>;
static ON_RESUME: Mutex<Option<Callback>> = Mutex::new(None);

unsafe extern "system" fn receive(_: *const c_void, event: u32, _: *const c_void) -> u32 {
    if event == PBT_APMRESUMEAUTOMATIC
        && let Ok(callback) = ON_RESUME.lock()
        && let Some(callback) = callback.as_ref()
    {
        callback();
    }
    0
}

pub struct ResumeNotification(*mut c_void);

impl ResumeNotification {
    pub fn register(callback: impl Fn() + Send + 'static) -> io::Result<Self> {
        *ON_RESUME
            .lock()
            .map_err(|_| io::Error::other("Resume callback unavailable"))? =
            Some(Box::new(callback));
        let parameters = DEVICE_NOTIFY_SUBSCRIBE_PARAMETERS {
            Callback: Some(receive),
            Context: std::ptr::null_mut(),
        };
        let mut registration = std::ptr::null_mut();
        let result = unsafe {
            PowerRegisterSuspendResumeNotification(
                DEVICE_NOTIFY_CALLBACK,
                HANDLE((&raw const parameters).cast_mut().cast()),
                &mut registration,
            )
        };
        if result.0 == 0 {
            Ok(Self(registration))
        } else {
            if let Ok(mut callback) = ON_RESUME.lock() {
                *callback = None;
            }
            Err(io::Error::from_raw_os_error(result.0 as i32))
        }
    }
}

impl Drop for ResumeNotification {
    fn drop(&mut self) {
        if let Ok(mut callback) = ON_RESUME.lock() {
            *callback = None;
        }
        let _ = unsafe { PowerUnregisterSuspendResumeNotification(HPOWERNOTIFY(self.0 as isize)) };
    }
}
