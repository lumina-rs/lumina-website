+++
title = "Exported Crate & Re-Exporting"
lead = "Understand every file Builder writes to your Cargo crate, how UiState and AppState connect, and how .lumina-export-manifest.json keeps round-trip re-exports safe."
meta = ["Codegen Reference", "Round-Trip Safety"]
+++

Lumina Builder exports a standard, standalone Cargo crate with zero proprietary runtime dependency — just `lumina-engine` and `lumina-ui`.

## Exported crate layout

Press <kbd>Cmd+Shift+E</kbd> (<kbd>Ctrl+Shift+E</kbd>) (or choose **File → Export**) to generate or update a crate directory:

```text
my-app/
├── my-app.lumina                # Design source — saved here on first export of an unsaved project
├── Cargo.toml                   # User-owned — scaffolded once
├── index.html                   # User-owned — Trunk web shell, scaffolded once
├── .gitignore                   # User-owned — scaffolded once (/target, /dist, *.lumina.history/)
├── .lumina-export-manifest.json # Generated — structural baseline for re-export diffs
├── THIRD_PARTY_NOTICES.md       # GENERATED — Inter SIL OFL 1.1 + exported icon attribution notices
├── assets/                      # Copied project image/SVG assets
├── locales/                     # USER-OWNED — Fluent .ftl bundles (when Fluent localization is enabled)
└── src/
    ├── ui.rs                    # GENERATED — overwritten on every export
    ├── main.rs                  # GENERATED — overwritten on every export
    ├── theme.toml               # GENERATED — written when using a custom theme (.toml/.json)
    ├── theme_dark.toml          # GENERATED — dark custom theme in Adaptive mode (if customized)
    ├── theme_hc.toml            # GENERATED — Custom High Contrast theme (+ theme_hc_dark.toml if Adaptive)
    ├── app.rs                   # USER-OWNED — scaffolded once, never overwritten on standalone Export
    └── slots.rs                 # USER-OWNED — scaffolded once when custom slots exist
```

### Where your `.lumina` file lives & reopening in Builder

Codegen is one-way (`.lumina` → Rust) — Builder cannot reconstruct a visual project from Rust source alone. Keeping your `.lumina` file inside the exported crate root puts both design and implementation in one portable git repository:

- **Unsaved projects (including Taskflow):** The Export modal defaults **Save `<crate-slug>.lumina` in crate folder** to on, writing `<crate-slug>.lumina` alongside `Cargo.toml` with `export.directory = "."`. Exported crates also include `*.lumina.history/` in `.gitignore` so local version-history snapshots stay untracked.
- **Already-saved projects:** Builder never moves or duplicates an existing `.lumina` file. It remembers `export.directory` as `"."` when co-located with the `.lumina` file, as a relative path when underneath the `.lumina` file's parent folder, or as an absolute path otherwise.
- **Reopening later:** Use **File → Open…** on the `.lumina` file, **File → Open Folder…** on the exported crate directory (auto-opens a single `.lumina` file or lets you pick if several exist), or pass the file or crate folder path on the command line (`lumina-builder ./my-app`).

### What each file owns

| File | Ownership | Contents |
|---|---|---|
| `<crate>.lumina` | **Design source** | Portable JSON project file holding screens, themes, materials, reactions, and `export.directory`. |
| `src/ui.rs` | **Regenerated** | `enum Screen`, `struct UiState` (control signals, node-state enums, and optional secondary window tracking signals), custom `TOKEN_*` constants, `view(&AppState)` (or `view(&AppState, &AppContext)` when multi-window screens are present, with optional shared App Shell wrapping `NavigationStack`), per-screen builder functions with automatic `component(...)` granular rebuild isolation, 3D perspective modifiers (`.perspective(...)`, `.preserve_3d()`, `.rotation_3d(...)`, `.translate_z(...)`, `.backface_hidden()`), `transition_for`, navigation/overlay/window wiring, toast/guard wiring. |
| `src/main.rs` | **Regenerated** | `lumina_ui::app(...)` runner, window title/size, optional `.close_policy(...)` and `.with_window(...)` secondary launch windows, optional `.direction(...)`, `.locale(...)` / `.system_locale()`, `.catalog(build_catalog())`, and `.transparent(true)`, initial `ThemeContext` installation (including Adaptive and High Contrast themes), app keyboard shortcuts, `Escape → Back`, and `.on_setup(...)` delegation to `crate::app::on_setup(&state, ctx)`. |
| `THIRD_PARTY_NOTICES.md` | **Regenerated** | Third-party attribution notices for the bundled Inter font family (SIL Open Font License 1.1) plus Feather MIT / Lucide ISC and Google Material Icons Apache-2.0 notices whenever bundled icons are exported. |
| `locales/*.ftl` | **Yours** | Starter Project Fluent translation bundles (when Fluent localization or `"i18n:<key>"` bindings are enabled). Scaffolded once and preserved on re-export so translator edits are never overwritten. |
| `src/app.rs` | **Yours** | `struct AppState` (holds `nav`, `ui: UiState`, signal-native repeater collections `Signal<Vec<Item>>`, and any domain signals you add), `AppState::new()`, `pub fn on_setup(&AppState, &mut SetupContext)` for startup/GPU initialization, and one `pub fn` handler per named event. |
| `src/slots.rs` | **Yours** | Custom view functions for manifest-less [Custom Widget Slots](./custom-widgets.md#manifest-less-slots-src-slots-rs). |
| `Cargo.toml` | **Yours** | Standard Cargo manifest with lean `default-features = false` project-scoped `lumina-ui` features, opt-in `[features]` (`devtools`, `trace-capture`, `trace-viewer`) for Live Connect / Trace Scope, and a size-optimized `[profile.release]` (`opt-level = "z"`, fat LTO, `codegen-units = 1`, `panic = "abort"`, stripped). |

## How `UiState` and `AppState` work together

Interactive inputs you design in Builder (`TextInput`, `TextArea`, `NumberInput`, `DatePicker`, `Calendar`, `Slider`, `Toggle`, `Checkbox`, `Select`, `Combobox`, `Tabs`, `RadioGroup`, `SegmentedControl`) and [Node States](./repeaters-and-states.md#node-states) automatically get reactive state handles (`Signal<T>`, `TextFieldState`, `NumberInputState`, `DatePickerState`, `CalendarState`, `ComboboxState`, `MultiComboboxState`) on `UiState` inside `src/ui.rs`.

`AppState` holds `pub ui: crate::ui::UiState`, so your handlers in `src/app.rs` read or mutate designed controls directly without wiring manual plumbing:

```rust
use lumina::Signal;
use lumina_ui::{NavPath, SetupContext};

use crate::ui::{Screen, UiState};

#[derive(Clone)]
pub struct AppState {
    pub nav: NavPath<Screen>,
    pub ui: UiState,
    pub status: Signal<String>,
}

pub fn on_setup(_state: &AppState, _ctx: &mut SetupContext) {
    // Runs once when the window and GPU device are ready, before the first frame.
    // Register foreign textures (`ctx.register_foreign_texture`), attach
    // `ctx.on_pre_render(...)`, or load custom fonts without editing `main.rs`.
}

pub fn save_clicked(state: &AppState) {
    let filename = state.ui.filename.get();
    state.status.set(format!("Saved {filename}"));
    state.nav.push(Screen::Confirmation);
}
```

> [!TIP]
> Give important input widgets explicit **Names** in the Inspector (for example, `filename` or `search_query`). Builder derives `UiState` field names from widget names first, making `state.ui.filename` far clearer than auto-numbered names.

## Safe re-exporting & drift reporting

Whenever you export into an existing crate directory, Builder:

1. Overwrites `src/ui.rs` and `src/main.rs` (plus custom theme file and updated assets).
2. Preserves `src/app.rs`, `src/slots.rs`, `Cargo.toml`, `index.html`, and `.gitignore` (automatically enabling any newly required `lumina-ui` feature such as `serde`, `svg`, `raster-images`, `overlays`, or `toast` in place if your design adds one, without touching user comments or edits).
3. Compares the new export against the previous `.lumina-export-manifest.json` and prints a clear **re-export diff report** listing:
   - **New named events** — exact `pub fn <handler>(&AppState, ...)` signature to add to `src/app.rs`.
   - **Removed events** — handlers in `src/app.rs` that are now unused.
   - **Changed start screen** — reminds you if `AppState::new()` still seeds the old initial screen.
   - **Added / removed / modified Node States** — enum names, `UiState` fields, and variant changes.
   - **Added / removed custom Slots** — functions to add or retire in `src/slots.rs`.
   - **Orphaned reactions** — project-level toasts or guards whose trigger event no longer exists.

Standalone **File → Export** never patches or parses your `src/app.rs`, so it can never alter comments, formatting, async tasks, or custom types you wrote by hand. (When shipping from the [Distribute](./distribute.md) workspace, Builder optionally inserts missing repeater structs or untouched handler stubs via `sync_app_rs_scaffolding` while leaving every implemented handler body untouched.)

## Pre-export validation & Design Lint gate

Before writing files, Builder runs structural checks and surfaces any blockers in the Export modal:

- Broken `NavigateTo` or `PresentOverlay` screen references.
- Duplicate or invalid Rust identifier collisions.
- Orphaned toast reactions or confirmation guards.
- Document invariant checks (`crate::validation`).

Active [Design Lint](./screens-and-layout.md#design-lint) findings also appear in the Export modal with a direct **Open Design Lint** shortcut:

- **`Error`-severity findings block export** (for example, unreadable `< 3.0:1` contrast or duplicate shortcuts) until you fix or explicitly suppress them — the Export button stays disabled and up to two blocking errors preview inline.
- **`Warning` and `Info` findings are non-blocking** — they display in a compact summary bar so you can inspect them or export immediately, and the summary is recorded in `.lumina-export-manifest.json`.

Any widget metadata configured in the Inspector's **Accessibility** section exports directly as standard `lumina` `View` modifiers (`.role(...)`, `.label(...)`, `.a11y_description(...)`, `.a11y_hidden(true)`, `.focusable(true)`). Raster `NodeStyle::texture_mask` overrides emit `.texture_mask_image(ASSET_IMG_...)` or `.texture_mask_image_config(ASSET_IMG_..., TextureMaskConfig::default()...)` with deduplicated `include_bytes!` assets, animated `Image` overrides emit `.playing(...)` / `.loop_mode(LoopMode::...)`, and `Cargo.toml` enables lean `"raster-images"` automatically for PNG, JPEG, WebP, and GIF assets without pulling `"raster-images-extra"`. Design token bindings emit `theme.colors().*`, `Space::*`, `Radius::*`, `theme.shadow_preset(ShadowLevel::*)`, `TextTier::*`, and `TOKEN_*` constants — see [Design Tokens & Reactive Theming](./design-tokens.md#how-tokens-export-to-rust). For automated CI checks, run `lumina-builder audit <project.lumina>` — see [Accessibility & Auditing](./accessibility.md#headless-ci-auditing-lumina-builder-audit).

## Testing your exported crate

Because Builder exports a standard `lumina-ui` crate, you can test your exported screens, validation rules, overlays, and `src/app.rs` handlers directly in `cargo test` on CPU — with zero GPU or display server required. Add `test-harness` under `[dev-dependencies]` in your exported `Cargo.toml` (safe across re-exports, since Builder preserves your `Cargo.toml` and `tests/` directory):

```toml
[dev-dependencies]
lumina-ui = { version = "0.4", features = ["test-harness"] }
```

Then drive your exported UI through real layout, hit-testing, AccessKit queries, keyboard/IME input, and motion continuity checks with `lumina_ui::testing::TestHarness`. See the [Testing Guide](/docs/testing.html) for full examples, occlusion checks, and headless CI setup.

## Graduating to hand-written Rust

Every line in `src/ui.rs` is formatted with `rustfmt`-clean, idiomatic `lumina-ui` Rust — no macros, no hidden DSL, and no binary runtime assets. If a screen eventually outgrows visual editing, you can stop re-exporting and maintain the crate directly as a normal Rust project with zero lock-in.

## Vector PDF prototype decks (`File → Export Vector PDF…` & CLI)

Share static design reviews or archive screen decks without screenshots or a GPU using **File → Export Vector PDF…** (`⌥⌘E` on macOS, `Ctrl+Alt+E` on Linux/Windows):

- **Scope:** Export **All Screens** as a multi-page vector PDF 1.7 deck or **Current Screen** only.
- **Page sizing:** Choose **Artboard Size (1:1)** for exact slide dimensions, or **US Letter** / **A4** (portrait or **Landscape**) with Fit-to-Page scaling.
- **Headers & appearance:** Optionally add a vector screen-title header & page-number footer, and toggle **Light** vs **Dark** appearance on adaptive themes.
- **Desktop & Browser:** Saves via the native file dialog on desktop and triggers an instant browser PDF download in the WebAssembly web app — preserving exact vector paths, linear/radial gradients, inline images/SVGs, variable font glyph outlines, and searchable text.

For headless CI or automated design-review pipelines, run the zero-GPU CLI subcommand:

```bash
lumina-builder export-pdf path/to/app.lumina \
  --output target/prototype-deck.pdf \
  --page letter \
  --landscape \
  --headers
```

Pass `--screen <name>` to export a single screen, `--page auto` *(default)* for 1:1 artboard sizing, or `--dark` for the Dark theme pole.
