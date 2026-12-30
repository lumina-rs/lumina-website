+++
title = "Accessibility & Auditing"
lead = "Inspect screen reader announcements, visualize keyboard focus order, simulate color vision and low-vision modes on the live GPU canvas, and export WCAG AA/AAA audit reports in the editor or CI."
meta = ["WCAG AA / AAA", "Simulation", "Headless CI"]
+++

Lumina ships native **AccessKit** (desktop) and **ARIA** (web) accessibility trees directly from `View` metadata. Lumina Builder puts the full accessibility loop inside the editor so you can author semantic metadata, catch contrast and focus issues while laying out screens, test assistive workflows in Live Preview, and gate regressions in CI.

## Authoring accessibility metadata in the Inspector

Select any widget and expand the **Accessibility** section in the right-hand Inspector.

### Live Screen Reader Announcement Preview

At the top of the section, Builder synthesizes the phrase a screen reader (VoiceOver, NVDA, Orca) will announce for the selected widget based on its widget type, label, role, states (`checked`, `disabled`, `required`, slider value), description, and bound keyboard shortcut — for example:

```text
"Settings, button · Open workspace settings · ⌘,"
```

Widgets that require an accessible name or interactive role (such as an unlabeled `IconButton` or a clickable `Panel`) surface an inline warning directly in the preview.

### Editable fields & exported Rust

| Inspector Field | Purpose | Exported `View` Modifier |
|---|---|---|
| **Accessible Name** (`label`) | Explicit spoken name overriding or supplementing visible text (required for icon-only controls). | `.label("...")` |
| **Semantic Role** (`role`) | Overrides the default widget role (`Button`, `Link`, `Heading1`, `Heading2`, `Heading3`, `Group`, `Navigation`, `Main`, `Search`, `Alert`, `Status`, `Image`, `List`, `Dialog`). | `.role(Role::...)` |
| **Description** (`description`) | Extended hint read after the name and role (for example, format requirements or secondary context). | `.a11y_description("...")` |
| **Decorative (Hide from Screen Readers)** (`hidden`) | Excludes purely decorative icons, dividers, or illustrations from the accessibility tree. | `.a11y_hidden(true)` |
| **Keyboard Focusable** (`focusable`) | Adds non-standard interactive containers (such as a clickable card `Panel`) to the Tab ring. Automatically enabled when an interactive role is chosen. | `.focusable(true)` |

Empty accessibility fields are omitted from both `.lumina` project files and generated `src/ui.rs` code so standard widgets stay concise.

## Keyboard Navigation Overlay (<kbd>Shift+T</kbd>)

Press <kbd>Shift+T</kbd> — or choose **View → Show Keyboard Navigation Overlay** — to inspect the screen's Tab ring directly on the canvas:

- **Numbered Tab-stop badges:** Every focusable widget receives its 1-based Tab order badge. Composite widgets append a directional indicator (`↔` for horizontal arrow-key groups like `Tabs`, `MenuBar`, and `Breadcrumb`; `↕` for vertical groups like `Table`, `TreeView`, `ListView`, `Menu`, and `RadioGroup`), and widgets inside repeaters show `↻`.
- **Sequential path & reading-order backtracks:** Connectors trace the Tab order from stop to stop. Segments that jump backward against reading order highlight in dashed amber so layout-vs-DOM mismatches stand out immediately.
- **Selected Screen Reader callout:** Selecting a focus stop shows a live `SR` announcement pill beside the control (automatically positioned to avoid adjacent numbered badges) and updates the readout in the floating step-through HUD at the bottom of the canvas.
- **Step-through HUD:** Step backward or forward through the Tab ring (**Prev** / **Next**), jump straight to reading-order backtracks, inspect overlay focus-trap status (`Modal`, `Sheet`, `Drawer`, `Fullscreen`), or open the full **Audit Report**.

## Live Accessibility Simulation

Builder includes live simulation modes for testing how screens behave under assistive technologies, visual impairments, and OS user preferences — without altering your project file.

### Canvas simulation (**View** menu)

Toggle canvas-wide simulation modes from the **View** menu (active modes appear as a dismissible pill in the bottom status bar):

- **Simulate High Contrast** — swaps the artboard to `HighContrastTheme` (light or dark pole) to verify borders, focus outlines, and token separation.
- **Simulate Large Text (200%)** — scales the project's type ramp and explicit node `font_size` overrides to 200% so fixed-height clipping and cramped buttons show up immediately.
- **Color Vision** — cycles **Normal Vision**, **Deuteranopia** (red-green, M-cone), **Protanopia** (red-green, L-cone), and **Tritanopia** (blue-yellow, S-cone) using a whole-artboard linear-RGB GPU `ColorMatrix` filter. Every pixel inside the artboard — theme tokens, badges, gradients, materials, icons, and raster images — is filtered in one pass while Builder's own chrome stays untouched.
- **Preview Locale &amp; Pseudolocalize (+35%)** — override the artboard locale live (automatically flipping RTL layout for Arabic, Hebrew, and Persian, rendering 15 ICU4X calendar systems in `Calendar`/`DatePicker`, and resolving `"i18n:<key>"` bindings from the project's Fluent catalog) or enable **Pseudolocalize (+35%)** to expand localized and static copy with accented characters and brackets so clipping and truncation jump out immediately. Use **Edit Translations…** in the Screen Inspector to edit multi-locale `.ftl` bundles with syntax highlighting, a side-by-side read-only source reference pane, bulk string extraction, `.ftl` folder import/export, live parse diagnostics, one-click globe localization in the Widget Inspector, and automatic Design Lint missing-translation checks.

### Live Preview simulation (**A11y** bar)

Inside [Live Preview](./events-and-reactions.md#live-preview) (<kbd>Cmd+P</kbd> / <kbd>Ctrl+P</kbd>), click **A11y** in the top HUD to open the secondary **Accessibility Simulation** bar:

| Control | What It Simulates |
|---|---|
| **Screen Reader** | Enables a keyboard-only pointer shield over the artboard, renders a high-visibility focus ring around the active control, and opens a dark VoiceOver/NVDA-style live caption bar below the artboard with **Prev** / **Next** / **Activate** controls, an announcement **Log**, and opt-in desktop **Audio** speech (`say` on macOS, `spd-say` on Linux, SAPI on Windows). |
| **Reduced Motion** | Sets `MotionPreference::Reduce` for the duration of preview (restored automatically on exit), switches screen transitions to `NavTransition::None`, and freezes animated spinners into a static indicator. |
| **High Contrast** | Renders the interactive preview with `HighContrastTheme` matching the active Light/Dark appearance toggle. |
| **200% Text** | Scales typography to 200% live inside the running preview so you can test scrolling, wrapping, and form overflow interactively. |
| **Vision** (`Normal` / `Deutan` / `Protan` / `Tritan`) | Applies the whole-artboard linear-RGB GPU `ColorMatrix` filter live across every screen, transition, and overlay in Preview. |

Click **Reset** on the right end of the bar to clear all active simulation modes at once.

## WCAG AA / AAA Design Lint rules

Alongside the core [Design Lint](./screens-and-layout.md#design-lint) checks, Builder continuously evaluates accessibility rules across your screens and both Light/Dark poles when **Follow OS** is active:

- **WCAG AA & AAA Text Contrast:** Evaluates normal and large text against `4.5:1` / `3:1` (AA) and `7:1` / `4.5:1` (AAA) thresholds, offering one-click **Fix Contrast**.
- **Color-Blind Contrast:** Simulates foreground/background color pairs through Deuteranopia, Protanopia, and Tritanopia linear-RGB matrices to catch hue pairs that collapse for color-blind users.
- **Missing Accessible Label:** Flags icon-only controls (`IconButton`), images, and unlabeled interactive widgets — with a one-click fix to seed an accessible label.
- **Missing Semantic Role:** Flags clickable non-semantic containers (`Panel` / `VStack` / `HStack` with `on_click`) that lack an interactive role — with a one-click **Set Button Role** fix.
- **Mouse-Only Interaction:** Flags pointer-triggered containers that are not keyboard-focusable — with a one-click **Make Keyboard Focusable** fix.
- **Focus-Order Backtracks:** Detects Tab transitions that move backward against visual reading order using live measured layout bounds.

## Accessibility Audit Report

Open the full **Accessibility Audit Report** modal from **View → Accessibility Audit Report...**, the **A11y Report** button in the Design Lint drawer, or **Audit Report** in the Focus Overlay HUD:

- **WCAG AA / AAA toggle:** Switch conformance target live and see pass/warning/fail counts and overall pass-rate update immediately.
- **Failure-first review:** Filter by status (`All`, `Failures`, `Warnings`, `Passed`) or category (`Contrast`, `Color Vision`, `Screen Reader`, `Keyboard`, `Touch Target`, `Motion`). Click **Show me** on any row to close the modal, switch to that screen, and select the offending widget on the canvas.
- **Export reports:** Save a standalone **HTML5** report, export a compressed vector **PDF 1.7** document (powered by `lumina::pdf` with full Unicode and searchable text, available on both desktop and WebAssembly), or **Copy JSON** for archiving or diffing as a CI baseline.

## Headless CI auditing (`lumina-builder audit`)

Run the exact same accessibility audit — including headless Taffy layout measurement for touch targets and focus-order backtracks — in CI without opening a window:

```bash
lumina-builder audit path/to/app.lumina \
  --level aa \
  --fail-on fail \
  --format html \
  --output target/a11y-report.html
```

You can also pass a project directory containing a `.lumina` file instead of the full file path.

### CLI options

| Flag | Values / Default | Purpose |
|---|---|---|
| `--level` | `aa` *(default)*, `aaa` | Target WCAG conformance level. |
| `--fail-on` | `fail` *(default)*, `warning` | Minimum severity that causes exit code `1`. |
| `--format` | `text` *(default)*, `json`, `html`, `pdf` | Report output format. |
| `--output`, `-o` | `<path>` | Write report to a file instead of stdout (required for `pdf`). |
| `--baseline` | `<report.json>` | Compare against a previously saved JSON audit report and fail (`1`) **only** on newly introduced regressions. |

### Exit codes

| Code | Meaning |
|---|---|
| `0` | Audit passed the threshold (or introduced no new regressions against `--baseline`). |
| `1` | Audit failed the `--fail-on` threshold or regressed relative to `--baseline`. |
| `2` | Invalid CLI arguments or project load error. |

### Baseline regression gating example

```bash
# 1. Capture an initial baseline once
lumina-builder audit taskflow.lumina --format json --output a11y-baseline.json

# 2. Gate pull requests on zero new AA/AAA regressions
lumina-builder audit taskflow.lumina --level aaa --baseline a11y-baseline.json
```
