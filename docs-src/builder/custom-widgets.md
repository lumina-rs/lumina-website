+++
title = "Custom Widgets & Slots"
lead = "Integrate your own Rust widgets into Builder's Palette, Inspector, and code generator via JSON manifests — or drop manifest-less Slots for quick hand-written escape hatches."
meta = ["Extensibility", "widgets/*.json", "src/slots.rs"]
+++

Built-in widgets cover standard application UI, but real apps almost always include domain-specific components — a candlestick chart, waveform timeline, 3D viewport, or proprietary map control. Lumina Builder supports two complementary integration paths depending on how much Inspector control you want.

## Two ways to embed custom Rust widgets

| Approach | How It Works | Best For |
|---|---|---|
| **Manifested Custom Widget** (`<project>/widgets/*.json`) | Declare the widget's name, typed properties, optional preview image, and Rust constructor in JSON. Appears in the Palette under **Custom**, gets typed Inspector editors, and exports as direct builder-pattern Rust calls. | Reusable library widgets, design-system components, charts/visualizers with configurable knobs. |
| **Slot** (no matching manifest) | Place a `Custom` widget with any `type_name` that has no `.json` manifest. Exports as `crate::slots::<snake_name>(state)` into a user-owned `src/slots.rs` file. | One-off complex regions, fast prototyping, or hand-coded subtrees that don't need Inspector properties. |

## Manifested custom widgets (`widgets/*.json`)

On desktop, Builder automatically watches `<project_dir>/widgets/*.json` (relative to your saved `.lumina` file) and hot-reloads whenever you add, edit, or delete a manifest.

### Complete manifest example

Save this as `<project_dir>/widgets/CandlestickChart.json`:

```json
{
  "name": "CandlestickChart",
  "constructor": "my_chart_lib::candlestick",
  "constructor_args": ["&state.prices"],
  "preview": "assets/candlestick-preview.png",
  "properties": {
    "candle_width": {
      "type": "f32",
      "default": 8.0,
      "min": 2.0,
      "max": 32.0,
      "step": 1.0
    },
    "show_volume": {
      "type": "bool",
      "default": true
    },
    "theme": {
      "type": "enum",
      "options": ["Dark", "Light", "Monochrome"],
      "default": "Dark",
      "rust_type": "my_chart_lib::ChartTheme"
    },
    "symbol": {
      "type": "String",
      "default": "ETH-USD"
    }
  }
}
```

### Top-level manifest schema

| Field | Required | Type | Description |
|---|---|---|---|
| `name` | Yes | `string` | Display name in the Palette and `type_name` stored on `Widget::Custom`. Must be non-empty. |
| `constructor` | Yes | `string` | Rust function path called on export (e.g., `my_chart_lib::candlestick`). Must be non-empty. |
| `constructor_args` | No | `string[]` | Raw Rust argument expressions passed inside `constructor(...)` (e.g., `["&state.prices"]`). Defaults to empty `[]`. |
| `preview` | No | `string` | Relative path (from project directory) to a PNG/SVG preview image drawn inside the widget's canvas frame. |
| `properties` | No | `object` | Map of property name → `CustomPropDef` exposed in the Inspector and emitted as chained `.prop(value)` builder calls. |

### Supported property types (`CustomPropDef`)

| `"type"` Value | Alias | Inspector Control | Exported Rust Value |
|---|---|---|---|
| `"f32"` | `"number"` | `NumberInput` (honors optional `default`, `min`, `max`, `step`) | Floating-point literal (e.g., `8.0`) |
| `"bool"` | — | `Checkbox` (optional `default`) | `true` / `false` |
| `"enum"` | — | `Select` dropdown (`options`, optional `default`, optional `rust_type`) | If `rust_type` is set: `ChartTheme::Dark` (PascalCase variant). Otherwise: string literal `"Dark"`. |
| `"String"` | `"string"` | `TextInput` (optional `default`) | Quoted string literal `"ETH-USD"` |

Manifested custom widget properties also support **Repeater data binding** when placed inside a [Repeater template](./repeaters-and-states.md#repeaters-data-binding).

### Generated Rust output for a manifested widget

The example manifest above exports inside `src/ui.rs` as:

```rust
my_chart_lib::candlestick(&state.prices)
    .candle_width(8.0)
    .show_volume(true)
    .symbol("ETH-USD")
    .theme(my_chart_lib::ChartTheme::Dark)
    .build()
```

Add `my_chart_lib` to your user-owned `Cargo.toml` once; Builder never overwrites your dependencies.

> [!NOTE]
> If a `.json` file under `widgets/` is malformed or missing `name` / `constructor`, Builder skips that file without failing project load and records the parse error so you can fix it and let hot-reload pick it up.

## Manifest-less Slots (`src/slots.rs`)

When you place a `Custom` widget whose `type_name` has no matching file in `widgets/*.json` (for example, `LiveAudioSpectrum`), Builder treats it as a **Slot**:

- On export, `src/ui.rs` emits `crate::slots::live_audio_spectrum(state)`.
- On the first export containing slots, Builder scaffolds a user-owned **`src/slots.rs`** file with stub functions returning a placeholder `View`:

```rust
use lumina::View;
use lumina_ui::layout::label;

use crate::app::AppState;

pub fn live_audio_spectrum(_state: &AppState) -> View {
    label("LiveAudioSpectrum slot").build()
}
```

- Like `src/app.rs`, **`src/slots.rs` is never overwritten on re-export.** When you add or remove slots in Builder, `.lumina-export-manifest.json` reports the added or unused slot functions so you can update `src/slots.rs` safely.
- **Custom GPU viewports (`foreign_viewport` / `GpuCanvas`):** Register external `wgpu` textures, grab `ctx.foreign_textures()` / `ctx.device_arc()` / `ctx.queue_arc()`, and attach `ctx.on_pre_render(...)` inside user-owned `pub fn on_setup(state: &AppState, ctx: &mut SetupContext)` in `src/app.rs`, store the resulting `ForeignTextureId` or `GpuCanvas` handle on `AppState`, and render `foreign_viewport(id).on_input(...)` inside your `src/slots.rs` function — re-exporting layout edits never touches your GPU setup.
