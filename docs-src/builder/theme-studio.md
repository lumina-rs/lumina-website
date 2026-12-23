+++
title = "Theme Studio"
lead = "Shape your app's visual language progressively from macro DNA sliders down to semantic tokens and per-widget overrides, with live WCAG AA contrast health and .theme.toml export."
meta = ["Workspace 3 of 5", "Theming & Accessibility"]
+++

The **Theme** workspace lets you design and verify your application's entire look without editing raw style maps by hand. Because Builder's own chrome stays in the **Studio** theme, you can inspect light, dark, high-contrast, or experimental app themes without losing legibility in the editor.

## Built-in themes & auto-forking

The left sidebar lists 19 built-in themes covering modern, classic desktop, and WCAG AAA high-contrast baselines:

- **Modern:** `Frosted` (light glass), `Obsidian` (dark vibrancy), `Glass Light`, `Glass Dark` (measured backdrop-blurred glass), `Default` (neutral light), `Ember` (warm dark with amber accent), `Solstice` (deep indigo dark)
- **Desktop & Classic:** `Windows 11 Light`, `Windows 11 Dark` (Fluent 2 / WinUI 3), `Breeze Light`, `Breeze Dark` (KDE Plasma), `Adwaita Light`, `Adwaita Dark` (GNOME / libadwaita), `Aqua`, `Aqua Graphite`, `Vista`, `Vista Graphite`
- **Accessible AAA (7:1+):** `High Contrast`, `High Contrast Dark`

Built-in themes are read-only starting points. The moment you adjust any control on the right, Builder **auto-forks** a project custom theme (`AppTheme::Custom`) so you can iterate freely without mutating the built-in presets.

### Single vs. Follow OS appearance (`AppearanceMode`)

At the top of the left sidebar, choose how your exported app handles OS light/dark settings:

- **Single:** Pins the app to one chosen theme (and locks the renderer's `ColorScheme` override to match), ignoring the OS light/dark setting.
- **Follow OS (`Adaptive`):** Pairs a Light theme and a Dark theme (`ThemeContext::new(light, dark)`), switching automatically when the user toggles system appearance. Built-in theme families (`Glass`, `Windows 11`, `Breeze`, `Adwaita`, `High Contrast`) stay paired automatically when picked, choosing a dark theme routes to the Dark slot, and your active Light/Dark preview pole stays shared across Theme Studio, the Screens canvas, and Live Preview.

### High Contrast mode (`HighContrastMode`)

Below the appearance selector, choose how your exported app responds when the OS requests Increased Contrast:

- **Built-in (default):** Wires `ThemeContext::with_high_contrast` to `lumina-ui`'s WCAG AAA `HighContrastTheme`.
- **Custom:** Adds a **Standard / High Contrast** layer switcher in Theme Studio so you can author dedicated high-contrast overrides, checks Contrast Health against **WCAG AAA** ratios (`7:1` / `4.5:1` / `3:1`), and exports `src/theme_hc.{toml,json}` (plus `src/theme_hc_dark.{toml,json}` when Adaptive).
- **Off:** Keeps the regular theme active under OS Increased Contrast.

## Progressive customization: DNA → Tokens → Widgets

The right-hand editor is organized from broadest to finest control. Work left to right and drop into a deeper tab only when a macro control isn't specific enough:

1. **DNA:** Macro sliders that move the whole visual system coherently — primary accent hue, surface polarity, corner radius scale, **Rhythm & Typography** (UI and monospace font families, OpenType `zero`/`liga` toggles and extra feature tags, spacing density, type scale), and spring motion feel.
2. **Tokens:** Direct editing of the semantic color matrix (`background`, `surface`, `primary`, `text`, `text_secondary`, `border`, status colors) and typography/spacing scales. To inspect token consumers across screens, edit per-tier size/line-height/letter-spacing, bind custom tokens onto individual widgets, or run single-undo batch edits, see [Design Tokens & Reactive Theming](./design-tokens.md).
3. **Widgets:** Targeted per-widget overrides (buttons, inputs, panels, tabs, checkboxes, sliders) when one control family needs bespoke treatment beyond token inheritance.

## Verification tools on the center stage

The center viewport provides four live inspection modes:

- **Specimen:** A dense stress-test gallery rendering buttons, inputs, toggles, badges, tables, menus, alerts, and a **Typography Ramp & Geometry Ruler** (including per-tier tracking, tabular numerals `tnum`, OpenType features, and live monospace preview) so you spot contrast, spacing, or typography issues immediately. Clicking any specimen control opens a sticky **Token Provenance** banner showing the driving semantic role and widget slot count, with **Edit Token** and **Override `<Widget>`** jump buttons.
- **Current Screen:** Renders your actual active project screen under the edited theme in real time.
- **Split Diff:** Compare your custom theme against any built-in reference using either an interactive **Curtain wipe** slider or **Side-by-Side** view.
- **TOML / JSON Drawer:** Inspect or copy the exact serialized `.theme.toml` or `.theme.json` document generated from your edits.

> [!TIP]
> Toggle **Preview on Builder** to temporarily apply your theme to Builder's own window chrome — an effective way to test long-session eye comfort across dense panels and text inputs.

## WCAG AA / AAA Contrast Health & Auto-Fix

A collapsible **Contrast Health** header at the top of the right-hand inspector checks foreground/background token pairs against WCAG AA ratios (or **WCAG AAA** when editing a Custom High Contrast layer) on every edit.

- Passing pairs report green (`8/8 AA` / `AAA`); any text, muted label, focus ring, or button foreground that drops below threshold is flagged immediately with its measured ratio.
- Click **Fix** on any failing row (hover for a tooltip explaining which token or widget override will change) to nudge the offending color back above the target threshold while staying as close as possible to your chosen hue.

## Exporting and sharing custom themes

Custom themes serialize as plain `.theme.toml` or `.theme.json` files (`ThemeFileFormat`). When you export your project:

- Builder writes your custom theme to `src/theme.toml` (or `src/theme.json`) inside the exported crate — plus `src/theme_dark.{toml,json}` for Adaptive custom themes, and `src/theme_hc.{toml,json}` / `src/theme_hc_dark.{toml,json}` when **Custom High Contrast** is enabled — and loads them in `src/main.rs` before the first frame.
- You can also import an existing `.theme.toml` / `.theme.json` file from disk on the left sidebar to share one visual system across multiple Lumina apps.
