// MultiHear-authored portions: GPL-3.0-only with the permission in LICENSE-EXCEPTION.md.
use super::{AudioError, AudioSession, Result, WithStage, output::enumerator};
use std::{
    sync::atomic::{AtomicBool, Ordering},
    time::{Duration, Instant},
};
use windows::{
    Win32::{
        Media::Audio::{
            AUDCLNT_BUFFERFLAGS_SILENT, AUDCLNT_SHAREMODE_SHARED, IAudioCaptureClient,
            IAudioClient, WAVEFORMATEXTENSIBLE,
        },
        System::Com::{CLSCTX_ALL, CoTaskMemFree},
    },
    core::{GUID, HSTRING},
};

struct RunningCapture(IAudioClient);
impl Drop for RunningCapture {
    fn drop(&mut self) {
        let _ = unsafe { self.0.Stop() };
    }
}

fn peak(bytes: &[u8], tag: u16, bits: u16) -> Option<f32> {
    let width = usize::from(bits / 8);
    if !matches!((tag, bits), (1, 16 | 24 | 32) | (3, 32)) {
        return None;
    }
    Some(
        bytes
            .chunks_exact(width)
            .map(|sample| match (tag, bits) {
                (3, 32) => {
                    let value = f32::from_le_bytes(sample.try_into().unwrap());
                    if value.is_finite() {
                        value.abs().min(1.0)
                    } else {
                        0.0
                    }
                }
                (_, 16) => {
                    f32::from(i16::from_le_bytes(sample.try_into().unwrap())).abs() / 32768.0
                }
                (_, 24) => {
                    let value = i32::from_le_bytes([
                        sample[0],
                        sample[1],
                        sample[2],
                        if sample[2] & 128 != 0 { 255 } else { 0 },
                    ]);
                    (value as f32).abs() / 8_388_608.0
                }
                _ => {
                    (i32::from_le_bytes(sample.try_into().unwrap()) as f32).abs() / 2_147_483_648.0
                }
            })
            .fold(0.0, f32::max),
    )
}

impl AudioSession {
    /// Explicit local test only. Samples are reduced to a peak immediately and never saved or rendered.
    pub fn test_microphone(
        &self,
        id: Option<&str>,
        stop: &AtomicBool,
        muted: &AtomicBool,
        mut report: impl FnMut(f32),
    ) -> Result<()> {
        if stop.load(Ordering::SeqCst) {
            report(0.0);
            return Ok(());
        }
        let fail = || AudioError {
            stage: "microphoneFormat",
            code: None,
        };
        let inventory = self.capture_inventory()?;
        let selected = id
            .map(str::to_owned)
            .or_else(|| inventory.default.map(|endpoint| endpoint.id))
            .ok_or_else(fail)?;
        if !inventory
            .endpoints?
            .iter()
            .any(|endpoint| endpoint.id == selected)
        {
            return Err(fail());
        }
        let device =
            unsafe { enumerator()?.GetDevice(&HSTRING::from(selected)) }.stage("microphoneOpen")?;
        let client: IAudioClient =
            unsafe { device.Activate(CLSCTX_ALL, None) }.stage("microphoneOpen")?;
        let format = unsafe { client.GetMixFormat() }.stage("microphoneFormat")?;
        // GetMixFormat allocates with CoTaskMemAlloc. Free it even if validation fails.
        let initialized = (|| {
            let base = unsafe { *format };
            let tag = if base.wFormatTag == 0xfffe && base.cbSize >= 22 {
                let extended = unsafe { *(format.cast::<WAVEFORMATEXTENSIBLE>()) };
                let subformat = extended.SubFormat;
                if subformat == GUID::from_u128(0x00000003_0000_0010_8000_00aa00389b71) {
                    3
                } else if subformat == GUID::from_u128(0x00000001_0000_0010_8000_00aa00389b71) {
                    1
                } else {
                    return Err(fail());
                }
            } else {
                base.wFormatTag
            };
            if peak(&[], tag, base.wBitsPerSample).is_none()
                || base.nChannels == 0
                || usize::from(base.nBlockAlign)
                    != usize::from(base.nChannels) * usize::from(base.wBitsPerSample / 8)
            {
                return Err(fail());
            }
            unsafe { client.Initialize(AUDCLNT_SHAREMODE_SHARED, 0, 1_000_000, 0, format, None) }
                .stage("microphoneOpen")?;
            Ok((tag, base.wBitsPerSample, usize::from(base.nBlockAlign)))
        })();
        unsafe { CoTaskMemFree(Some(format.cast())) };
        let (tag, bits, align) = initialized?;
        let capture: IAudioCaptureClient =
            unsafe { client.GetService() }.stage("microphoneOpen")?;
        if stop.load(Ordering::SeqCst) {
            report(0.0);
            return Ok(());
        }
        unsafe { client.Start() }.stage("microphoneOpen")?;
        let _running = RunningCapture(client);
        let deadline = Instant::now() + Duration::from_secs(10);
        while !stop.load(Ordering::SeqCst) && Instant::now() < deadline {
            let mut level: f32 = 0.0;
            while !stop.load(Ordering::SeqCst)
                && Instant::now() < deadline
                && unsafe { capture.GetNextPacketSize() }.stage("microphoneRead")? != 0
            {
                let mut data = std::ptr::null_mut();
                let mut frames = 0;
                let mut flags = 0;
                unsafe { capture.GetBuffer(&mut data, &mut frames, &mut flags, None, None) }
                    .stage("microphoneRead")?;
                let packet_peak = if flags & AUDCLNT_BUFFERFLAGS_SILENT.0 as u32 != 0 || frames == 0
                {
                    Some(0.0)
                } else if data.is_null() {
                    None
                } else {
                    let length = (frames as usize).checked_mul(align);
                    length
                        .filter(|length| *length <= 16 * 1024 * 1024)
                        .and_then(|length| {
                            peak(
                                unsafe { std::slice::from_raw_parts(data, length) },
                                tag,
                                bits,
                            )
                        })
                };
                unsafe { capture.ReleaseBuffer(frames) }.stage("microphoneRead")?;
                level = level.max(packet_peak.ok_or_else(fail)?);
            }
            report(if muted.load(Ordering::SeqCst) {
                0.0
            } else {
                level
            });
            std::thread::sleep(Duration::from_millis(50));
        }
        report(0.0);
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::peak;
    #[test]
    fn local_meter_handles_silence_full_scale_and_invalid_formats() {
        assert_eq!(peak(&[0, 0, 0, 0], 1, 16), Some(0.0));
        assert_eq!(peak(&[0, 128], 1, 16), Some(1.0));
        assert_eq!(peak(&[0, 0, 128], 1, 24), Some(1.0));
        assert_eq!(peak(&f32::NAN.to_le_bytes(), 3, 32), Some(0.0));
        assert_eq!(peak(&0.5_f32.to_le_bytes(), 3, 32), Some(0.5));
        assert_eq!(peak(&[], 1, 8), None);
    }
}
