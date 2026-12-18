+++
title = "Overview & Quickstart"
lead = "Design real lumina-ui interfaces visually across five workspaces, test interactions in Live Preview, and export a standalone Rust crate whose logic files are never overwritten."
meta = ["5 Workspaces", "Desktop & WebGPU", "Signal-native Rust"]
+++

Lumina Builder is a visual application editor built directly with `lumina-ui`. The widgets you arrange on the canvas are not mockups or approximations — they are the same `lumina-ui` widgets and theme tokens that run in your exported Rust binary.

![Lumina Builder Screens workspace showing the Screens list, Layers tree, Palette, live Taskflow canvas, and Inspector](/assets/builder-preview.png "Lumina Builder running natively on the built-in Taskflow sample.")

## Five workspaces, one project

Every `.lumina` project file feeds five specialized workspaces selectable from the top toolbar:

| Workspace | Purpose | Deep Dive |
|---|---|---|
| **Screens** | Compose each screen's flexbox widget tree, set properties, responsive overrides, events, validation, and materials. | [Screens & Layout](./screens-and-layout.md) |
| **Flow** | Arrange every screen and directed navigation edge on an interactive graph, tune transitions, and catch broken links. | [Flow & Navigation](./flow-and-navigation.md) |
| **Theme** | Dial app-wide visual DNA, 19 built-in themes (including Glass, Windows 11, Breeze, and Adwaita Light/Dark), High Contrast modes, semantic design tokens, and widget overrides with live WCAG AA/AAA contrast health and split diffs. | [Theme Studio](./theme-studio.md) · [Design Tokens](./design-tokens.md) |
| **Materials** | Author reusable optical surfaces (blur, vibrancy, refraction, specular bevels) on a live GPU stage and bind them to panels. | [Materials](./materials.md) |
| **Distribute** | Run preflight checks, compile release builds, and bundle native installers or Web/PWA packages via `cargo-ship`. | [Distribute](./distribute.md) |

> [!TIP]
> Press <kbd>F1</kbd> inside Builder anytime to open the compact **View Guide** popover for the active workspace, or <kbd>Cmd+/</kbd> (<kbd>Ctrl+/</kbd>) for the full Keyboard Shortcuts directory.

## Desktop vs. browser

You can launch Builder in two ways:

- **In the browser** at [/try-builder.html](/try-builder.html) (requires a WebGPU-capable browser). Great for exploring the Taskflow sample, trying the Theme and Materials stages, and testing Live Preview. Autosave recovery drafts persist in browser `localStorage`.
- **Natively on desktop** (macOS, Linux, Windows) with full filesystem save/load, `<project>.lumina.history/` snapshots, custom widget manifest hot-reloading (`widgets/*.json`), [Live Connect](./live-connect.md) runtime inspection over WebSocket, and integrated `cargo-ship` packaging:

```bash
git clone https://github.com/lumina-rs/lumina-builder
cd lumina-builder
cargo run
```

> [!NOTE]
> While local path dependencies are active in development, running from source requires sibling checkouts of `lumina`, `lumina-ui`, `fontdf`, `android-text-input`, `lumina-devtools`, and `cargo-ship` alongside `lumina-builder`. Once `0.1.0` is published on crates.io, you can also install directly with `cargo install lumina-builder`.

## Your first app in ten minutes

### 1. Open the Taskflow sample or create a new project

On startup, the **Welcome** dialog offers **New Project**, **Open Project**, **Try Taskflow Sample**, and your recent projects. If this is your first session, click **Try Taskflow Sample** to see a complete multi-screen project with navigation, cards, and theming already wired — or click **New Project** to start from a blank screen.

### 2. Arrange widgets in Screens

In the **Screens** workspace:

1. Drag a layout container (`VStack` or `HStack`) from the left **Widget Palette** onto the artboard.
2. Drop display and input widgets (`Label`, `TextInput`, `Button`) inside the container.
3. Click any widget on the canvas or in the **Layers** tree to edit its text, spacing, style overrides, or material in the right-hand **Inspector**.

Unlike freeform vector tools, Builder uses real flexbox layout — dragging reorders or reparents widgets in the tree rather than setting fixed `(x, y)` coordinates. See [Core Concepts](./core-concepts.md#flexbox-layout-not-freeform-coordinates) for how that works.

### 3. Wire navigation and a named event

1. Add a second screen using **+ Screen** in the Screens list (or inside the **Flow** workspace).
2. Select a `Button` on your first screen, open the **Events** section in the Inspector, and set `on_click` to **Navigate To** your second screen (`Push`, `Replace`, or `Reset`).
3. Select a second button (for example, `"Save"`) and bind `on_click` to a **Named Handler** such as `SaveClicked`.

### 4. Test interactively in Live Preview

Press <kbd>Cmd+P</kbd> (<kbd>Ctrl+P</kbd>) to enter **Live Preview**. Your app runs inside an artboard-framed stage with real navigation transitions, overlay screens, form validation, confirmation guards, toast reactions, and built-in [Accessibility Simulation](./accessibility.md#live-accessibility-simulation) (Screen Reader mode, Reduced Motion, High Contrast, 200% Text, and GPU Color Vision filters). Press <kbd>Escape</kbd> or click **Exit Preview** to return to the exact workspace mode, selection, and pan/zoom you left.

### 5. Export and run as a Rust crate

Press <kbd>Cmd+Shift+E</kbd> (<kbd>Ctrl+Shift+E</kbd>) (or choose **File → Export**) and select a target directory. Builder writes a standalone Cargo crate:

- `<crate-slug>.lumina` — **saved into the crate folder by default** when exporting an unsaved project (such as the Taskflow sample), with `export.directory = "."` so one repository holds both design and code.
- `src/ui.rs` and `src/main.rs` — **generated** on every export.
- `src/app.rs` and `Cargo.toml` — **yours**, scaffolded once and never overwritten.

In an exported sample like Taskflow, navigation, modals, toasts, and validation work immediately, while domain handlers (`create_task`, `toggle_task`, etc.) are scaffolded stubs in `src/app.rs` ready for you or your coding agent to wire against `state.ui` and reactive repeater collections (`Signal<Vec<TaskItem>>`):

```rust
pub fn create_task(state: &AppState) {
    let title = state.ui.new_task_title.get();
    if title.trim().is_empty() {
        return;
    }
    state.tasks.update(|tasks| {
        tasks.push(TaskItem {
            id: format!("t{}", tasks.len() + 1),
            title,
            done: false,
            assignee: "You".into(),
            status: "Queued".into(),
            tag: "Design".into(),
        });
    });
    state.nav.dismiss_overlay();
}
```

Run it immediately:

```bash
cd my-exported-app
cargo run
```

When you return to Builder to tweak the layout or add new buttons, open `<crate-slug>.lumina` via **File → Open…**, choose **File → Open Folder…** on the exported crate directory, or launch Builder with the path (`cargo run -- ./my-exported-app`). Re-exporting regenerates `src/ui.rs` and reports any new or removed handlers in `src/app.rs` via `.lumina-export-manifest.json` without touching your Rust logic.

## Where to go next

- Read [Core Concepts](./core-concepts.md) to internalize the flexbox model, reactive signals, and the `ui.rs` / `app.rs` contract.
- Explore the five workspaces in order starting with [Screens & Layout](./screens-and-layout.md).
- Jump straight to [Custom Widgets & Slots](./custom-widgets.md), [Live Connect (Runtime Inspector)](./live-connect.md), or [Distribute (cargo-ship)](./distribute.md) if you are integrating existing Rust components, inspecting a running `lumina-ui` binary, or shipping native installers.
