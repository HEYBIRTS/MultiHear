# Software updates

[Türkçe](updates.tr.md)

The Windows desktop host fetches a detached signature and a bounded JSON manifest from GitHub Releases. It verifies the exact UTF-8 bytes before parsing, restricts redirects to GitHub release hosts, and uses the configured channel and installed SemVer to choose a candidate. The official Tauri updater restores only the authenticated metadata, verifies the installer against the pinned public key and signed version, and hands installation to NSIS. Remote notes display as plain text.

Checks run shortly after startup and at most once per 24 hours after a successful automatic check for that channel. A manual check can retry sooner. Download and installation opt-ins are off by default. Downloads can be cancelled before verification finishes. Installation requires an idle Bluetooth receiver; active sessions, in-flight operations, and pending retries defer it. After NSIS relaunches MultiHear, the existing startup policy selects eligible trusted sources. The app stores preferences and trust outside the installation directory.

## Production configuration

MultiHear embeds the public verification key in `apps/desktop/src-tauri/updater.pub` and reads the repository URL from its Cargo package metadata. The signed release script requires the GitHub variable `MULTIHEAR_UPDATE_PUBKEY` to match the embedded public key. The private key and its password belong only in secure maintainer storage and the protected Actions environment. Tauri updater signatures verify the update bytes and their version. Windows Authenticode identifies the publisher separately. [Tauri updater](https://v2.tauri.app/plugin/updater/) · [Windows signing](windows-signing.md)

| Channel | Signed manifest | Detached signature |
| --- | --- | --- |
| Stable | [latest.json](https://github.com/HEYBIRTS/MultiHear/releases/download/multihear-stable/latest.json) | [latest.json.sig](https://github.com/HEYBIRTS/MultiHear/releases/download/multihear-stable/latest.json.sig) |
| Beta | [latest.json](https://github.com/HEYBIRTS/MultiHear/releases/download/multihear-beta/latest.json) | [latest.json.sig](https://github.com/HEYBIRTS/MultiHear/releases/download/multihear-beta/latest.json.sig) |

The first public GitHub release is v0.1.0 Beta. Its signed build seeds Beta for fresh or missing channel preferences, with automatic checks on. Saved channel choices and download or install consent are preserved. The stable feed stays unpublished until an approved stable release. Each manifest points to the exact versioned installer asset. Beta may point to a GitHub pre-release such as `v0.1.1-beta.1`. Stable rejects SemVer pre-release builds. Either channel requires a strictly newer version. GitHub's “Latest” and “Pre-release” badges do not control either channel.

1. Create a protected `release-signing` environment. Configure the public key as `MULTIHEAR_UPDATE_PUBKEY`. Add `TAURI_SIGNING_PRIVATE_KEY` and `TAURI_SIGNING_PRIVATE_KEY_PASSWORD` as secrets. Restrict the environment to release branches and authorized maintainers. Keep a secure backup of both private values. [Repository environments](https://github.com/HEYBIRTS/MultiHear/settings/environments)
2. Align the Rust, frontend, Tauri, and release-notes versions. Run **Prepare signed Windows release** for the appropriate channel. The workflow prepares an Actions artifact. It has read-only repository permissions and creates no release. [Actions](https://github.com/HEYBIRTS/MultiHear/actions)
3. Publish the signed NSIS EXE using its exact filename, such as `MultiHear_0.1.0_x64-setup.exe`, and its signature on the versioned release. Give the corresponding source and notices equivalent download access. Verify the versioned URL before updating the channel.
4. Publish only the matching `latest.json` and `latest.json.sig` under `multihear-stable` or `multihear-beta`. If repository-wide release immutability prevents later changes to those channel assets, resolve that policy before promoting a channel. During a metadata/signature mismatch clients reject the update and can retry.
5. Validate the hosted update from a previous configured build on an isolated Windows installation. Verify application restart, settings and trust retention, audio deferral, and rejection of modified or older artifacts.

The local signing fixture uses a disposable key and remains outside the release package. Pinning a new production key requires a plan for users whose installed builds still trust the previous key. [GitHub releases](https://github.com/HEYBIRTS/MultiHear/releases)

## 0.2.0-beta.2

[Installed and portable updates, recovery and limitations / Kurulu ve taşınabilir sürümlerin güncellenmesi, kurtarma ve sınırlamalar](release-notes/0.2.0-beta.2.md)

A version tag on a main-line commit triggers checks and a signed Windows build. The job prepares a draft only. Attach corresponding source and notices, verify checksums, and approve publication before changing either live channel. Manual runs produce artifacts only.

After publication, run these commands from the repository root. Check the selected version and commit the refreshed download links together with the website snapshot.

```sh
node website/scripts/release.mjs
node scripts/sync-download-links.mjs
```
