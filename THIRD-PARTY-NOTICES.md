# Third-party notices

MultiHear project code is licensed under [GPL-3.0-only](LICENSE). The components listed below retain their own copyright and license terms. The release source archive contains the exact Rust and npm lockfiles, component archives and the setup build scripts. The [upstream source inventory](docs/licenses/upstream-sources.csv) identifies the source included for the installer, fonts and frontend dependencies whose npm archives contain generated code.

| Component | Where to find the notices and source |
| --- | --- |
| Rust and npm packages | [Dependency inventory](docs/licenses/dependency-inventory.csv) and the `cargo/` and `npm/` directories in [docs/licenses](docs/licenses/) |
| MPL-2.0 files | The exact `cssparser`, `cssparser-macros`, `dtoa-short`, `option-ext` and `selectors` source archives under `dependencies/cargo/` in the release source archive. Their MPL notices and terms stay in force. [Mozilla MPL FAQ](https://www.mozilla.org/en-US/MPL/2.0/FAQ/) |
| NSIS and Tauri NSIS utilities | [Installer notices](docs/licenses/platform/) and the exact source archives under `dependencies/upstream/`. NSIS includes separately licensed compression components and their linking permission. [NSIS license](https://nsis.sourceforge.io/License) |
| Inter | [Fontsource Inter notice](docs/inter-ofl.txt) and [native Setup Inter license](apps/setup/fonts/LICENSE.txt). The family is distributed separately under OFL-1.1. Its upstream font source is included in the release source archive. |
| WebView2 SDK loader | [Microsoft SDK license and notice](docs/licenses/platform/WebView2-SDK-1.0.3800.47/). This is separate from the Evergreen browser runtime, which Windows provides or Setup acquires from Microsoft. The release source ZIP preserves the exact linkable x64 library, SDK headers, IDL and notices. The [GPLv3 section 7 permission](LICENSE-EXCEPTION.md) applies to the exact x64 loader. The loader implementation source was not located. See the [redistribution review](docs/redistribution.md). |

The desktop updater verification tests also identify their public signature fixture from the MIT or Apache-2.0 Tauri updater. The applicable notices and exact source are included in the dependency inventory.

No proprietary Apple font, symbol, or artwork is distributed with MultiHear. The previews use the application’s own artwork and synthetic device labels.
