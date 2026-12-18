+++
title = "Core Concepts"
lead = "Four architectural ideas explain how every panel, property, and exported file in Lumina Builder fits together."
meta = ["Mental Models", "Architecture"]
+++

If you are coming from Figma, SwiftUI Previews, or web builders, four core design decisions in Lumina Builder are worth understanding up front.

## Flexbox layout, not freeform coordinates

Dragging a widget on the Builder canvas does **not** assign pixel `(x, y)` coordinates. Every screen is a real Taffy flexbox tree composed of `VStack`, `HStack`, `ZStack`, `ScrollView`, `SplitView`, `Panel`, `Toolbar`, and `StatusBar` containers.

- **Dragging modifies tree structure:** moving a widget reorders it among siblings or reparents it into another container (with automatic ancestry checks so you cannot drop a container inside its own descendant).
- **Empty containers stay visible on canvas:** in raw flexbox, an empty `VStack` or `HStack` collapses to `0×0`. Builder renders empty containers with a dashed outline, type label, and a `44×44` minimum hit box so you can select and drop children into them. That placeholder is editor-only and never exports.
- **Fine spacing comes from layout properties:** adjust `gap`, `padding`, `margin`, `width`/`height`, `flex_grow`, and alignment in the Inspector, or use `Spacer` nodes to push controls apart.

> [!IMPORTANT]
> Because layout is structural rather than pixel-pinned, your UI adapts cleanly when the user resizes the desktop window or switches between phone, tablet, and desktop artboards. For layout changes across widths (such as switching an `HStack` to a `VStack` on narrow screens), use [Responsive Breakpoints](./screens-and-layout.md#responsive-breakpoints-and-overrides).

## Real engine rendering (no separate mockup layer)

The center canvas renders your active screen using the real `lumina` GPU compositor and `lumina-ui` widgets under your project's selected **App Theme**, while Builder's own sidebars, toolbar, and inspector stay isolated in the calm **Studio** theme.

What you inspect on the canvas — typography, spring-styled controls, backdrop-blurred glass materials, and theme tokens — is produced by the same rendering path that runs in the exported app.

- **Canvas editing mode** adds selection frames, corner handles, drop-zone highlights, and empty container placeholders, and intercepts clicks for selection instead of firing widget handlers.
- **Live Preview (<kbd>Cmd+P</kbd> / <kbd>Ctrl+P</kbd>)** strips editor chrome and runs the real interactive `NavigationStack`, overlays, validation rules, toasts, and confirmation guards inside the active artboard frame.

## Signal-native separation (`ui.rs` vs. `app.rs`)

Lumina Builder separates **visual structure** from **behavioral logic** at the file boundary:

```text
my-app/
├── my-app.lumina                # Design source (co-located in crate root)
├── Cargo.toml                   # User-owned (scaffolded once)
├── index.html                   # User-owned Trunk shell (scaffolded once)
├── .gitignore                   # User-owned (/target, /dist, *.lumina.history/)
├── .lumina-export-manifest.json # Generated diff baseline for re-exports
└── src/
    ├── ui.rs                    # GENERATED — overwritten every export
    ├── main.rs                  # GENERATED — overwritten every export
    ├── app.rs                   # USER-OWNED — scaffolded once, never touched
    └── slots.rs                 # USER-OWNED — created when manifest-less custom slots exist
```

The generated code is **signal-native** rather than message-routed (MVU):

- There is no central `Message` enum and no giant `match` reducer.
- Control values (text inputs, sliders, toggles, checkboxes, tabs, selects) live on a generated `UiState` struct inside `src/ui.rs` as `lumina::Signal<T>` fields, held on `AppState::ui`.
- Named events lower to plain Rust function calls (`crate::app::save_clicked(&state)`), including value payloads where applicable.
- Structural navigation (`NavigateTo`, `NavigateBack`, `PresentOverlay`, `DismissOverlay`) lowers directly to `state.nav` and overlay stack calls — no handler boilerplate required.

For the full file contract and how `.lumina-export-manifest.json` reports handler drift on re-export, see [Exported Crate & Re-Exporting](./export-and-codegen.md).

## Single source of truth: the `.lumina` project file

Your entire design — screens, widget trees, artboards, responsive overrides, custom theme files, named materials, event reactions, keyboard shortcuts, and `cargo-ship` metadata — lives in one portable, git-friendly JSON document (`.lumina`).

Every edit, file load, and save passes through `crate::validation`:

- Numbers are checked against finite ranges (`MAX_MAGNITUDE = 16,777,216`, the exact integer boundary of `f32`).
- Tree nesting is bounded so files always stay safely under `serde_json`'s 128-level recursion limit.
- Previewed widget counts (including expanded repeaters) and placeholder table rows are bounded to `10,000` so a typo can never stall the canvas.

Because the project file is plain JSON, you can review design diffs in git, keep `.lumina.history/` snapshots ignored locally, and re-export Rust code reproducibly on any machine. See [Safety, History & Shortcuts](./project-safety.md) for undo, version history, and crash recovery details.
