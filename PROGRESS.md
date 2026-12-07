# MultiHear v0.1.0 progress

## GitHub publication package

Adopted the approved GPLv3 section 7 WebView2 permission, configured HEYBIRTS/MultiHear and its pinned public key, and verified the locally signed stable artifacts. The isolated beta fixture exercised strict verification and the native Windows installer handoff. Hosted release validation is pending manual publication. [QA report](QA_REPORT.md#heybirtsmultihear-publication-verification)

- Implemented the native Bluetooth media receiver, authenticated local IPC, and independent connection lifetimes.
- Verified physical phone and PC playback and simultaneous media from two paired phones.
- Added source and trust reconciliation against Windows pairing, a native tray lifecycle, limited-resource startup, and localized onboarding.
- Grouped window retention with startup preferences on the tray onboarding page and verified it in native Windows tests.
- Built the standalone setup frontend over NSIS with maintenance and explicit data removal.
- Applied GPL-3.0-only, prepared local release candidates, and assembled exact dependency archives with notices. The [redistribution review](docs/redistribution.md) records the scope of the adopted GPLv3 section 7 permission for the pinned WebView2 loader.
