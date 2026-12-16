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

Autosave runs continuously on both desktop and web with a **5-second idle debounce** (so edits never flush mid-drag) plus a configurable **maximum interval cap** (default `60 s`, adjustable in **Preferences → Projects**). Clean or unchanged projects skip writes entirely.

### Desktop recovery storage

- Drafts write atomically (`*.tmp` + rename) to `<data_local_dir>/lumina-builder/recovery/<session_id>.recovery.json`.
- Each running Builder window holds an exclusive non-blocking OS file lock (`File::try_lock`) on `<session_id>.lock`. If Builder crashes or loses power, the OS releases the lock; on the next launch, Builder detects the unlocked draft and presents the **Recovery** modal before the Welcome screen.

### Web recovery storage

- Drafts persist in browser `localStorage` under `lumina_builder.recovery.v1.<session_id>` with companion heartbeat keys and `sessionStorage` reload handoff.
- Refreshing a tab (<kbd>Cmd+R</kbd> / <kbd>F5</kbd>) or reopening after a browser crash recovers your work immediately, while two simultaneously open tabs never hijack each other's active drafts.

## Preferences & custom keybindings

Press <kbd>Cmd+,</kbd> (<kbd>Ctrl+,</kbd>) to open **Preferences**:

- **Appearance:** Studio Light / Dark mode, Builder UI scale (<kbd>Cmd+]</kbd> / <kbd>Cmd+[</kbd>), and accent color.
- **Editor:** Default canvas zoom, **Show canvas lint badges** (toggles the on-canvas overlay while keeping the Design Lint drawer, status bar, and export summary active), and View Guide reset controls.
- **Projects:** Default save directory, Welcome screen on launch, and Autosave interval controls.
- **Keybindings:** Remap any of Builder's 36+ actions with live collision detection. Overrides persist in your settings (or browser `localStorage` on web) and immediately update menus, tooltips, and the View Guide popover.

## Default keyboard shortcuts

On macOS, `Primary` is <kbd>Cmd</kbd>; on Linux and Windows, `Primary` is <kbd>Ctrl</kbd>. Press <kbd>Cmd+/</kbd> (<kbd>Ctrl+/</kbd>) anytime to open the live **Keyboard Shortcuts** directory inside Builder.

### File & App

| Action | Default Shortcut |
|---|---|
| New project | <kbd>Primary+N</kbd> |
| Open project | <kbd>Primary+O</kbd> |
| Save | <kbd>Primary+S</kbd> |
| Save As | <kbd>Primary+Shift+S</kbd> |
| Export Rust crate | <kbd>Primary+Shift+E</kbd> |
| Preferences | <kbd>Primary+,</kbd> |
| Keyboard Shortcuts directory | <kbd>Primary+/</kbd> |
| Toggle active View Guide | <kbd>F1</kbd> |

### Edit & Canvas

| Action | Default Shortcut |
|---|---|
| Undo / Redo | <kbd>Primary+Z</kbd> / <kbd>Primary+Shift+Z</kbd> |
| Cut / Copy / Paste | <kbd>Primary+X</kbd> / <kbd>Primary+C</kbd> / <kbd>Primary+V</kbd> |
| Duplicate selected | <kbd>Primary+D</kbd> |
| Delete selected | <kbd>Backspace</kbd> or <kbd>Delete</kbd> |
| Wrap in `VStack` | <kbd>Primary+G</kbd> |
| Unwrap container | <kbd>Primary+Shift+G</kbd> |
| Search project | <kbd>Primary+F</kbd> |
| Selection tool / Hand tool | <kbd>V</kbd> / <kbd>H</kbd> |
| Pan while held | Hold <kbd>Space</kbd> + drag |
| Dismiss / cancel | <kbd>Escape</kbd> |

### View, Artboards & Alignment

| Action | Default Shortcut |
|---|---|
| Toggle Live Preview | <kbd>Primary+P</kbd> |
| Zoom in / Zoom out | <kbd>Primary++</kbd> (or <kbd>Primary+=</kbd>) / <kbd>Primary+-</kbd> |
| Zoom to fit / Zoom to selection | <kbd>Primary+0</kbd> / <kbd>Primary+1</kbd> |
| Increase / Decrease Builder UI size | <kbd>Primary+]</kbd> / <kbd>Primary+[</kbd> |
| Cycle Light / Dark theme | <kbd>Shift+D</kbd> |
| Toggle canvas lint badges | <kbd>Shift+L</kbd> |
| Toggle keyboard navigation overlay | <kbd>Shift+T</kbd> |
| Cycle artboard size preset | <kbd>Shift+R</kbd> |
| Flip artboard orientation | <kbd>Primary+Shift+R</kbd> |
| Align Left / Right / Top / Bottom | <kbd>Primary+Alt+Arrow</kbd> |
| Center Horizontally / Vertically | <kbd>Primary+Alt+H</kbd> / <kbd>Primary+Alt+M</kbd> |
