<p align="center"><a href="https://heybirts.github.io/MultiHear/"><picture>
  <source media="(prefers-color-scheme: dark)" srcset="brand/svg/multihear-logo-dark.svg">
  <img src="brand/svg/multihear-logo-light.svg" width="390" alt="MultiHear">
</picture></a></p>

<p align="center"><strong>Multiple devices. One headset.</strong></p>
<p align="center">
  <a href="https://github.com/HEYBIRTS/MultiHear/releases/download/v0.2.0-beta.2/MultiHear.Setup.exe"><strong>Download for Windows</strong></a> ·
  <a href="https://heybirts.github.io/MultiHear/"><strong>Official website</strong></a> ·
  <a href="https://github.com/HEYBIRTS/MultiHear/releases">All releases</a> ·
  <a href="README.tr.md">Türkçe</a>
</p>

<p align="center"><a href="https://github.com/HEYBIRTS/MultiHear/releases/download/v0.2.0-beta.2/MultiHear.Setup.exe"><img src="https://img.shields.io/badge/Download%20for%20Windows-Windows%20x64-40569a?style=for-the-badge" alt="Download for Windows"></a> <a href="https://heybirts.github.io/MultiHear/"><img src="https://img.shields.io/badge/Official%20website-MultiHear-40569a?style=for-the-badge" alt="Official website"></a></p>

<p align="center">
  <a href="https://github.com/HEYBIRTS/MultiHear/releases"><img src="https://img.shields.io/github/v/release/HEYBIRTS/MultiHear?include_prereleases&filter=v%2A&sort=semver&color=40569a&labelColor=242936" alt="Published version"></a>
  <a href="https://github.com/HEYBIRTS/MultiHear/actions/workflows/windows.yml"><img src="https://github.com/HEYBIRTS/MultiHear/actions/workflows/windows.yml/badge.svg?branch=main&event=push" alt="Windows CI"></a>
  <a href="docs/FAQ.md#compatibility"><img src="https://img.shields.io/badge/Windows-x64-40569a?labelColor=242936" alt="Windows x64"></a>
  <a href="LICENSE"><img src="https://img.shields.io/badge/dynamic/json?url=https%3A%2F%2Fraw.githubusercontent.com%2FHEYBIRTS%2FMultiHear%2Fmain%2Fapps%2Fdesktop%2Fpackage.json&query=%24.license&label=license" alt="GPL-3.0-only"></a>
</p>

<p align="center">
  <a href="https://buymeacoffee.com/heybirts"><img src="https://img.shields.io/badge/Buy%20me%20a%20coffee-40569a?style=for-the-badge&logo=buymeacoffee&logoColor=ffffff" alt="Buy me a coffee"></a>
</p>

<p align="center">
  <a href="https://github.com/HEYBIRTS/MultiHear/releases"><img src="https://img.shields.io/github/downloads/HEYBIRTS/MultiHear/total?style=flat&color=40569a&labelColor=242936" alt="Downloads"></a>
  <a href="https://github.com/HEYBIRTS/MultiHear/stargazers"><img src="https://img.shields.io/github/stars/HEYBIRTS/MultiHear?style=flat&color=40569a&labelColor=242936" alt="Stars"></a>
  <a href="https://www.rust-lang.org/"><img src="https://img.shields.io/badge/Rust-native?style=flat&color=40569a&labelColor=242936" alt="Rust"></a>
  <a href="https://v2.tauri.app/"><img src="https://img.shields.io/badge/Tauri-2?style=flat&color=40569a&labelColor=242936" alt="Tauri"></a>
</p>

The downloads badge sums downloads of every attached asset across all GitHub releases. It counts asset downloads, including source archives and updater metadata.

MultiHear receives Bluetooth media from your paired phones so you can listen to it alongside PC audio through the Windows output you already use.

![MultiHear development preview with a connected Bluetooth source](website/public/media/en-dark-overview-2160.webp)

Screenshots show the [development build](docs/release-notes/0.2.0-beta.2.md). Downloads point to the public beta. [Watch the 15-second trailer](https://heybirts.github.io/MultiHear/media/multihear-trailer.mp4) · [GIF preview](docs/media/multihear-preview.gif)

## Get started

1. Download and run **MultiHear Setup.exe** from the official [v0.1.0 Windows beta](https://github.com/HEYBIRTS/MultiHear/releases/tag/v0.2.0-beta.2). A [portable EXE](https://github.com/HEYBIRTS/MultiHear/releases/download/v0.2.0-beta.2/MultiHear.Portable.exe) and a [traditional NSIS installer](https://github.com/HEYBIRTS/MultiHear/releases/download/v0.2.0-beta.2/MultiHear_0.2.0-beta.2_x64-setup.exe) are also available.
2. Pair your phone in **Windows Settings → Bluetooth & devices**. Open MultiHear and choose **Connect** next to your phone.
3. Play media on the phone and select this PC as the phone’s audio output if prompted. Play PC audio through the same Windows output.

**Windows SmartScreen:** Windows EXEs are Authenticode-unsigned. Windows may show an unknown publisher or a reputation warning. Download from the official release and compare SHA-256 before running. Managed PCs may block the program. Tauri’s updater signature authenticates update bytes. Windows Authenticode is a separate publisher signature. [Verification instructions](docs/FAQ.md#windows-smartscreen-and-checksums) · [Microsoft SmartScreen guidance](https://learn.microsoft.com/en-us/windows/apps/package-and-deploy/smartscreen-reputation)

## What you can do

Keep game audio on your PC while music plays from your phone. Hear both through one headset, connect two compatible phones to the same output, and keep listening with MultiHear in the system tray.

![MultiHear Bluetooth audio flow](docs/media/audio-flow.svg)

- Connect supported paired phones, mark trusted sources, and allow them to reconnect automatically.
- Close the window to keep listening from the Windows system tray. The default close releases WebView2. Choose **Quit MultiHear** from the tray to stop the receiver.
- Explore eight onboarding scenes, light and dark themes, and graphics options. The custom setup supports repair, reinstall, and standard or complete removal.

| First launch | Windows Setup |
| --- | --- |
| ![English welcome scene](website/public/media/intro-en-1-welcome-1920.webp) | ![MultiHear custom setup maintenance](website/public/media/setup-english-maintenance-1480.webp) |

## Liquid Glass · Light and dark

| Dark | Light |
| --- | --- |
| ![MultiHear dark](website/public/media/en-dark-overview-2160.webp) | ![MultiHear light](website/public/media/en-light-overview-2160.webp) |

[Setup animation](website/public/media/setup-motion.mp4) · [Explore all eight onboarding scenes](https://heybirts.github.io/MultiHear/#app-details)

## Compatibility and help

Windows 11 x64 was physically tested with Intel Wireless Bluetooth and wired Realtek playback. Two paired phones played simultaneously through the same output in one test. A separate test confirmed phone and PC audio together. Windows 10 2004 or later is intended, with physical validation still pending. The desktop window needs Evergreen WebView2. Calls, microphone forwarding, and independent source routing are unavailable. [FAQ and compatibility matrix](docs/FAQ.md) · [QA report](QA_REPORT.md) · [Report a problem](https://github.com/HEYBIRTS/MultiHear/issues/new/choose)

## Support MultiHear

MultiHear is free and open source. If you enjoy using it, you can support its continued development and maintenance by buying me a coffee. Support is completely optional and does not unlock exclusive features. Thank you!

[☕ Buy me a coffee](https://buymeacoffee.com/heybirts)

## Project and development

MultiHear runs a native Rust receiver, uses a protected local named pipe, and opens its Tauri/Svelte interface through WebView2. The app requires no account or cloud audio processing. New installs check the signed Beta feed automatically. Downloading and installing updates remain opt-in. A real installed GitHub upgrade awaits a newer signed beta. [Architecture](docs/windows-audio.md) · [Updates](docs/updates.md) · [Roadmap](docs/ROADMAP.md)

<details>
<summary>Build on Windows</summary>

Use Windows x64, Rust 1.100.1, Visual Studio C++ Build Tools with the Windows SDK, Node.js 22.12 or later, PowerShell 7, and Evergreen WebView2. The standalone setup uses the Windows .NET Framework compiler.

```powershell
npm ci --prefix apps/desktop
npm --prefix apps/desktop run check
cargo test --locked --workspace
npm --prefix apps/desktop run tauri -- build --target x86_64-pc-windows-msvc -- --locked
./scripts/build-setup.ps1
```

Binaries are written under `target/x86_64-pc-windows-msvc/release`. See [contributing](CONTRIBUTING.md) for the full check list.

</details>

MultiHear is **GPL-3.0-only** with a narrow GPLv3 section 7 permission for the pinned Microsoft loader. Commercial redistribution remains allowed under the applicable terms. Covered distributions must provide corresponding source. [License](LICENSE) · [Loader permission](LICENSE-EXCEPTION.md) · [Third-party notices](THIRD-PARTY-NOTICES.md) · [Security](SECURITY.md)

[Brand guidelines](brand/multihear-brand-guidelines.md)


The published v0.1.0 production update key is compatible with beta.2. If a local or older test build does not offer the update, run MultiHear.Setup.exe once over the existing installation to preserve data. The stable channel remains unpublished.
