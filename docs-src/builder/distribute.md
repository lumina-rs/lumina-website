+++
title = "Distribute (cargo-ship)"
lead = "Export your crate, run host preflight checks, compile release binaries, and package native desktop installers or Web/PWA bundles without leaving Builder."
meta = ["Workspace 5 of 5", "cargo-ship", "Desktop & Web"]
+++

The **Distribute** workspace integrates [`cargo-ship`](https://github.com/lumina-rs/cargo-ship) directly as a Rust library. Instead of hand-authoring a `Ship.toml` or wiring packaging scripts per OS, Builder synthesizes a `ShipConfig` from your project metadata, runs preflight checks, compiles in release mode on a background thread, and bundles distributable artifacts.

![Lumina Builder Distribute workspace showing export path, target platforms, package formats, app identity, and pipeline preview](/assets/builder-distribute.png "Configuring release targets and previewing the cargo-ship pipeline in Distribute.")

> [!NOTE]
> Native compilation and bundling require the desktop build of Lumina Builder. In the browser version, use **File → Export** to download or inspect generated Rust files, or run `trunk build --release` locally for web deployment.

## Left pane: Export, targets, and app identity

1. **Export Crate directory:** Point to the target Cargo crate folder. Before invoking `cargo-ship`, Builder regenerates `src/ui.rs`, `src/main.rs`, and `THIRD_PARTY_NOTICES.md` (syncing missing repeater structs or untouched handler stubs into `src/app.rs` without touching your implemented handler bodies, and leaving `Cargo.toml` intact), co-locates `<crate-slug>.lumina` into the crate folder if the project hasn't been saved yet (and no file with that name exists there), and reads back the live `[[bin]]` / `[package]` name and version from `Cargo.toml` so manual edits to your manifest never cause a "binary not found" failure.
2. **Third-party notices bundled automatically:** `THIRD_PARTY_NOTICES.md` (plus any standard root `LICENSE*` / `NOTICE*` files discovered by `cargo-ship`) is bundled automatically into desktop app resources, Windows portable outputs, and Web/PWA `dist/` builds (configurable via `[assets] include-legal-notices = false` in `Ship.toml`).
3. **Target Platform & Package Formats:**
   - **macOS:** `.app` application bundle, `.dmg` disk image, optional universal binary (`arm64` + `x86_64`), and **Background app (`LSUIElement`)** toggle for menu-bar/agent apps.
   - **Linux:** `.deb`, `AppImage`, `pacman` package (with Freedesktop desktop entry category picker: `Utility`, `Development`, `Graphics`, `Office`, `AudioVideo`, `Network`, `Education`, `Game`, `Science`, `System`). *(Pure-Rust `.rpm` packages are also available via the `cargo-ship` CLI / `Ship.toml`.)*
   - **Windows:** Portable `.exe`, NSIS installer. *(WiX `.msi` packages remain available via the `cargo-ship` CLI / `Ship.toml` for enterprise deployments.)*
   - **Web / PWA:** WebAssembly + WebGPU bundle via `trunk` with optional Progressive Web App manifest metadata.
4. **App Identity & Icon Validation:** Display name, semantic version, reverse-DNS bundle identifier (defaults to `com.example.<crate-slug>`), and PNG app icon. Non-PNG icons block bundling, `AppImage` requires a square PNG icon, and icons that are non-square or below `512×512` (`1024×1024` on macOS) surface a preflight warning. Default bundle prefix, author, and signing metadata can be configured once in **Preferences → Developer**.

## Right pane: Preflight, Dry Run, Ship, and artifacts

- **Preflight checks:** Verifies installed Rust targets, required OS packaging tools, icon assets, and bundle metadata before kicking off a release build.
- **Dry Run Pipeline Preview:** Inspect every compile, bundle, sign, and package stage `cargo-ship` will execute before running it.
- **Ship / Cancel:** Runs the pipeline off the UI thread so the editor stays responsive while streaming live progress and compiler/bundler logs.
- **Outputs:** Completed installers appear in the **Artifacts** list with one-click **Copy Path** and **Reveal in File Manager**.

## Code signing & `SHIP_*` environment variables

Signing secrets, certificates, and notarization passwords are **never** written to `.lumina` project files or `Cargo.toml`. Non-secret metadata (such as your signing identity name, App Store Connect API Key ID & Issuer UUID, Apple ID email, Team ID, or Windows certificate thumbprint) can live in project settings or **Preferences → Developer**, while credentials (`.p8` key path, Apple app-specific password, `.pfx` password) come strictly from environment variables (or your OS keychain).

### macOS signing & notarization

| Environment Variable | Purpose |
|---|---|
| `SHIP_MACOS_SIGNING_IDENTITY` | Developer ID Application signing identity in Keychain (or `-` for ad-hoc signing; overrides project setting). |
| `SHIP_APPLE_API_KEY_PATH` | Path to an App Store Connect API `.p8` private key for `notarytool` submission (recommended for CI; takes precedence over Apple ID). |
| `SHIP_APPLE_API_KEY_ID` | App Store Connect API Key ID paired with `SHIP_APPLE_API_KEY_PATH`. |
| `SHIP_APPLE_API_ISSUER` | App Store Connect Issuer UUID paired with `SHIP_APPLE_API_KEY_PATH`. |
| `SHIP_APPLE_ID` | Apple ID email used for `notarytool` submission (alternative to App Store Connect API Key). |
| `SHIP_APPLE_TEAM_ID` | 10-character Apple Developer Team ID. |
| `SHIP_APPLE_PASSWORD` | App-specific password for notarization (env-only, never stored in project files). |

All `SHIP_MACOS_*` and `SHIP_APPLE_*` variables take precedence over project configuration and apply even when no `[macos]` table is present. When signing is enabled without a custom `[macos].entitlements` plist, `cargo-ship` automatically generates a default hardened-runtime entitlements plist. Partial notarization credentials (for example, setting `SHIP_APPLE_API_KEY_ID` without `SHIP_APPLE_API_KEY_PATH` and `SHIP_APPLE_API_ISSUER`) fail fast before compilation rather than silently shipping an un-notarized bundle; pass `--no-sign` on the CLI to skip signing and notarization for unsigned local builds.

### Windows Authenticode signing

| Environment Variable | Purpose |
|---|---|
| `SHIP_WINDOWS_CERTIFICATE_PATH` | Path to a `.pfx` / `.p12` code-signing certificate. |
| `SHIP_WINDOWS_CERTIFICATE_PASSWORD` | Password unlocking `SHIP_WINDOWS_CERTIFICATE_PATH` (env-only). |
| `SHIP_WINDOWS_CERTIFICATE_THUMBPRINT` | SHA-1 / SHA-256 thumbprint for a certificate in the Windows certificate store. |
| `SHIP_WINDOWS_TIMESTAMP_URL` | RFC 3161 timestamp server URL. |
| `SHIP_WINDOWS_SIGN_COMMAND` | Custom signing command override (e.g., for cloud KMS / Azure Trusted Signing). |

Example launch with macOS signing and App Store Connect API Key notarization (recommended for CI and headless releases):

```bash
export SHIP_MACOS_SIGNING_IDENTITY="Developer ID Application: Example Co (TEAMID1234)"
export SHIP_APPLE_API_KEY_PATH="/path/to/AuthKey_ABC123DEF4.p8"
export SHIP_APPLE_API_KEY_ID="ABC123DEF4"
export SHIP_APPLE_API_ISSUER="00000000-0000-0000-0000-000000000000"
cargo run --manifest-path /path/to/lumina-builder/Cargo.toml
```

Or with Apple ID notarization:

```bash
export SHIP_MACOS_SIGNING_IDENTITY="Developer ID Application: Example Co (TEAMID1234)"
export SHIP_APPLE_ID="release@example.com"
export SHIP_APPLE_TEAM_ID="TEAMID1234"
export SHIP_APPLE_PASSWORD="xxxx-xxxx-xxxx-xxxx"
cargo run --manifest-path /path/to/lumina-builder/Cargo.toml
```

### Pipeline hook variables

If your `cargo-ship` configuration defines pre/post build hooks, `cargo-ship` exports standard context variables into hook scripts:

| Variable | Stage Available | Value |
|---|---|---|
| `SHIP_PACKAGE_NAME` | Always | Package name from config. |
| `SHIP_BINARY_NAME` | Always | Compiled binary name. |
| `SHIP_VERSION` | Always | Package version string. |
| `SHIP_PLATFORM` | Always | `macos`, `windows`, `linux`, or `web`. |
| `SHIP_PROFILE` | Always | Build profile (`release` or `debug`). |
| `SHIP_TARGET_TRIPLE` | Post-compile | Rust target triple built. |
| `SHIP_BINARY_PATH` | Post-compile | Path to compiled binary. |
| `SHIP_BUNDLE_PATH` | Post-bundle | Path to bundle output (e.g. `.app` bundle on macOS, before signing and `.dmg` packaging). |
| `SHIP_PACKAGE_PATH` | Post-package | Path to final packaged artifact (e.g. `.dmg`, `.deb`, `.exe`). |

> [!TIP]
> Need only raw Rust source without compiling or bundling? Press <kbd>Cmd+Shift+E</kbd> (<kbd>Ctrl+Shift+E</kbd>) or use **File → Export** to run the standalone [Export Crate](./export-and-codegen.md) flow.
