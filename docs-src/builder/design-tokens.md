+++
title = "Design Tokens & Reactive Theming"
lead = "Bind colors, spacing, radii, typography, shadows, opacity, and materials to named design tokens that propagate across every screen, animate smoothly on theme switches, and export as clean lumina-ui Rust."
meta = ["Token System", "Reactive Propagation", "Batch Edits"]
+++

Instead of duplicating raw hex colors and pixel numbers on individual widgets, Lumina Builder lets you bind widget styles to **named design tokens**. Built-in semantic tokens resolve live from your project's active [Theme](./theme-studio.md), while custom project tokens live on `ProjectTokens` and export as named Rust constants.

## Seven token categories

The token vocabulary unifies six visual domains alongside your project's named materials:

| Category | Built-in Semantic Tokens | Custom Project Tokens | Exported Rust |
|---|---|---|---|
| **Colors** | 19 semantic roles (`primary`, `secondary`, `background`, `surface`, `surface_elevated`, `text`, `text_secondary`, `text_tertiary`, `disabled`, `error`, `success`, `warning`, `border`, `divider`, `focus_ring`, `selection`, `hover_overlay`, `press_overlay`, `row_stripe`) + theme `$palette` swatches | Named `$palette` entries in your theme | `theme.colors().*` (or resolved palette hex) |
| **Spacing** | `xs`, `sm`, `md`, `lg`, `xl`, `xxl` (`Space` scale) | Custom pixel steps (`card-padding`, `section-gap`, …) | `Space::*` or `TOKEN_*` constants |
| **Radii** | `none`, `sm`, `md`, `lg`, `xl`, `full` (`Radius` scale) | Custom radius tokens (`surface-radius`, …) | `Radius::*` or `TOKEN_*` constants |
| **Typography** | All 10 `TextTier` ramp steps (`Display`, `Title`, `Subtitle`, `Heading`, `Subheading`, `Body`, `Control`, `Callout`, `Caption`, `Footnote`) | Theme type-scale overrides | `.tier(TextTier::*)` / `theme.text_style(TextTier::*)` |
| **Shadows** | 6 elevation levels (`shadow-none`, `shadow-xs`, `shadow-sm`, `shadow-md`, `shadow-lg`, `shadow-xl`) | Theme `ShadowScale` overrides | `theme.shadow_preset(ShadowLevel::*)` |
| **Opacity** | Named presets (`opaque`, `muted`, `subtle`, `ghost`, …) | Custom alpha tokens (`scrim`, …) | `TOKEN_*` constants / `subtree_opacity(...)` |
| **Materials** | Built-in optical presets + named project materials ([Materials](./materials.md)) | Authored in the Materials workspace | `Material` presets & generated helpers |

> [!TIP]
> Binding widgets to semantic tokens instead of raw literals makes **Follow OS** (`Light` / `Dark`) switching and built-in theme swaps work automatically across every screen — including the 19 built-in themes and custom `.theme.toml` themes.

## Token Inspector (`Tokens` tab)

Open the **Tokens** tab in the left sidebar of the **Screens** workspace to browse, inspect, and edit every token in your project from one `TreeView`:

- **Visual preview chips & resolved values:** Each token row displays a live preview chip (color swatch, spacing bar, radius corner, shadow elevation, opacity check, or material badge), its current resolved value under the active Light/Dark pole, and its cross-screen usage count.
- **Consumer rows & click-to-reveal:** Expand any token to see every widget referencing it across all screens. Click a consumer row to jump straight to that screen and select the widget.
- **Live canvas propagation outline:** Selecting a token highlights every matching consumer on the active screen with an amber outline on the canvas so you see the exact blast radius before changing a value.
- **Pinned inline editor & quick-bind:** When a token is selected in the tree, the bottom of the Token Inspector lets you edit its value inline — including **Size (px)**, **Line Height**, and **Letter Spacing** on any Typography tier (auto-forking a custom theme if you edit a built-in theme token) — or quick-bind the token directly onto the currently selected widget's matching style slot.
- **Custom tokens:** Create or delete project-scoped custom spacing, radius, and opacity tokens directly in the Token Inspector without leaving **Screens**.

## Binding tokens in the Inspector

In the right-hand **Inspector**, token pickers sit directly inside **Style Overrides** and **Typography**:

- **Colors** (`Background`, `Border Color`, `Text Color`): pick any semantic theme color role, theme `$palette` color, or enter a literal hex value.
- **Spacing** (`Padding`, `Margin`, `Gap`): choose named `Space` steps or custom spacing tokens alongside raw pixel inputs.
- **Corner Radius, Shadow Elevation & Opacity**: bind to `Radius` / custom radius tokens, `ShadowLevel` presets (`None` through `XL`), or opacity tokens.
- **Typography (`Text Tier`)**: bind `Label`, `Button`, `Badge`, and `Chip` controls to a named `TextTier` so size, weight, leading, and tracking follow the active theme's type ramp.

## Single-undo Batch Edits

Expand the **Batch** drawer inside the **Tokens** tab to adjust visual density across the entire project in **one undoable step** (hover any button to see the live impact count before clicking):

- **Tokenize Matching Raw Values:** Scans every screen for literal colors, spacing, radii, and opacities that match a named token in the active theme and converts them to token bindings in one action.
- **Borders (`−1px` / `+1px`):** Tightens or thickens border widths across the project.
- **Radii (`−2px` / `+2px`):** Shifts corner radius tokens and raw radii together.
- **Spacing (`×0.85` / `×1.15`):** Compacts or expands spacing tokens and raw gaps/padding proportionally.
- **Type (`−1px` / `+1px`):** Nudges type-scale sizes uniformly across the ramp.
- **Alpha (`−10%` / `+10%`):** Adjusts opacity tokens across surfaces.

Press <kbd>Cmd+Z</kbd> (<kbd>Ctrl+Z</kbd>) to revert any batch edit cleanly in a single undo step.

## Reactive propagation & smooth transitions

Under the hood, Builder keeps token state in a reactive `Signal`-backed store (`ReactiveTokenStore`) partitioned by category so editing a color or spacing token updates every consumer across all screens and artboards immediately.

When you switch themes, toggle Light/Dark preview poles, or adjust token values, canvas widgets animate smoothly between visual token values via `lumina`'s cross-rebuild `View::style_transition(...)`, driven by your project theme's `motion_profile().transition()`. Enabling [Reduced Motion](./accessibility.md#live-accessibility-simulation) switches those transitions to instant.

## How tokens export to Rust

Exporting (`File → Export`) preserves your semantic token bindings rather than baking raw pixel or hex numbers into `src/ui.rs`:

- Built-in color roles emit `theme.colors().<role>` so the compiled app adapts automatically when the user switches Light/Dark mode or swaps themes at runtime.
- Named spacing, radius, shadow, and typography tokens emit `Space::*`, `Radius::*`, `theme.shadow_preset(ShadowLevel::*)`, and `TextTier::*`.
- Custom project tokens emit clean top-level `const TOKEN_<NAME>: f32 = ...;` definitions in `src/ui.rs`, keeping generated code idiomatic and `rustfmt`-clean.
