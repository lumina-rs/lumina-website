+++
title = "Safety, History & Shortcuts"
lead = "Protect your work with project validation, undo/redo, sidecar Version History snapshots, cross-platform crash recovery, and remappable keyboard shortcuts."
meta = ["Reference", "Recovery & Shortcuts"]
+++

Lumina Builder layers four independent safeguards so you can iterate aggressively without risking corrupted files or lost edits.

## Project validation invariants

Every edit, file load, and save passes through `crate::validation::validate`:

| Invariant | Limit | Why It Exists |
|---|---|---|
| Numeric magnitude (`MAX_MAGNITUDE`) | `±16,777,216` (`2²⁴`) | Keeps every coordinate, spacing, and step exact in `f32` without overflow or NaN. |
| Placeholder table rows (`MAX_TABLE_ROWS`) | `10,000` | Prevents a typo from stalling canvas rebuilds. |
| Previewed widgets per screen (`MAX_PREVIEW_WIDGETS`) | `10,000` | Caps total expanded widgets across nested repeaters so edits stay responsive. |
| Widget tree depth (`MAX_TREE_DEPTH`) | Bounded under 127 JSON levels | Guarantees every saved `.lumina` file always deserializes cleanly under `serde_json`'s recursion limit. |

Inspector controls clamp to these same bounds during editing so the in-memory project is always valid to render, save, and reload.

## Undo / Redo & Version History

- **Undo / Redo (<kbd>Cmd+Z</kbd> / <kbd>Cmd+Shift+Z</kbd>):** Full in-memory snapshot stack. Undoing or redoing automatically clamps the active screen index and resyncs the canvas app theme.
- **Version History (desktop):** Every time you save a `.lumina` project, Builder writes a timestamped snapshot into a sidecar directory beside the file:

```text
my-design.lumina
my-design.lumina.history/   # Up to 50 snapshots; add *.lumina.history/ to .gitignore
```

  - **Survives Save As:** History copies along with the project file.
  - **Git-friendly:** Exported crates include `*.lumina.history/` in `.gitignore` automatically so local snapshots stay out of commits without bloating the `.lumina` file itself.
  - **Safe restore:** Restoring an older snapshot from the **Version History** modal updates the workspace while preserving your unsaved-changes (`dirty`) baseline so you can inspect it before saving.

## Autosave & Crash Recovery

- **Autosave & crash recovery:** Runs continuously on both desktop and web with a **5-second idle debounce** (so edits never flush mid-drag) plus a configurable **maximum interval cap** (default `60 s`) and retention window (`0–365 days`, default `14`, adjustable in **Preferences → Projects**). Clean or unchanged projects skip writes entirely.
- **Unsaved-changes guards:** Prompt before discarding unsaved edits on **New**, **Open**, **Open Folder**, **Sample**, **Restore Snapshot**, desktop window close / <kbd>Cmd+Q</kbd>, and browser tab unload (`beforeunload`).
- **Layout persistence:** Window size, maximized state, and split-pane ratios persist automatically across sessions.

### Desktop recovery storage

- Drafts write atomically (`*.tmp` + rename) to `<data_local_dir>/lumina-builder/recovery/<session_id>.recovery.json`.
- Each running Builder window holds an exclusive non-blocking OS file lock (`File::try_lock`) on `<session_id>.lock`. If Builder crashes or loses power, the OS releases the lock; on the next launch, Builder detects the unlocked draft and presents the **Recovery** modal before the Welcome screen.

### Web recovery storage

- Drafts persist in browser `localStorage` under `lumina_builder.recovery.v1.<session_id>` with companion heartbeat keys and `sessionStorage` reload handoff.
- Refreshing a tab (<kbd>Cmd+R</kbd> / <kbd>F5</kbd>) or reopening after a browser crash recovers your work immediately, while two simultaneously open tabs never hijack each other's active drafts.

## Preferences & custom keybindings

Press <kbd>Cmd+,</kbd> (<kbd>Ctrl+,</kbd>) to open **Preferences**, organized into four categories:

- **Appearance:** Builder window theme (`Studio (Default)`, any of the 19 built-in `lumina-ui` themes, or a custom `.theme.toml`/`.json` file — also overrideable from the CLI via `lumina-builder --theme <path>`), Color Scheme (`System`, `Light`, `Dark`, `TrueBlack`, `HighContrast`), UI size (`Compact`, `Default`, `Large`, `ExtraLarge`, or <kbd>Cmd+]</kbd> / <kbd>Cmd+[</kbd>), custom accent color, canvas background (`Theme Default`, `System Window`, `Custom`), and tooltip hover delay (`100–1500 ms`).
- **Projects:** Default save directory, Welcome screen on launch, **Reopen last project**, **Remember project template**, **Save `.lumina` in crate folder by default**, default theme format (`TOML` / `JSON`), Version History toggle & snapshot cap (`5–200`, default `50`), and Crash Recovery interval & retention days (`0–365`, default `14`).
- **Editor:** Default canvas zoom, pasteboard grid visibility & spacing (`8–64 px`, default `24`), plain scroll-wheel zoom toggle, artboard resize snapping, default WCAG audit level (`AA` / `AAA`), **Show canvas lint badges**, Preview fallback event toast toggle, and View Guide reset controls.
- **Developer:** Default Bundle ID prefix, default Author, default macOS signing identity / Apple ID / Team ID, default Windows timestamp URL, and default Live Connect address.

### Custom keybindings (`Cmd+/`)

Press <kbd>Cmd+/</kbd> (<kbd>Ctrl+/</kbd>) to open the **Keyboard Shortcuts** modal, which includes a live search filter and lets you remap any of Builder's **60** actions with live collision detection (right-click any binding to **Reset to Default** or **Unbind**). Custom bindings save to `keybindings.json` on desktop (or `lumina_builder.keybindings.v1` in web `localStorage`) and update menus, tooltips, the Command Palette, and the View Guide popover immediately.

## Default keyboard shortcuts

On macOS, `Primary` is <kbd>Cmd</kbd>; on Linux and Windows, `Primary` is <kbd>Ctrl</kbd>. Press <kbd>Cmd+/</kbd> (<kbd>Ctrl+/</kbd>) anytime to search or remap all 60 bindings inside Builder.

### File, Workspaces & App

| Action | Default Shortcut |
|---|---|
| Open Command Palette | <kbd>Primary+K</kbd> |
| Switch to Screens / Flow / Theme / Materials / Distribute | <kbd>Primary+1</kbd> … <kbd>Primary+5</kbd> |
| New project | <kbd>Primary+N</kbd> |
| Open project | <kbd>Primary+O</kbd> |
| Save / Save As | <kbd>Primary+S</kbd> / <kbd>Primary+Shift+S</kbd> |
| Version History | <kbd>Primary+Shift+H</kbd> |
| Export Rust crate | <kbd>Primary+Shift+E</kbd> |
| Preferences | <kbd>Primary+,</kbd> |
| Keyboard Shortcuts directory | <kbd>Primary+/</kbd> |
| Toggle active View Guide | <kbd>F1</kbd> |
| Quit (desktop) | <kbd>Primary+Q</kbd> |

### Edit & Canvas

| Action | Default Shortcut |
|---|---|
| Undo / Redo | <kbd>Primary+Z</kbd> / <kbd>Primary+Shift+Z</kbd> |
| Cut / Copy / Paste | <kbd>Primary+X</kbd> / <kbd>Primary+C</kbd> / <kbd>Primary+V</kbd> |
| Select all | <kbd>Primary+A</kbd> |
| Duplicate selected | <kbd>Primary+D</kbd> |
| Delete selected | <kbd>Backspace</kbd> or <kbd>Delete</kbd> |
| Lock / unlock selected | <kbd>Primary+L</kbd> |
| Hide / show selected | <kbd>Shift+H</kbd> |
| Wrap in `VStack` | <kbd>Primary+G</kbd> |
| Unwrap container | <kbd>Primary+Shift+G</kbd> |
| Search project | <kbd>Primary+F</kbd> |
| Selection tool / Hand tool | <kbd>V</kbd> / <kbd>H</kbd> |
| Pan while held | Hold <kbd>Space</kbd> + drag |
| Dismiss / cancel | <kbd>Escape</kbd> |

### View, Preview, A11y & Alignment

| Action | Default Shortcut |
|---|---|
| Toggle Live Preview | <kbd>Primary+P</kbd> |
| Cycle preview states (in Live Preview) | <kbd>Alt+S</kbd> |
| Zoom in / Zoom out | <kbd>Primary++</kbd> (or <kbd>Primary+=</kbd>) / <kbd>Primary+-</kbd> |
| Zoom to fit / Zoom to 100% / Zoom to selection | <kbd>Primary+0</kbd> / <kbd>Primary+Alt+0</kbd> / <kbd>Primary+Alt+F</kbd> |
| Increase / Decrease Builder UI size | <kbd>Primary+]</kbd> / <kbd>Primary+[</kbd> |
| Cycle Studio color scheme (`Light → Dark → TrueBlack → HighContrast`) | <kbd>Shift+D</kbd> |
| Toggle canvas pasteboard grid | <kbd>Shift+G</kbd> |
| Toggle Design Lint panel | <kbd>Primary+Shift+L</kbd> |
| Toggle canvas lint badges | <kbd>Shift+L</kbd> |
| Open Accessibility Audit Report | <kbd>Primary+Shift+A</kbd> |
| Toggle keyboard navigation overlay | <kbd>Shift+T</kbd> |
| Previous / Next focus stop | <kbd>[</kbd> / <kbd>]</kbd> |
| Cycle color vision simulation profile | <kbd>Shift+C</kbd> |
| Cycle artboard size preset / Flip orientation | <kbd>Shift+R</kbd> / <kbd>Primary+Shift+R</kbd> |
| Align Left / Right / Top / Bottom | <kbd>Primary+Alt+Arrow</kbd> |
| Center Horizontally / Vertically | <kbd>Primary+Alt+C</kbd> / <kbd>Primary+Alt+M</kbd> |
| Distribute Horizontally / Vertically | <kbd>Primary+Alt+Shift+H</kbd> / <kbd>Primary+Alt+Shift+V</kbd> |
