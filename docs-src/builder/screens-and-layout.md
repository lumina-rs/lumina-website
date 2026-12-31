+++
title = "Screens & Layout"
lead = "Compose widget trees on a live artboard canvas, manage layers and assets, configure responsive breakpoints, and fine-tune every property in the Inspector."
meta = ["Workspace 1 of 5", "Canvas & Inspector"]
+++

The **Screens** workspace is where you spend most of your design time. It splits into three zones:

- **Left sidebar:** Resizable **Screens** list, **Layers** hierarchy tree, and a tabbed browser for the **Widget Palette**, **Icons**, **Assets**, and **[Tokens](./design-tokens.md)**.
- **Center stage:** Pannable, zoomable artboard canvas rendering the active screen under your app theme.
- **Right sidebar:** Context-sensitive **Inspector** (shows screen/artboard/breakpoint settings when nothing is selected, or the selected widget's properties, style overrides, material, tooltip, validation, states, and events).

## Canvas navigation & selection

- **Select & multi-select:** Click a widget on the canvas or in Layers. Hold <kbd>Shift</kbd> and click to add or remove items from the selection, or drag across empty canvas space for marquee selection.
- **Pan:** Hold <kbd>Space</kbd> and drag, or press <kbd>H</kbd> to switch to the Hand tool (<kbd>V</kbd> returns to Select).
- **Zoom:** Trackpad pinch or scroll-zoom anchors under the cursor (plain mouse-wheel zoom can also be toggled under **Preferences → Editor**). Mouse-wheel zoom snaps to clean round stops (`10%` through `500%`). Use <kbd>Cmd+0</kbd> / <kbd>Ctrl+0</kbd> to Zoom to Fit, <kbd>Cmd+Alt+0</kbd> / <kbd>Ctrl+Alt+0</kbd> for Zoom to 100%, and <kbd>Cmd+Alt+F</kbd> / <kbd>Ctrl+Alt+F</kbd> to Zoom to Selection. (<kbd>Cmd+1</kbd> through <kbd>Cmd+5</kbd> switch between the five workspaces.)
- **Pasteboard grid:** Press <kbd>Shift+G</kbd> to toggle the canvas pasteboard grid; adjust grid spacing (`8–64 px`, default `24`) and artboard resize snapping in **Preferences → Editor**.
- **Quick restructuring:**
  - <kbd>Cmd+G</kbd> / <kbd>Ctrl+G</kbd> wraps selected widget(s) in a new `VStack`.
  - <kbd>Cmd+Shift+G</kbd> / <kbd>Ctrl+Shift+G</kbd> unwraps a container, promoting its children into its parent.
  - <kbd>Cmd+D</kbd> / <kbd>Ctrl+D</kbd> duplicates the selection as an adjacent sibling with fresh node IDs.
  - <kbd>Cmd+K</kbd> / <kbd>Ctrl+K</kbd> opens the unified **Command Palette** to fuzzy-search every action, switch screens, launch a **Starter Template**, or insert any widget.
  - <kbd>Cmd+F</kbd> / <kbd>Ctrl+F</kbd> searches screens, widgets, and events across the project.
- **Layers drag-to-reorder & reparent:** Drag any unlocked non-root row in the **Layers** tree onto a sibling to reorder in place, drop onto any container (or slotted component instance) to reparent and auto-expand it, or drag widgets straight from the **Widget Palette** onto any Layers row.

### Naming, locking, and hiding nodes

Every `WidgetNode` supports three organizational flags in the Layers tree and Inspector:

- **Name:** Optional display label shown in Layers, used to derive cleaner Rust identifiers in `UiState` and accessibility labels.
- **Locked:** Prevents accidental selection, dragging, or deletion on the canvas (still exports normally).
- **Hidden:** Hides the widget on the canvas during editing (still exists in the project and can also be overridden per responsive size class).

## Widget Palette catalog

Builder ships 46 built-in widgets plus a `Repeater` preset grouped across nine categories, alongside your project's reusable components, four curated **Starter Templates** (**File → New from Template** or the Welcome dialog), and custom widgets:

| Category | Widgets |
|---|---|
| **Layout** | `VStack`, `HStack`, `ZStack`, `Spacer`, `Divider`, `RouteOutlet`, `ComponentSlot` |
| **Containers** | `ScrollView`, `SplitView`, `Panel` |
| **Input** | `Button`, `Checkbox`, `Toggle`, `RadioGroup`, `SegmentedControl` (with per-option icons & icon-only mode), `Slider`, `TextInput` (password masking, reveal toggle, clearable, leading icon, spell check), `TextArea`, `NumberInput`, `ColorPicker`, `DatePicker`, `Calendar`, `Select`, `Combobox` |
| **Display** | `Label`, `Image`, `Icon`, `Tabs`, `ProgressBar` (determinate & indeterminate), `Badge`, `Chip` |
| **Data** | `Table` (striped rows, sortable & resizable columns), `TreeView`, `ListView`, `Repeater` |
| **Compound** | `RichLabel`, `IconButton`, `Menu` |
| **Navigation** | `Breadcrumb`, `MenuBar` |
| **Chrome** | `Toolbar`, `StatusBar` |
| **Feedback** | `Spinner`, `Alert`, `EmptyState`, `ErrorState`, `Skeleton` |
| **Custom** | Manifested widgets from `<project>/widgets/*.json` and manifest-less Slots ([Custom Widgets & Slots](./custom-widgets.md)) |

> [!NOTE]
> `Toast` and `Dialog` are intentionally absent from the Widget Palette because they are ephemeral, event-driven UI rather than static canvas nodes. Configure them under **Events** as [Toast Reactions and Confirmation Guards](./events-and-reactions.md#toast-reactions), or design custom-content dialogs as [Overlay Screens](./flow-and-navigation.md#overlay-screens).

## Artboards & device presets

Each screen renders inside one or more **Artboards** sized in logical points. With no widget selected (or from the View menu):

- Choose from built-in **Phone**, **Tablet**, and **Desktop** presets (such as the quick `Desktop 880×620` preset) or define **Custom** presets for your target hardware.
- Press <kbd>Shift+R</kbd> to cycle artboard size presets, or <kbd>Cmd+Shift+R</kbd> (<kbd>Ctrl+Shift+R</kbd>) to flip portrait/landscape orientation.
- Choose **View → Fit Artboard to Content** to size the frame tightly around its widget tree.
- Toggle **Transparent window** in the Screen Inspector to preview translucent/glass layouts over a transparency checkerboard in Canvas and Live Preview and emit `AppBuilder::transparent(true)` (plus a transparent `index.html` backdrop on Web).

## Responsive breakpoints and overrides

Builder mirrors `lumina-ui`'s three width-based **Size Classes** (`lumina_ui::SizeClass`):

| Size Class | Default Width Range | Typical Target |
|---|---|---|
| **Compact** | `< 600 px` | Phone portrait, narrow sidebar window |
| **Regular** | `600 – 1023 px` | Tablet, half-screen desktop |
| **Expanded** | `≥ 1024 px` | Full desktop window |

You can customize the `compact` and `expanded` thresholds at the project level in the Inspector's **Breakpoints** section.

When editing a widget while viewing a Compact, Regular, or Expanded artboard, you can record sparse per-size-class **Responsive Overrides** (`ResponsiveOverride`) on top of the node's base settings:

- **Visibility (`hidden`):** Show or hide sidebars, captions, or secondary actions at specific widths.
- **Direction (`StackDirection`):** Flip a `VStack` ↔ `HStack` (or a `SplitView` / `Divider` axis) automatically when space narrows.
- **Gap & Split Ratio:** Tighten spacing or adjust `SplitView` proportions on smaller screens.
- **Style overrides & control size:** Override padding, width/height, flex rules, `control_size` (`Small`, `Regular`, `Large`), or typography per size class.

Exported Rust lowers responsive overrides directly onto `lumina-ui`'s reactive `SizeClass`, so resizing the compiled app switches layouts smoothly at runtime.

## Style overrides & materials in the Inspector

Every widget inherits defaults from the active [Theme](./theme-studio.md). When a specific node needs a visual adjustment, expand **Style Overrides** (`NodeStyle`) in the Inspector to override dimensions (`width`, `height`, and `flex_basis` with `Auto`, `Pixels`, `%`, **Fit Content**, **Min Content**, and **Max Content**, plus `min`/`max` bounds), `padding`, `margin`, `flex_grow`/`flex_shrink`/`flex_basis`, container line wrapping (**Wrap**: `No Wrap`, `Wrap`, `Wrap Reverse`, `Balance`, `Balance Reverse`), `background`, `corner_radius`, `shadow` elevation, per-edge `border` widths and colors (`BorderColors`), `opacity`, text overrides (`text_tier`, `font_size`, `font_weight`, `letter_spacing`, `monospace`, `tabular_nums`, and OpenType **Variable Font Axes** `font_variations` such as Weight, Width, Slant, Optical Size, and Grade), `disabled` state, `control_size` (`Small`, `Regular`, `Large` — applies to individual controls or cascades across container subtrees via `with_control_size(...)`), and alignment — or bind any of those properties to named [Design Tokens](./design-tokens.md) so theme changes propagate automatically. `TextInput` and `TextArea` nodes also expose a **Spell Check** toggle in their Properties inspector for native OS spell-checking and right-click suggestions in Live Preview and exported Rust apps.

For panels and cards that need optical surfaces (frosted glass, acrylic, brushed metal, refractive lenses), pick a built-in preset or named project material right in the Inspector's **Material** picker, or click through to the [Materials](./materials.md) workspace to author one on the live GPU stage.

For shaped cutouts, soft vignettes, or faded container edges, attach a raster **Texture Mask** (`NodeStyle::texture_mask`) inside the Inspector's **Visual** section on any widget or container subtree. Pick a PNG, WebP, GIF, or JPEG file (or type a project-relative path) and configure **Mask Fit** (`Fill`, `Cover`, `Contain`, `None (1:1)`), **Mask Mode** (`Alpha` or CSS Rec. 709 `Luminance`), **Invert Mask**, **Mask Blur** (`0–64 px`), and **Offset X / Y**. Masks preview live on both the Canvas and Live Preview and can be overridden per responsive size class.

### 3D & Perspective layers

Expand the collapsed-by-default **3D & Perspective** section in the Style Inspector to author CSS-style perspective cards, tilted panels, and layered floating badges without writing matrix math by hand:

- **Container Camera:** Set **Perspective Depth** (presets `Subtle (1200)`, `Balanced (800)`, `Dramatic (400)`, or a custom distance) and **Perspective Origin** (X / Y vanishing point) on a parent container, and toggle **Keep Children in 3D** (`TransformStyle::Preserve3d`) on cards or containers whose descendants should share 3D depth space and sort back-to-front.
- **3D Transform:** Adjust **Tilt X** (`rotation_x_deg`), **Turn Y** (`rotation_y_deg`), **Spin Z** (`rotation_z_deg`), **Depth Offset** (`translate_z`), and **Hide Back Face** (`BackfaceVisibility::Hidden`), or click **Reset 3D** to return the node to flat 2D.
- **Live Canvas & Lint feedback:** Nodes with active 3D properties render with live GPU perspective projection on both the Canvas and Live Preview and display a compact **3D** pill on their selection outline. Design Lint flags tilted or depth-offset nodes missing an ancestor perspective camera (`Transform3dWithoutPerspective`) and 3D children flattened by a flat parent (`Nested3dFlattenedByParent`), each with a one-click fix.

## Icons browser & project Assets

Two dedicated tabs in the left sidebar manage non-text media cleanly:

- **Icons tab:** Search bundled **Lucide** and **Material** SVG icon sets plus any custom SVG directories in your project. Drag an icon directly onto the canvas as an `Icon` widget, or assign it to any widget's icon slot (`Button`, `IconButton`, `TreeView`, `Menu`).
- **Assets tab:** Displays a `TreeView` of every image, animated raster (`GIF`, `APNG`, animated `WebP`), SVG, and `texture_mask` asset referenced across your project (including responsive overrides). Animated `Image` nodes expose **Playing**, **Loop Mode** (`Loop`, `Ping-Pong`, `Once`, `Once & Hold`, `Repeat`), and **Repeat Count** controls in the Inspector while keeping sidebar thumbnails paused. Missing or moved files are flagged with a broken-reference warning — click **Re-link** to update every referencing `Image` and `texture_mask` slot in one step.

## Tooltips

Any widget can carry a **Tooltip** (`TooltipConfig`) configured in the Inspector with text and preferred placement (`Above`, `Below`, `Left`, `Right`). Tooltips preview on hover in Live Preview and export directly as `lumina_ui::Tooltip` wrappers.

## Design Lint

Builder runs a live **Design Lint** pass (33 rules) across your screens, theme, and reactions on every edit, grouping findings into five categories:

| Category | What It Checks |
|---|---|
| **Contrast** | WCAG AA and AAA text/control contrast plus color-vision (Deuteranopia, Protanopia, Tritanopia) contrast across your active theme — and across **both** Light and Dark themes when **Follow OS** appearance is active. |
| **Layout** | Minimum touch-target dimensions (desktop vs. touch artboards), overflow clipping, clipped shadows (`ShadowClipped`), overlapping widgets, clipped validation messages, expensive nested material stacks, 3D transforms without ancestor perspective or flattened by a flat parent, and cramped geometry. |
| **Readability** | Undersized text, overly long line lengths, and typography hierarchy issues. |
| **Accessibility** | Missing accessible names, icon buttons missing tooltips, clickable containers missing semantic roles, mouse-only interactions, and keyboard focus-order backtracks. |
| **Behavior** | Broken screen/overlay navigation targets, overlays without a dismiss path, unreachable secondary desktop windows (`UnreachableSecondaryWindow`), unvalidated required inputs, orphaned reactions, inactive color-scheme toggles, duplicate or platform-conflicting shortcuts, and unguarded destructive events. |

### Where findings appear

- **Status bar & animated drawer:** Click the lint summary pill in the bottom status bar to slide open the **Design Lint** drawer. Filter by severity (`Error`, `Warning`, `Info`), category (`All`, `Contrast`, `Layout`, `Readability`, `Accessibility`, `Behavior`), or the currently selected widget.
- **Canvas corner badges:** Flagged widgets show a compact error/warning badge on the artboard. Click **Show me** on any row in the drawer to select and focus that widget.
- **Inspector contrast chip:** Text widgets show their live measured WCAG AA ratio inline next to **Text Color** (including both Light and Dark ratios in Follow OS mode) with a one-click **Fix** action.

### Fixing, suppressing, and hiding canvas badges

- **One-click fixes:** Most findings offer an undoable automatic fix right on the row (**Fix Contrast**, **Raise Opacity**, **Resize Target**, etc.).
- **Suppress:** Dismiss intentional exceptions per finding; suppressions persist inside your `.lumina` project file and can be reviewed or restored via the drawer's suppressed toggle.
- **Toggle canvas badges:** Hide the on-canvas warning badges without disabling linting by pressing <kbd>Shift+L</kbd>, clicking the **Canvas Badges** pill in the Design Lint drawer header, choosing **View → Hide Canvas Lint Badges**, or toggling **Show canvas lint badges** under **Preferences → Editor**. The drawer, status bar, and export summary stay active.
- **Full Accessibility Auditing & Simulation:** Press <kbd>Shift+T</kbd> for the Keyboard Navigation Overlay, toggle High Contrast / 200% Text / Color Vision simulation from the **View** menu, or click **A11y Report** in the Design Lint drawer to open the WCAG AA/AAA report modal. See [Accessibility & Auditing](./accessibility.md) for the complete workflow and CI CLI.
