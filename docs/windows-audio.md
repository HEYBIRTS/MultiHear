# Windows Bluetooth audio feasibility

## Receiver integration

Windows exposes Bluetooth A2DP sink activation through `Windows.Media.Audio.AudioPlaybackConnection` from Windows 10 version 2004 (build 19041). MultiHear uses `windows-rs` and checks the type at runtime. The Windows Bluetooth and audio stacks handle incoming media and render it using system endpoints. MultiHear does not need a capture loop, software mixer, custom driver, or PCM processing for this path. [Microsoft's remote Bluetooth audio playback guide](https://learn.microsoft.com/en-us/windows/apps/develop/media-playback/enable-remote-audio-playback)

1. Get the AQS selector from `GetDeviceSelector` and enumerate matches with `DeviceInformation`. Use the opaque Windows interface ID for identity and the display name for presentation. Pairing belongs to Windows Bluetooth settings.
2. Create a connection for the ID with `TryCreateFromId`, subscribe to `StateChanged`, then call `StartAsync` and `OpenAsync`.
3. Inspect the returned status and extended HRESULT. Report an open connection when Windows reports `Opened`. The API exposes a connection state rather than a media activity signal.
4. Hold the object for the life of the bridge. Unsubscribe and close when releasing it. For the production device manager, use the same selector with `DeviceWatcher` and handle arrival, removal, and watcher invalidation. [Receiver selector](https://learn.microsoft.com/en-us/uwp/api/windows.media.audio.audioplaybackconnection.getdeviceselector) · [Open result](https://learn.microsoft.com/en-us/uwp/api/windows.media.audio.audioplaybackconnectionopenresult) · [Connection state](https://learn.microsoft.com/en-us/uwp/api/windows.media.audio.audioplaybackconnectionstate)

## Output selection

The agent enumerates active Core Audio render endpoints and subscribes to `IMMNotificationClient` for endpoint arrival, removal, state, name, and console-default changes. It publishes the live default separately from the endpoint list. The desktop saves the preferred and optional fallback endpoint IDs locally. An available preferred endpoint takes priority over the fallback in the suggestion shown after a device change. Windows owns the actual route. [Core Audio interfaces](https://learn.microsoft.com/en-us/windows/win32/coreaudio/core-audio-interfaces)

`AudioPlaybackConnection` exposes the Bluetooth source ID and connection state. Its documented interface has no render-endpoint parameter, per-stream route handle, or WASAPI render-session identifier. Core Audio can open a stream the caller owns on a selected endpoint. The documented per-app preferences do not establish control over the Windows-owned receiver stream. MultiHear opens Windows Sound settings on request. The user chooses the system output there. Background connections continue through Windows, with no PCM capture, replay, or additional audio buffer. [AudioPlaybackConnection](https://learn.microsoft.com/en-us/uwp/api/windows.media.audio.audioplaybackconnection) · [Windows default endpoint selection](https://learn.microsoft.com/en-us/windows-hardware/drivers/audio/default-audio-endpoint-selection) · [Windows Settings URI](https://learn.microsoft.com/en-us/windows/apps/develop/launch/launch-settings)

## Hands-Free Calling feasibility

Telephone audio requires the PC to act as the HFP Hands-Free Unit and the phone to act as the Audio Gateway. SCO/eSCO carries bidirectional call audio. The common Windows Bluetooth-headset endpoints expose the opposite arrangement, with Windows as gateway for the headset. Microsoft's documented SCO bypass interfaces target audio drivers. An ordinary Core Audio capture endpoint does not provide a phone uplink. [Windows classic Bluetooth audio](https://learn.microsoft.com/en-us/windows-hardware/drivers/bluetooth/bluetooth-classic-audio) · [HFP driver interfaces](https://learn.microsoft.com/en-us/windows-hardware/drivers/audio/bluetooth-hfp-ddi-reference)

The native Rust probe on Windows build 26300.9974 found the WinRT type and one Bluetooth `PhoneLineTransportDevice`. Its routing status was `CanRouteToLocalDevice` and `IsRegistered` was false. `GetCurrentPackageFullName` returned 15700 (`APPMODEL_ERROR_NO_PACKAGE`). Microsoft requires the `phoneLineTransportManagement` package capability for access and registration, and registration is required to see that transport's phone line. The status indicates Windows transport capability. It does not establish that this unpackaged process can own a call or attach a chosen PC microphone to its uplink. [RequestAccessAsync](https://learn.microsoft.com/en-us/uwp/api/windows.applicationmodel.calls.phonelinetransportdevice.requestaccessasync) · [RegisterApp](https://learn.microsoft.com/en-us/uwp/api/windows.applicationmodel.calls.phonelinetransportdevice.registerapp) · [Package capabilities](https://learn.microsoft.com/en-us/windows/apps/package-and-deploy/app-capability-declarations)

The probe only reads transport metadata. It requested no permissions, registered no app, placed no call, and opened no microphone stream. Hands-Free Calling and its output, microphone, mute, gain, ducking and recovery controls remain unavailable in v0.1.0. A future feasibility pass would require owner approval for an appropriately authorized package and a real two-party call with independently confirmed microphone uplink and call audio.

### Media recovery after calls

Hands-free calling and microphone forwarding remain unsupported. In a field test, selecting the PC on the phone during a call did not establish working call output or microphone forwarding. After the call, playback recovered when the phone switched to its own speaker and then back to the PC. Reopening the receiver alone did not restore audio. An open receiver connection and the presence of an A2DP endpoint do not independently establish an audible route.

## Validation on real hardware

- Run `multihear probe` to check API discovery and output lookup. The current x64 development Windows host (build 26300) returned one compatible A2DP source and a default render endpoint from the unpackaged CLI. The connection probe received an asynchronous `Opened` state from the paired device after `OpenAsync` returned success and released it cleanly. This test did not include audio playback.
- Run `multihear connect`, select a paired source, then start media on the source and PC. Listen for both streams. Record the Windows connection state and what actually played.
- Repeat with wired/USB and Bluetooth output, two phone or tablet sources on the same adapter, and the intended Windows 10 and 11 builds. Check adapter restart, sleep/resume, and leaving Bluetooth range after reconnect support lands.
- Measure latency and long-session reliability after a successful listening test. Concurrent source streams and Bluetooth input plus Bluetooth output depend on Windows, the adapter/driver, and the endpoints. Microsoft documents managing several connection objects. That sample does not establish simultaneous playback on a specific adapter.

## Background architecture

The per-user agent owns audio in the signed-in user's interactive session. The desktop starts it as a separate process with the same executable in `--agent` mode, before WebView2 or the tray initialize. IPC uses a local named pipe with a protected current-user DACL, local-client enforcement, a session check, and server identity verification. The first pipe instance prevents duplicate agents for the same user/session. The desktop long-polls snapshots and receives updates as the device manager publishes revisions. [Named pipe access](https://learn.microsoft.com/en-us/windows/win32/ipc/named-pipe-security-and-access-rights)

Windows services run in Session 0. MultiHear's tested connection and default render endpoint belong to the interactive user session. A Session 0 service would still need a per-session process to own the receiver and would add an elevated control plane without solving this use case. Launch at sign-in is available through the current user's startup entry. [Interactive services](https://learn.microsoft.com/en-us/windows/win32/services/interactive-services)

An endpoint peak meter can confirm an aggregate signal without reading or storing PCM, but it cannot attribute portions of that mix to the phone and the PC. A connection's `Opened` status also does not confirm playback. The listening test remains the basis for the pass result on this hardware. [Windows endpoint peak meters](https://learn.microsoft.com/en-us/windows/win32/coreaudio/peak-meters)
