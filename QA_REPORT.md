# MultiHear v0.1.0 QA

## Public v0.1.0 beta candidate

The public packages were rebuilt with the Beta default and the existing pinned production key. The matching release-profile configuration test confirmed that users with no saved preference use Beta and automatic checks, while existing channel and check preferences are preserved. The custom setup embeds the exact NSIS fallback and portable cleanup program, GPLv3 text, and adopted Section 7 notice. All EXEs are Authenticode-unsigned. The stable channel remains unpublished. A newer installed application upgrade via GitHub is not yet verified.

Herkese açık beta paketleri mevcut üretim doğrulama anahtarıyla yeniden derlendi. Yeni profiller Beta kanalını kullanır ve otomatik denetim açıktır. Kayıtlı kanal ve denetim tercihleri korunur. Windows Authenticode imzası bulunmaz. Kararlı kanal yayımlanmaz. GitHub üzerinden daha yeni bir sürümün uygulamaya kurulması henüz doğrulanmadı.

## HEYBIRTS/MultiHear publication verification

- The confirmed MultiHear copyright authority approved the narrow GPLv3 section 7 permission. The project license, loader permission, and bundled Microsoft SDK notices were packaged separately. The Windows source and installer candidates were rebuilt with the production public key and exact GitHub repository URL.
- Verified a production-signed stable manifest and the exact version-bound NSIS payload against the pinned public key. The public key file SHA-256 is `93ca08c5ac58ab14910d3f1a1d728789187fb63b880d2f87e3cba9d2a29659ec`. Windows Authenticode is separate and was not applied.
- In an isolated local Tauri test build, an ephemeral key signed beta metadata and a harmless NSIS fixture. A v0.1.0 test client accepted v0.1.1-beta.1 on beta and rejected it on stable. Signature checks rejected changed metadata, a changed installer, and a substituted version. Tauri's Windows handoff ran the fixture and wrote its version marker. The fixture did not install MultiHear or exercise live GitHub delivery.
- A real update from hosted GitHub Releases still awaits a public newer version, channel assets, and an isolated installed client. The production build did not repeat physical audio or tray acceptance tests.

## Verified on Windows

- Windows 11 x64 build 26300.9974, Intel Wireless Bluetooth, and Realtek wired playback. A listening test confirmed phone and PC audio together. A separate listening test confirmed two paired phones audible at the same time through the same PC output.
- After Windows unpaired a previously configured phone, the rebuilt receiver omitted it at startup and after refresh and restart. Regression fixtures checked policy retirement, temporary source loss and independence of another connection.
- Native tray startup avoided WebView2. Closing the window kept the receiver alive, reopening reused that receiver, and explicit Quit released the app, receiver, and IPC. Native onboarding covered English and Turkish, reduced motion, and hide/minimize suspension.
- An isolated Windows installation exercised standalone setup, same-version reinstall, repair, upgrade from the archived payload with an older version marker, and rejection of downgrade actions. Standard uninstall preserved saved state. Explicit complete removal reset onboarding. Locked data and redirected folders were rejected. The fallback installer also passed unattended cleanup.

## Receiver idle measurement

In one 24.01-second Windows idle sample, the native receiver used 19.49 MiB working set and 4.55 MiB private memory. The tray host measured 15.19 MiB working set. No app-owned WebView2 process was running. This is a specific QA observation for the measured processes.

Tek bir 24,01 saniyelik Windows boşta testinde yerel alıcının çalışma kümesi 19,49 MiB ve özel belleği 4,55 MiB ölçüldü. Tepsi işleminin çalışma kümesi 15,19 MiB idi. Uygulamaya ait bir WebView2 işlemi çalışmıyordu. Bu değerler yalnızca ölçülen işlemlere ve test koşullarına aittir.

## Publication validation

The follow-up Windows run verified the two close modes, startup-to-tray, tray Show and full Quit on the rebuilt app, and recorded the approved installed-instance restart. Eight onboarding scenes were checked in both languages. The current release candidates include the tray-page preference grouping from that accepted build. These are retained results.

The clean publication source was checked separately and used for rebuilding the Windows release candidates. Cargo formatting, Clippy, 19 workspace tests, frontend localization and type checks, and both installer builds passed. The publication assets carry a matching SHA-256 manifest. The custom installer embeds the identical NSIS fallback and byte-identical GNU license. The built frontend includes the license text. Packaging inspected executable versions and Authenticode status, and source and notice ZIP integrity.

## Open validation

A Windows image without Evergreen WebView2, additional adapters and outputs, actual sign-in, hands-free calling, and a real signed GitHub upgrade remain unverified. The Windows executables do not carry Authenticode signatures. The NSIS updater installer and channel metadata carry Tauri signatures. See the [redistribution review](docs/redistribution.md) for the adopted loader permission and its scope.


## Website support and presentation — 8 December 2026

GitHub's Markdown API rendered both README files. Local image paths resolve. Edge checked English desktop dark and Turkish mobile light layouts. Axe WCAG A/AA checks reported zero violations in both sampled views. Reduced motion disables coffee animation. Offscreen and hidden-document handling suspends its decorative motion. The existing theme harness passed all 16 cold/warm preference cases, including one correctly themed hero request before hydration. Website formatting, Svelte checks and production prerendering passed. Buy Me a Coffee returned HTTP 200. Screenshot device names are examples. The support link uses ordinary navigation.

Social preview configuration is still manual. The existing original English and Turkish cards are retained.
