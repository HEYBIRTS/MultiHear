# Windows setup and maintenance

**MultiHear Setup.exe** is a standalone Windows x64 setup frontend. It uses Windows Presentation Foundation on .NET Framework 4.8, which is included with Windows 10 version 2004 and later and Windows 11. The frontend itself opens before WebView2 exists. The embedded current-user NSIS package installs the Evergreen runtime when Windows needs it. Keep the separately built **MultiHear_0.1.0_x64-setup.exe** for unattended deployment and as a fallback. [Windows .NET Framework requirements](https://learn.microsoft.com/en-us/dotnet/framework/get-started/system-requirements)

For a new installation, choose a folder, whether to add desktop and Start menu shortcuts, and whether MultiHear should start in the tray at Windows sign-in. Setup then runs the embedded backend and checks the installed files, version and registration before offering **Launch MultiHear**.

For an existing installation, Setup shows the installed and bundled versions. An older version can be updated. The same version can be reinstalled or repaired, including when the installed executable is missing or damaged. The two actions use the same file-replacement backend. Both preserve application preferences and trusted devices. A newer installed version can be removed with this Setup. Update and Repair are available from the matching or newer installer.

## Removal options

- **Keep my settings** stops the installed receiver, removes the installed files and shortcuts, and removes the corresponding sign-in registration. Reinstallation uses the saved settings and introduction state.
- **Remove app and data** asks for confirmation before clearing the account’s MultiHear preferences, trusted devices, diagnostics, introduction and update histories, app-specific WebView2 data, and recognized temporary updater payloads. Reinstallation then opens the introduction. The original Windows Bluetooth pairings, audio drivers, shared Evergreen runtime, and portable executables stay in place. Portable copies using the account’s default MultiHear profile share that data. Close a running portable copy before performing complete removal. Custom profile overrides outside the regular app data folders remain in their respective locations.

The installed NSIS uninstaller’s **Delete app data** checkbox and the unattended `/S /DELETEAPPDATA` call the same guarded cleanup routine. The routine rejects redirected app-data folders and reports locked files as failures. If the package is gone and data remains, start **MultiHear Setup.exe** and choose **Remove saved MultiHear data** after releasing the lock. Setup’s final page describes whether the account’s preferences were retained or removed.

Setup can be cancelled before the backend starts. While the backend is writing or removing files, the window shows the real phase and an indeterminate indicator. The close action returns when the operation finishes. With Windows reduced motion or high contrast enabled, the phase remains readable without the decorative animation.

## Package locally

Build the existing x64 NSIS package, then embed it in the standalone frontend.

```powershell
npm --prefix apps/desktop run tauri -- build --target x86_64-pc-windows-msvc -- --locked
./scripts/build-setup.ps1
```

The Windows .NET Framework compiler builds the wrapper with embedded Inter Regular and SemiBold from the upstream 4.1 release. The font license is in `apps/setup/fonts/LICENSE.txt` and included in the setup resources. The signed-release workflow embeds the same NSIS package it passes to the updater manifest. Sign the standalone wrapper separately if Authenticode is approved. [Inter 4.1 and license](https://github.com/rsms/inter/releases/tag/v4.1) · [Updater packaging](updates.md)

## 0.2.0-beta.2

[Installed and portable updates, recovery and limitations / Kurulu ve taşınabilir sürümlerin güncellenmesi, kurtarma ve sınırlamalar](release-notes/0.2.0-beta.2.md)
