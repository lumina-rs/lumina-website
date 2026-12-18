+++
title = "Live Connect (Runtime Inspector)"
lead = "Attach Lumina Builder to any running lumina-ui application over WebSocket to inspect its live widget tree, scaled layout wireframe, computed box model, and accessibility state — and live-edit styles or copy Rust snippets with bidirectional F12 picking."
meta = ["Desktop Only", "lumina-devtools", "Live Editing"]
+++

**Live Connect** turns Lumina Builder into a runtime inspector for any running `lumina-ui` desktop application. Instead of guessing how a dynamically populated repeater, responsive layout, or runtime state looks under the hood, you can connect Builder directly to the running process over a local WebSocket and explore its real `ViewTree` in real time.

> [!NOTE]
> Live Connect is available in the **desktop build** of Lumina Builder. Your open `.lumina` project is never modified when you connect — Live Connect runs in its own 3-pane workspace alongside the five design workspaces.

## 1. Run your app with `devtools` enabled

Live Connect communicates over the WebSocket server bundled with `lumina-ui`'s `devtools` feature (`lumina-devtools`). Start your exported crate (or any `lumina-ui` binary) with `--features devtools`:

```bash
cargo run --features devtools
```

By default the devtools server listens on `ws://127.0.0.1:9229`. If you are running multiple Lumina apps at the same time — or running Lumina Builder itself with devtools enabled — assign a dedicated port with the `LUMINA_DEVTOOLS_PORT` environment variable or `AppBuilder::devtools_port`:

```bash
LUMINA_DEVTOOLS_PORT=9230 cargo run --features devtools
```

```rust
lumina_ui::app("My App")
    .devtools_port(9230)
    .build(move |cx| view(cx))
    .run()?;
```

Port precedence is explicit: `.devtools_port(port)` takes priority, followed by `LUMINA_DEVTOOLS_PORT`, falling back to `9229`.

## 2. Connect from Lumina Builder

1. Open Lumina Builder on desktop and click **Connect** in the top-right toolbar.
2. Enter the running app's address — any of `localhost:9229`, `127.0.0.1:9230`, `ws://localhost:9230`, or a bare port like `:9230` — and click **Connect** (you can also set a default Live Connect address in **Preferences → Developer**).
3. Once connected, Builder opens the **3-pane Live Connect workspace** and displays a green `Live :<port>` pill in the toolbar (plus a live status indicator in the bottom status bar).

> [!TIP]
> You can switch back to **Screens**, **Flow**, **Theme**, **Materials**, or **Distribute** at any time without dropping the connection. Click the green `Live :<port>` pill in the toolbar to jump straight back to the live session, or click **Disconnect** to close the WebSocket and remove any highlight overlay from the target app.

## 3. The 3-pane Live Connect workspace

While connected, Live Connect presents three synchronized, resizable panes:

### Live Widget Tree (left pane)

- Displays the running app's full `ViewTree` snapshot with animated expand/collapse drawers, two-axis horizontal & vertical scrolling (so deeply nested views stay readable without truncating labels), automatic scroll-to-selection when picking from the wireframe or app, `focus` badges on the currently focused node, and `#ViewId` tags.
- Use **Filter widgets…** at the top of the pane to search by widget type, accessibility label, text content, or `#id` while preserving ancestor paths.
- Expanded branches and selection are tracked by structural path and node fingerprint, so your inspection context survives `ViewId` reassignment across target app rebuilds.

### Live Layout Wireframe (center pane)

- Renders an auto-fitted, aspect-preserving wireframe of every widget's laid-out bounds from the running app, layered with larger containers behind smaller interactive controls so leaf widgets stay easy to target.
- **Hover** any box in the wireframe (or row in the Live Tree) to draw a live hover highlight in the running app.
- **Click** any box to select it in both Builder and the running app, automatically expanding its ancestors in the Live Widget Tree.
- Use **Refresh** to request an immediate snapshot or **Clear** to dismiss the current selection and remote highlight overlay.

### Live Inspector & live editing (right pane)

Inspects and **live-edits** runtime properties for the selected widget directly inside the running process over `RequestNodeStyle` / `SetProperty` with optimistic local updates:

- **Identity & key stability:** Type badge, `#ViewId`, human-readable name, compact ancestor breadcrumb, direct child count, and a **key-stability badge** (`keyed` vs. `positional`) indicating whether the widget carries an explicit `.key(...)` so overrides survive rebuilds cleanly.
- **Computed Box:** Visual box-model diagram (margin, padding, and content dimensions) plus exact `Position` and `Size` in logical pixels.
- **Spacing (editable):** `Padding`, `Margin`, and `Gap`.
- **Layout & Sizing (editable):** `Width`, `Height`, `MinWidth`, `MinHeight`, `MaxWidth`, `MaxHeight`, `FlexDirection`, `JustifyContent`, `AlignItems`, `FlexGrow`, and `FlexShrink`.
- **Appearance (editable):** `Background`, `BorderWidth`, `BorderColor`, `CornerRadius`, and `Opacity`.
- **Text (editable on text-bearing nodes):** `Text`, `FontSize`, and `TextColor`.
- **Content & Accessibility:** Accessibility `Role`, `Label`, `Text`, `Value`, and live state flags (`Disabled`, `Expanded`, `Selected`, `Checked`, `Focused`).

#### Override management & Copy Rust

Live edits apply immediately in the running app's memory without modifying your source files or `.lumina` project:

- The header tracks the **active override count** across the session.
- Reset individual fields inline, click **Reset Node** to clear all overrides on the selected widget, or use the two-step **Reset All** (`Confirm Reset` / `Cancel`) to restore the entire running app.
- Click **Copy Rust** to copy a clean `.text(...)` / `.font_size(...)` / `.with_style(|s| ...)` snippet representing your live overrides straight into your Rust source.

## 4. Bidirectional `F12` element picking

Selection works in both directions:

- **Builder → App:** Clicking or hovering a node in Builder's Live Widget Tree or Live Layout Wireframe sends `Select` / `Highlight` commands over WebSocket. The running app draws a geometry-cached box-model overlay (`margin`, `padding`, and content outline) directly over the target element, including elements inside transformed overlays, and clears it automatically if Builder disconnects.
- **App → Builder:** Press <kbd>F12</kbd> in the running app and click any widget on screen. The app broadcasts `SelectionChanged` back to Builder, which immediately selects the matching widget, expands its ancestors and scrolls it into view in the Live Widget Tree, and populates the Live Inspector.

`F12` picking works both when the target app has the full built-in `inspector` panel enabled (`--features devtools,inspector`) and as a lightweight one-shot picker when only `--features devtools` is enabled.

> [!TIP]
> Live Connect tweaks live only in the target process's runtime memory. Once a layout or spacing adjustment looks right, click **Copy Rust** to paste it into hand-written Rust — or apply the matching change in [Screens & Layout](./screens-and-layout.md) / [Theme Studio](./theme-studio.md) and re-export with [Exported Crate & Re-Exporting](./export-and-codegen.md).
