<p align="center"><img src="apps/desktop/public/multihear.svg" width="88" alt="MultiHear icon"></p>

# MultiHear

**Multiple devices. One headset.**

Listen to Bluetooth media from your phone and PC through the same Windows headphones or speakers. MultiHear acts as a Bluetooth Classic media receiver. Windows handles playback through the current output.

[Türkçe](README.tr.md) · [Downloads](#download) · [Build](#build-on-windows) · [GPL-3.0-only](LICENSE) · [Report an issue](https://github.com/HEYBIRTS/MultiHear/issues/new/choose)

![MultiHear Overview with example phones and the Windows playback output](docs/media/overview.webp)

## Download

The Windows x64 release will provide the installers, matching source, third-party notices, and SHA-256 checksums. The NSIS updater installer uses the versioned filename shown below. The preview EXEs lack Windows Authenticode signatures. [GitHub Releases](https://github.com/HEYBIRTS/MultiHear/releases)

New v0.1.0 installs default to Beta and automatically check for newer signed beta releases. Automated download and installation are opt-in. Existing channel preferences are retained. The stable feed stays unpublished. [Signed beta feed](https://github.com/HEYBIRTS/MultiHear/releases/tag/multihear-beta)

| File | Use |
| --- | --- |
| **MultiHear Setup.exe** | Interactive setup, repair, reinstall, and uninstall |
| **MultiHear Portable.exe** | Run without installation on a PC with WebView2 Evergreen |
| **MultiHear_0.1.0_x64-setup.exe** | Traditional current-user setup and unattended deployment |

## Get started

1. Pair your phone in **Windows Settings → Bluetooth & devices**.
2. Open MultiHear and select **Connect** next to the phone.
3. Play media on the phone and select this PC as the playback destination if prompted.
4. Play PC audio through the same Windows output. You can repeat the connection steps for another paired phone.

An open connection shows as **Connected**. Use **Trust this device** and **Connect automatically** when you want a source to reconnect. Windows unpairing removes a source and its trust and auto-connect policy from MultiHear.

Close keeps the receiver in the tray. The default close releases WebView2. Enable **Keep the window ready in the tray** to retain the hidden window. Use **Quit MultiHear** from the notification area to end receiver operation. Setup’s standard uninstall keeps saved preferences. Complete removal asks for confirmation and resets the app’s profile.

| First launch | Setup and maintenance |
| --- | --- |
| ![MultiHear introduction](docs/media/onboarding.webp) | ![Standalone setup maintenance menu](docs/media/setup.webp) |
| [Onboarding animation](docs/media/onboarding-preview.mp4) | [Setup animation](docs/media/setup-preview.mp4) |

## Windows compatibility

| Area | Evidence |
| --- | --- |
| Windows 11 x64 | Physical playback, tray lifecycle, and setup tested on build 26300.9974 with Intel Wireless Bluetooth and a Realtek output |
| Bluetooth media | Phone and PC heard together. Two paired phones were also heard simultaneously through the same PC output in a separate listening test |
| Intended platforms | Windows 10 version 2004 (build 19041) or later and Windows 11 x64. ARM64 packages are unavailable |
| Requirements | Bluetooth Classic with compatible A2DP source support and Microsoft Edge WebView2 Evergreen for the interactive window |

Calls, PC microphone forwarding and independent per-source output routing are outside the supported feature set. Alternate Bluetooth adapters, additional OS builds and first-time WebView2 acquisition on a clean Windows image need further validation. See the [QA report](QA_REPORT.md).

## Architecture and privacy

The Rust receiver owns independent WinRT media connections in the interactive user session. The desktop host communicates with it through an authenticated, session-scoped named pipe. The Tauri/Svelte frontend renders local state and starts WebView2 when the window opens. Setup uses Windows Presentation Foundation around the current-user NSIS backend.

Pairing is managed by Windows. Preferences and trust stay in the Windows account. The app does not record audio. Diagnostic export omits Bluetooth addresses and device names. Configured builds use GitHub for signed update checks and downloads. See [signed updates](docs/updates.md) and the [installer guide](docs/installer.md).

## Build on Windows

Use Windows x64, Rust 1.100 or newer with `x86_64-pc-windows-msvc`, Visual Studio C++ Build Tools with the Windows SDK, Node.js 22.12 or newer, and WebView2 Evergreen. The standalone setup uses the Windows .NET Framework compiler. [Tauri prerequisites](https://v2.tauri.app/start/prerequisites/)

```powershell
npm ci --prefix apps/desktop
npm --prefix apps/desktop run check
cargo fmt --all -- --check
cargo clippy --locked --workspace --all-targets --all-features -- -D warnings
cargo test --locked --workspace
npm --prefix apps/desktop run tauri -- build --target x86_64-pc-windows-msvc -- --locked
./scripts/build-setup.ps1
```

The binaries are written below `target/x86_64-pc-windows-msvc/release`. Use `npm --prefix apps/desktop run tauri dev` for an interactive development build. The updater checks signed stable or beta metadata from the project’s GitHub Releases using the pinned public key. [Updater details](docs/updates.md)

## License

MultiHear contributors license the project under [GNU GPL version 3 only](LICENSE), without warranty. Commercial use and redistribution are permitted under GPLv3. When distributing modified builds, provide their corresponding source and honor the applicable copyleft and notice obligations. Third-party material retains its own terms. [Third-party notices](THIRD-PARTY-NOTICES.md) · [Redistribution review](docs/redistribution.md)

The [GPLv3 section 7 permission](LICENSE-EXCEPTION.md) covers the pinned Microsoft x64 static loader. MultiHear and covered modifications retain their GPLv3 copyleft and corresponding-source obligations.

[Contributing](CONTRIBUTING.md) · [Security](SECURITY.md) · [Changelog](CHANGELOG.md)
