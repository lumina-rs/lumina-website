+++
title = "Repeaters & Node States"
lead = "Design dynamic lists with typed sample data and item bindings, and author alternate UI states (loading, empty, error) that export to type-safe Rust enums on UiState."
meta = ["Dynamic UI", "Codegen"]
+++

Static screens only get you halfway to a real application. Builder handles the two most common dynamic UI patterns — **repeating collections** and **stateful regions** — natively in the description format and Rust code generator.

## Repeaters & data binding

Any container (`VStack`, `HStack`, `ScrollView`, `Panel`) can be turned into a **Repeater** (`RepeaterBinding`) in the Inspector. Children placed inside a repeater container act as a **template** — you design the row or card once, and Builder repeats it at both design time and runtime.

### Configuring a repeater

| Field | Purpose | Example |
|---|---|---|
| `collection` | Rust path on `AppState` to the iterable collection. | `state.tasks` |
| `item_var` | Loop variable name used in bindings and generated Rust (defaults to `item`). | `task` |
| `key` *(optional)* | Unique identity field on each item for efficient diffing. | `id` |
| `sample_count` | Number of template copies rendered on canvas when no sample JSON is set (defaults to `3`). | `4` |
| `sample_data` *(optional)* | JSON array of sample items used to populate live canvas previews. | `[{"id": 1, "title": "Ship v1"}]` |

Example `sample_data` JSON for a task list repeater:

```json
[
  { "id": 1, "title": "Audit GPU damage rects", "status": "In Progress" },
  { "id": 2, "title": "Publish crates to crates.io", "status": "Queued" },
  { "id": 3, "title": "Write Builder manual", "status": "Done" }
]
```

### Binding descendant properties (`item.*`)

Inside a repeater template, widget properties can switch from static values to **bound paths** referencing fields on the loop variable (for example, `item.title`, `item.status`, or a nested path like `item.author.name`):

- **On the canvas:** Builder resolves each bound property against the matching entry in `sample_data` (falling back to numbered placeholders like `"Item 1"`, `"Item 2"` if `sample_count` exceeds `sample_data.len()`).
- **In exported Rust:** For any `state.<collection>` repeater, Builder scaffolds `pub <collection>: Signal<Vec<Item>>` on `AppState` (deriving `#[derive(Clone, PartialEq)]` on plain-value item structs so `.update(...)` and `.set(...)` work immediately) and emits `state.<collection>.get().into_iter()` (or `.iter()` for multi-child templates and custom iterables) in `src/ui.rs`, wrapping each item in `component(...)` with a stable, globally unique key (`<screen>.<item>.<key>` when `key` is set, `<screen>.<item>.{idx}` otherwise, composed for nested repeaters). Mutating a per-item signal (such as a row's `Toggle`, `TextFieldState`, or custom `Signal`) patches only that row via `ViewTree::patch_subtree` without rebuilding sibling rows or the parent screen. Custom iterable expressions (such as `state.filtered_tasks()`) emit `.iter()` with the same `component(...)` wrapping.

### Passing item arguments from template events

When a button or control inside a repeater fires a **Named Handler** (such as a `"Delete"` button inside a task row), add `item_args` to the event binding (for example, `item.id`). Codegen forwards those arguments into your handler signature in `src/app.rs` so you know *which* row was clicked:

```rust
pub fn delete_task(state: &AppState, item_id: i64) {
    state.tasks.update(|tasks| tasks.retain(|t| t.id != item_id));
}
```

> [!WARNING]
> Nested repeaters multiply the total preview count on the canvas. Builder enforces a hard cap of `10,000` previewed widgets per screen (`MAX_PREVIEW_WIDGETS`) so a large `sample_count` inside nested repeaters can never freeze rendering.

## Node states

A region of your UI often needs completely different visual structure depending on runtime state — for example, a data panel that shows a `Spinner` while **loading**, an illustration and CTA when **empty**, a retry banner on **error**, and the real table by **default**.

Instead of duplicating entire screens or stacking invisible containers, attach **Node States** (`WidgetNode::states`) directly to any container or widget in the Inspector:

1. The widget as originally designed is its **Default** state.
2. Add named states such as `loading`, `empty`, or `error`. Each named state stores a complete alternate `WidgetNode` subtree.
3. Switch between states in the Inspector to design and preview each variant in place on the canvas, or press <kbd>Alt+S</kbd> inside [Live Preview](./events-and-reactions.md#live-preview) to cycle stateful nodes interactively using the out-of-flow state switcher.

### What Node States export to Rust

For every node that defines at least one named state, codegen generates:

1. A dedicated Rust enum in `src/ui.rs` named after the node (for example, `TaskListState` with variants `Default`, `Empty`, `Error`, `Loading`).
2. A reactive `Signal<TaskListState>` field on `UiState` (for example, `state.ui.task_list_state`), initialized to `Default`.
3. A `match` expression in `view()` rendering the active state's subtree.

Switching states from your logic in `src/app.rs` is a single signal write:

```rust
pub fn refresh_tasks(state: &AppState) {
    state.ui.task_list_state.set(crate::ui::TaskListState::Loading);
    // Kick off async/background fetch and set Default or Error when done...
}
```

Node state enums and their `UiState` field names are also tracked in `.lumina-export-manifest.json`, so renaming or removing a state reports the exact change on re-export.
