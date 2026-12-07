# Contributing to MultiHear

Open an issue for reproducible problems or to discuss a behavior change. [Issue templates](https://github.com/HEYBIRTS/MultiHear/issues/new/choose). Keep changes focused, preserve native receiver cancellation and the authenticated local IPC boundary, and exercise the affected Windows lifecycle paths.

Build on Windows x64 using the toolchain in [README.md](README.md). Before opening a pull request, run Cargo formatting, Clippy, workspace tests, and the frontend check. Changes to the installer should also build the NSIS and standalone setup files and use an isolated test profile.

Use English or Turkish. Describe the Windows build, playback device type, expected behavior and results. Replace personal device names and omit pairing IDs, audio, logs with private data, or signing secrets.

By submitting MultiHear-authored material, you agree to license it under [GPL-3.0-only](LICENSE) with the [WebView2 loader permission](LICENSE-EXCEPTION.md) and confirm you have authority to grant those terms. Clearly identify the source, version and license of any proposed third-party material. Independent third-party material retains its own terms.


## Website and documentation

Use Node.js 22.12 or newer. Run `npm ci --prefix website`, `npm --prefix website run check`, `npm --prefix website run format:check`, and `npm --prefix website run build`. Preview both languages, reduced motion, and desktop and mobile layouts. Keep English and Turkish content in sync and sanitize screenshot device names.

## Türkçe

Hataları ve özellik önerilerini ilgili [şablonla](https://github.com/HEYBIRTS/MultiHear/issues/new/choose) bildirin. İngilizce veya Türkçe yazabilirsiniz. Windows sürümünü, kurulum türünü ve yeniden üretme adımlarını belirtin. Kişisel cihaz adlarını ve Bluetooth kimliklerini paylaşmayın. Güvenlik sorunları için [özel bildirim kanalını](https://github.com/HEYBIRTS/MultiHear/security/advisories/new) kullanın.

Site değişikliklerinde yukarıdaki frontend kontrollerini çalıştırın. Her iki dili, hareketi azaltma tercihini ve mobil görünümü inceleyin. Uygulama katkılarında GPLv3 ve [WebView2 ek izni](LICENSE-EXCEPTION.md) geçerlidir.
