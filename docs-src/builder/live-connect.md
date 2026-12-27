+++
title = "Live Connect (Runtime Inspector)"
lead = "Attach Lumina Builder to any running desktop or browser (WASM) lumina-ui application over WebSocket to inspect its live widget tree, scaled layout wireframe, computed box model, and accessibility state — and live-edit styles or copy Rust snippets with bidirectional F12 picking."
meta = ["Desktop & Browser Targets", "lumina-devtools", "Live Editing"]
+++

**Live Connect** turns Lumina Builder into a runtime inspector for any running desktop or browser (`wasm32`) `lumina-ui` application. Instead of guessing how a dynamically populated repeater, responsive layout, or runtime state looks under the hood, you can connect Builder directly to the running app over a local WebSocket and explore its real `ViewTree` in real time.

> [!NOTE]
> Live Connect runs inside the **desktop build** of Lumina Builder and can inspect both **native desktop** and **browser (WASM)** `lumina-ui` apps. Your open `.lumina` project is never modified when you connect — Live Connect runs in its own 3-pane workspace alongside the five design workspaces.

## 1. Run your app with `devtools` enabled

Live Connect communicates over `lumina-ui`'s opt-in `devtools` feature (`lumina-devtools`), so release builds without `--features devtools` carry zero overhead.

### Desktop apps

Start your exported crate (or any `lumina-ui` binary) with `--features devtools`:

```bash
cargo run --features devtools
```

By default the embedded devtools server listens on `ws://127.0.0.1:9229`. If you are running multiple Lumina apps at the same time — or running Lumina Builder itself with devtools enabled — assign a dedicated port with the `LUMINA_DEVTOOLS_PORT` environment variable or `AppBuilder::devtools_port`:

```bash
LUMINA_DEVTOOLS_PORT=9230 cargo run --features devtools
```

```rust
lumina_ui::app("My App")
    .devtools_port(9230)
    .build(move |cx| view(cx))
    .run()?;
```

Port precedence on desktop is `LUMINA_DEVTOOLS_PORT` (when set to a valid `u16`), then `.devtools_port(port)`, falling back to `9229`.

### Browser (WASM) apps

Browsers cannot bind a listening TCP socket, so the connection direction reverses: desktop Lumina Builder listens locally (`ws://127.0.0.1:9229` by default) and your browser app dials *out* via `lumina-devtools`'s `WasmDevToolsClient` (`wasm-websocket` feature, wired automatically by `lumina-ui/devtools` on `wasm32`):

```bash
trunk serve --features devtools
```

By default, a `wasm32` build with `devtools` enabled dials `ws://127.0.0.1:9229` and retries automatically with capped exponential backoff (1–5 s), so starting Builder before or after loading the tab works in either order. You can override the target URL in Rust or directly in the browser address bar without rebuilding:

```rust
lumina_ui::app("My Web App")
    .devtools_url("ws://127.0.0.1:9230")
    .build(move |cx| view(cx))
    .run()?;
```

- `?devtools=9230` or `?devtools=:9230` — connect to `ws://127.0.0.1:9230`
- `?devtools=wss://inspect.example.com` — connect to a custom WebSocket URL (useful for tunneled mobile/remote devices)
- `?devtools=off` (or `0` / `false`) — disable devtools connection for this tab

URL precedence on `wasm32` is `?devtools=...` in the page query string, then `.devtools_url(url)`, then `ws://127.0.0.1:<devtools_port|9229>`.

> [!TIP]
> The exact same `--features devtools` browser build also works standalone with `lumina-mcp`'s `listen` tool — no Builder window required — giving AI agents full `list_elements`, synthetic input replay, `check_continuity`, and async WebGPU swapchain `screenshot` parity in the browser. See [AI Agents & Live Inspection (MCP)](/docs/getting-started.html#ai-agents-mcp).

## 2. Connect from Lumina Builder

Open Lumina Builder on desktop and click **Connect** in the top-right toolbar, then choose the connection mode matching your target:

### Connect to App (desktop targets)

1. Select **Connect to App** in the Live Connect dialog.
2. Enter the running app's address — any of `localhost:9229`, `127.0.0.1:9230`, `ws://localhost:9230`, or a bare port like `:9230` — and click **Connect** (you can also set a default Live Connect address in **Preferences → Developer**).
3. Once connected, Builder opens the **3-pane Live Connect workspace** and displays a green `Live · :<port>` pill in the toolbar (plus a live status indicator in the bottom status bar).

### Listen for Browser (WASM targets)

1. Select **Listen for Browser** in the Live Connect dialog.
2. Enter a local bind address (`127.0.0.1:9229` by default, or a bare port like `9230`; loopback-only by default) and click **Start Listening**.
3. Builder displays a **Listening · :9229** pill in the toolbar and bottom status bar while waiting.
4. Open or reload your browser WASM app (built with `--features devtools`) in Firefox, Chrome, or Safari. As soon as the tab connects, Builder transitions to **Live · :9229** and opens the **3-pane Live Connect workspace**.
5. When you reload the browser tab (including Trunk live reloads), Builder clears the previous snapshot and returns to **Listening** on the same bound port — the reloaded tab re-attaches automatically without clicking **Start Listening** again. Click **Stop Listening** or **Disconnect** when finished.

> [!TIP]
> You can switch back to **Screens**, **Flow**, **Theme**, **Materials**, or **Distribute** at any time without dropping a live connection or stopping the browser listener. Click the `Live · :<port>` or `Listening · :<port>` pill in the toolbar or status bar to jump straight back, or click **Disconnect** / **Stop Listening** to close the WebSocket and remove any highlight overlay and live overrides from the target app.

## 3. The 3-pane Live Connect workspace

While connected, Live Connect presents three synchronized, resizable panes plus two multi-window desktop controls in its top toolbar:

- **Multi-window switcher:** Whenever the connected desktop app has more than one open OS window, a **Window Switcher** dropdown appears next to the **Inspect / Trace Scope** tabs showing each window's title, `Main` badge, and logical dimensions. Picking another window sends `SelectWindow`, switches the target app's remote inspection target, and refreshes the Live Widget Tree, Live Layout Wireframe, and Live Inspector cleanly.
- **Pop Out / Dock Back desktop window:** Click the **Pop Out** button at the far right of the Live Connect toolbar on desktop to detach the entire Live Connect workspace (Inspect + Trace Scope) into its own OS window so you can keep it open beside your Builder Canvas or target app. Click **Dock Back** or close the detached window to return to docked mode without dropping your connection.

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

`F12` picking works across both desktop and browser (WASM) targets — whether the target app has the full built-in `inspector` panel enabled (`--features devtools,inspector`) or uses the lightweight one-shot picker under `--features devtools` alone.

## 5. Trace Scope (Flight-Recorder & Offline Traces)

Live Connect includes a **Trace Scope** tab alongside the 3-pane **Inspect** workspace, embedding the same 5-lens `TraceScopePanel` that `lumina-ui` apps can mount in-process via `--features trace-viewer`:

- **Remote capture over WebSocket:** While connected to any desktop or browser app built with `--features devtools`, click **Record Trace** to clear and arm the target's binary flight-recorder ring buffer, interact with the app, and click **Stop & Pull Trace** (or click **Dump Ring** at any time to grab the rolling buffer without stopping).
- **Offline `.lumina-trace` files & drag-and-drop:** Click **Open `.lumina-trace`…** or drop any `.lumina-trace` file directly onto the Builder window even while disconnected to inspect captures from `lumina-ui` (`F10` / `LUMINA_TRACE_OUT` / `on_frame_spike` / `install_panic_dump`), plain `lumina-engine` apps, CI runs, or mobile devices.
- **5 linked lenses + Hotspots & Span Filter:** Frame Filmstrip & Anomaly Pins (including user `recorder.mark(...)` bookmarks and `lumina.anomaly` pins), CPU/GPU Flamegraph with rolling-median ghost diffs + **Hotspots (All Frames)** view + live span filter (`layout`, `my_app`, or `>1ms`), Spatial Wireframe Heatmap (`Damage`, `Diff Churn`, `Render Cost` — clicking a wireframe box jumps straight to **Inspect** when connected), State-Machine & Custom Swimlanes (`Drag`, `Overlays`, `Menus`, `Back / IME`, `Transitions`, plus any `lumina.swimlane = "..."` or `Markers` tracks), and Resource/Batching + custom `lumina.counter` counters.
- **A/B Baseline Comparison & Redacted Export:** Click **Compare Baseline…** to load a second `.lumina-trace` and see exact median/p95 deltas and baseline ghost rails across every span; toggle **Redact: On** to scrub dynamic string payloads before clicking **Save `.lumina-trace`** or **Perfetto JSON**.

> [!TIP]
> Live Connect tweaks live only in the target process's runtime memory. Once a layout or spacing adjustment looks right, click **Copy Rust** to paste it into hand-written Rust — or apply the matching change in [Screens & Layout](./screens-and-layout.md) / [Theme Studio](./theme-studio.md) and re-export with [Exported Crate & Re-Exporting](./export-and-codegen.md).
