+++
title = "Events, Reactions & Validation"
lead = "Wire widget interactions to Rust handlers, navigation, toast notifications, confirmation guards, app keyboard shortcuts, and form validation — then test everything live with Cmd+P."
meta = ["Interactive UI", "Live Preview"]
+++

Every interactive widget in Builder exposes an **Events** section in the right-hand Inspector. Depending on widget type, you can bind events such as `on_click` (`Button`, `IconButton`), `on_change` / `on_submit` (`TextInput`, `TextArea`), `on_select` (`Select`, `Tabs`, `RadioGroup`, `ListView`), or `on_toggle` (`Toggle`, `Checkbox`).

## Six event action types (`EventAction`)

Each widget event binds to one of six structured actions:

| Action | Needs Rust Code? | What It Generates |
|---|---|---|
| **Named Handler** (`Handler { name }`) | Yes (`src/app.rs`) | Calls `crate::app::<snake_name>(&state)` (plus payload / repeater `item_args` if applicable). |
| **Navigate To** (`NavigateTo`) | No | Direct `state.nav.push` / `replace_top` / `set_root` call (with optional per-edge transition). |
| **Navigate Back** (`NavigateBack`) | No | Guard-aware `state.nav.back()`. |
| **Present Overlay** (`PresentOverlay`) | No | Presents the target screen as a Modal, Sheet, Drawer, or Fullscreen overlay. |
| **Dismiss Overlay** (`DismissOverlay`) | No | Dismisses the topmost overlay screen. |
| **Toggle Color Scheme** (`ToggleColorScheme`) | No | Calls `lumina_ui::toggle_color_scheme()` to switch Light/Dark appearance (active in **Follow OS / Adaptive** mode; flagged by Design Lint if bound in **Single** mode). |

## Why Toast and Dialog aren't on the Palette

Ephemeral notifications and standard confirmation prompts are **not** static canvas widgets — they belong to *events*, not screen geometry. Instead of dragging invisible `Toast` or `Dialog` placeholders onto an artboard, attach **Toast Reactions** and **Confirmation Guards** directly to any named event in the Inspector.

### Toast reactions

Attach a `ToastReaction` to a named event (for example, `SaveClicked` or `ItemArchived`) to show a themed notification whenever that event fires:

- **Message text** and **Variant** (`Info`, `Success`, `Warning`, `Error`).
- **Duration (`duration_secs`):** Auto-dismiss timer in seconds. Set to `0.0` for a **sticky** toast that stays visible until manually dismissed.
- **Optional Action Button (`ToastActionConfig`):** Add an inline button (such as `"Undo"`) that fires a follow-on named event when clicked.

### Confirmation guards

Attach a `ConfirmationGuard` to any named event that needs user confirmation or acknowledgment:

- **Confirm (`Confirm / Cancel`):** Intercepts the event *before* your handler runs. The handler in `src/app.rs` only executes if the user clicks Confirm. Supports custom `confirm_label` / `cancel_label`, a **Destructive** (`danger(true)`) confirm button style, and an optional `cancel_event` fired if the user cancels.
- **Alert (`OK` only):** Runs the handler first, then displays a single-button acknowledgment dialog with your configured `title` and `message`.

> [!NOTE]
> Need a custom dialog layout (forms, pickers, rich previews) instead of a standard title + message prompt? Build a regular screen and set its presentation to `Modal`, `Sheet`, or `Drawer` — see [Overlay Screens](./flow-and-navigation.md#overlay-screens).

### Reaction linting

Builder continuously checks your project's event reactions and flags issues before export:

- **Orphaned reactions:** A Toast Reaction or Confirmation Guard configured for an event name that no widget or shortcut actually triggers.
- **Guard/toast mismatches:** Broken follow-on action events or conflicting configurations.

## App keyboard shortcuts

Beyond Builder's own editor hotkeys, you can define **app-level keyboard shortcuts** (`KeyboardShortcut`) that trigger named events in your exported application (for example, binding `Cmd+S` to `SaveDocument`). Exported shortcuts wire into `src/main.rs` alongside the default `Escape → Back` binding and are recorded in `.lumina-export-manifest.json`. On `Button` and `Menu` items, enable **Show Shortcut Hint** (`show_shortcut_hint`) in the Inspector to render the bound shortcut inline.

## Form validation rules

Input widgets (`TextInput`, `TextArea`, `NumberInput`, `DatePicker`, `Select`, and `Combobox`) expose a **Validation** section in the Inspector. Add one or more `ValidationRule` entries and pick a `ValidationTrigger`:

| Trigger | When Rules Evaluate |
|---|---|
| **On Change** | On every keystroke / value update. |
| **On Blur** *(default)* | When the field loses focus. |
| **On Submit** | When the user submits the form or field. |

Built-in rule types (`ValidationType`):

| Rule | Parameters | Example Default Message |
|---|---|---|
| **Required** | — | `"This field is required"` |
| **Min Length** | `min: usize` | `"Must be at least 3 characters"` |
| **Max Length** | `max: usize` | `"Must be at most 100 characters"` |
| **Pattern (Regex)** | `pattern: String` (evaluated via `regex-lite`) | `"Does not match required format"` |
| **Email** | — | `"Please enter a valid email address"` |
| **URL** | — | `"Please enter a valid URL"` |
| **Range** | `min: f64`, `max: f64` | `"Must be between 0 and 100"` |

Every rule accepts a custom error message, validates live inside **Live Preview**, and lowers cleanly to `lumina_ui::FieldRule` in exported Rust.

## Live Preview

Press <kbd>Cmd+P</kbd> (<kbd>Ctrl+P</kbd>) — or click **Preview** in the toolbar or on any Flow card/edge — to replace editor chrome with an artboard-framed runtime preview:

- Runs a pane-scoped `NavigationStack` with your real screen transitions (`SlidePush`, `Fade`, `None`), overlay presentations (`Modal`, `Sheet`, `Drawer`, `Fullscreen`), and real secondary OS windows for **Window** screens on desktop (auto-launching `open_on_launch` windows and falling back to floating preview frames on WebAssembly).
- On desktop, click the **Pop Out** icon button in the Preview toolbar to detach Live Preview into its own OS window so you can edit on the Canvas and watch Live Preview update side-by-side (click **Dock Back** or close the window to return).
- Evaluates form validation rules, tooltips, toast reactions, and confirmation guards interactively (unbound named handlers can optionally show a fallback `"Event fired: …"` toast controlled under **Preferences → Editor**).
- Mounts an out-of-flow **State Switcher** when the active screen or overlay contains stateful nodes — press <kbd>Alt+S</kbd> to cycle through [Node States](./repeaters-and-states.md#node-states) (`Default`, `loading`, `empty`, `error`, etc.) live without shifting the artboard.
- Lets you test responsive overrides by resizing or switching artboard presets.
- Includes an **A11y** simulation toolbar for keyboard-only **Screen Reader** mode (with live caption bar and opt-in desktop speech), **Reduced Motion**, **High Contrast**, **200% Text**, and whole-artboard GPU **Color Vision** simulation (`Deutan`, `Protan`, `Tritan`) — see [Accessibility & Auditing](./accessibility.md#live-accessibility-simulation).
- Exiting (<kbd>Escape</kbd> or **Exit Preview**) restores your exact workspace mode, active screen, selection, and canvas pan/zoom.
