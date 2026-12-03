# Repository interfaces

## External dependencies

- [t21dev/kitab](https://github.com/t21dev/kitab) is the upstream source. The fork uses its own [GitHub releases](https://github.com/amanfucci/kitab/releases). [Inherited update constants](crates/kitab-os/src/update.rs) still refer to the upstream GitHub release API and website.
- The app draws through [GPUI](https://github.com/zed-industries/zed) and renders documents through [MuPDF](https://mupdf.com/). [Cargo.toml](Cargo.toml) and [Cargo.lock](Cargo.lock) define dependencies. [tools/patch_gpui.py](tools/patch_gpui.py) prepares local patched GPUI and XIM crates used by the workspace.
- The [fork workflow](.github/workflows/ubuntu-release.yml) specifies its GitHub Actions dependencies, Rust and Python setup, and Ubuntu build packages. The [license](LICENSE) and [NOTICE](NOTICE) retain upstream and third-party attribution.

## Configuration and persistence

| Interface | Inputs and outputs |
| --- | --- |
| Config directory | Linux installed builds use absolute `$XDG_CONFIG_HOME/kitab` or fall back to `~/.config/kitab`. Portable builds use adjacent `data/`. Native Windows and macOS locations come from `kitab_os::data_dir()`. |
| `settings.json` | Human-editable JSON. `home_filenames` is a boolean, default false. On Linux the new directory is preferred, with legacy data-directory fallback and initial settings import. Quit before editing. |
| `keymap.json` | The shortcuts editor writes the config location and copies legacy content when appropriate. See [keymap implementation](crates/kitab-ui/src/keymap.rs). |
| `paths.json` | JSON object with optional `library`, `covers`, and `trusted_certs`. An absolute path overrides the corresponding default. Missing or null keys use the default names `library.sqlite3`, `covers`, and `trusted-certs` under the data directory. Invalid input falls back to default paths with a diagnostic. Restart to apply changes. |
| SQLite library | Schema 6 adds collection folder, sort field and direction, plus manual and folder-derived membership flags. The default is last read descending. A newer schema is rejected by older readers that cannot migrate it. See [migrator](crates/kitab-store/src/migrate.rs) and [fixtures](crates/kitab-store/tests/migrations.rs). |

## UI and storage boundaries

- [UI Library trait](crates/kitab-ui/src/library.rs) exposes collection operations, sort updates, and folder sync. [StoreLibrary](crates/kitab/src/adapters.rs) implements it with a worker owning SQLite. [Home shelf UI](crates/kitab-ui/src/shell/shelves_ui.rs) runs disk work in background tasks and refreshes the UI from results.
- New linked collections retain a canonical source path. Recursive scans skip hidden entries and symlinks and apply the eight-level and 20,000-document limits. Complete scans reconcile derived memberships. Explicit memberships and history survive source removals. **Sync all** also runs the existing watched-folder scan.
- Collection sorting supports filename, recorded name, filesystem modification time, and last recorded opening. Direction is per collection. Text sorting folds case. Missing timestamps sort last and ties use the full path.

## Build and release contracts

- Workspace version is read from `Cargo.toml`. A push of `kitab-ubuntu-v<version>` must match that version. Manual dispatch builds an artifact without publishing.
- The tag workflow runs targeted Rust tests and a version smoke check. Publication depends on successful test and build jobs and checks the downloaded artifact against its SHA-256 manifest.
- Published assets are `kitab-<version>-ubuntu22.04-x86_64`, `Kitab_<version>_amd64.deb`, `Kitab_<version>_x86_64.tar.gz`, and `SHA256SUMS.txt`. The [1.10.0 release](https://github.com/amanfucci/kitab/releases/tag/kitab-ubuntu-v1.10.0) is a verified example.
