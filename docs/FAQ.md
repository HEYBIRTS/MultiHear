# Frequently asked questions

[Türkçe](FAQ.tr.md) · [Downloads](https://github.com/HEYBIRTS/MultiHear/releases/tag/v0.1.0)

## Compatibility

| Configuration | v0.1.0 status |
| --- | --- |
| Windows 11 x64, build 26300.9974 | Physically tested with Intel Wireless Bluetooth and a wired Realtek output |
| Phone and PC audio through one output | Heard together in a controlled listening test |
| Two paired Bluetooth sources | Both phones were heard simultaneously through the same Realtek output |
| Windows 10 2004 or later and other Windows 11 builds | Intended Windows API support. Windows 10 and additional Windows 11 builds have yet to be physically validated |
| Other USB or Bluetooth playback outputs, or Bluetooth adapters | Hardware-dependent. The release does not establish broad compatibility |
| Evergreen WebView2 | Required for the desktop window. First-time bootstrapper setup on a Windows image without the runtime remains unverified |
| ARM64 packages, hands-free calls, microphone forwarding, per-source routing | Unavailable in this release |

A device needs compatible Bluetooth Classic A2DP source support. Windows owns the receiving and playback path. [Physical QA details](../QA_REPORT.md)

## Windows SmartScreen and checksums

The EXEs lack Authenticode publisher signatures. SmartScreen uses reputation signals such as the file hash and publisher certificate. An unknown reputation can trigger a download or launch warning, and Windows or organization policy may block execution. Leave Windows protection enabled. [Microsoft SmartScreen guidance](https://learn.microsoft.com/en-us/windows/apps/package-and-deploy/smartscreen-reputation)

Download only from the [official release](https://github.com/HEYBIRTS/MultiHear/releases/tag/v0.1.0). Compare the hash with the matching row in [SHA256SUMS.txt](https://github.com/HEYBIRTS/MultiHear/releases/download/v0.1.0/SHA256SUMS.txt). GitHub uses dots in the Portable and Setup filenames. The checksum manifest uses the original filenames with spaces.

```powershell
Get-FileHash -Algorithm SHA256 -LiteralPath .\MultiHear.Setup.exe
```

A matching checksum confirms the bytes match the release manifest. The Tauri update signature separately authenticates signed updater metadata and the version-bound NSIS payload. It does not provide a Windows publisher identity.

## Why is my phone missing?

Pair it in Windows, confirm Bluetooth Classic audio support, and refresh in MultiHear. An unpaired source is removed from the app as well. Select the PC as the playback target on the phone if needed.

## Does closing the app stop playback?

Closing the main window leaves the tray receiver running. To stop receiving audio and exit, open the tray menu and choose **Quit MultiHear**.

## Will the beta update itself?

New installs check the signed Beta feed. Automatic downloading and installation are separate opt-ins. The stable feed is unpublished. A real installed upgrade through GitHub awaits a newer signed beta. [Signed update design](updates.md)
