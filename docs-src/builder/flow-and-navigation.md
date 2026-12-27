+++
title = "Flow & Navigation"
lead = "Visualize every screen and navigation transition as an interactive graph, configure Push/Replace/Reset modes and animations, and design Modal, Sheet, Drawer, and Fullscreen overlay screens."
meta = ["Workspace 2 of 5", "Navigation & Overlays"]
+++

The **Flow** workspace turns your app's multi-screen navigation into an editable map. Instead of hunting through button inspectors to understand how screens connect, you see every screen card, entry screen badge, directed transition arrow, and broken link in one place.

## Reading the Flow graph

- **Top bar:** Live screen and transition counts, broken-link warnings, zoom controls, **Fit**, **Reset Layout**, and **+ Screen**.
- **Center graph:** Pannable canvas of draggable screen cards connected by directed arrows. Every arrow is derived automatically from `NavigateTo` and `PresentOverlay` event actions configured on widgets in **Screens**.
- **Right Flow Inspector:** Context-sensitive controls for the project's **Entry Screen** and **Default Transition** when nothing is selected, or the exact target, mode, and animation of the selected edge.

### Working with cards and edges

- **Drag** screen cards to organize user journeys (positions persist in `Screen::flow_position`).
- **Double-click** any screen card to jump straight into editing it in **Screens**.
- **Click an arrow or its midpoint pill** to change the target screen, navigation mode, or transition animation directly from Flow.
- **Click Preview** on any screen card or edge to launch [Live Preview](./events-and-reactions.md#live-preview) and watch that exact transition animate.
- **Click Reset Layout** to auto-arrange screen cards cleanly outward from the entry screen.

## Navigation modes (`NavMode`)

Every `NavigateTo` binding specifies how it affects the runtime back stack (`lumina_ui::NavPath`):

| Mode | Back Stack Behavior | Generated Call | Typical Use |
|---|---|---|---|
| **Push** *(default)* | Pushes target onto the history stack; Back returns to the previous screen. | `state.nav.push(Screen::…)` | Drill-down detail views, settings sub-pages, wizards. |
| **Replace** | Swaps the top screen in place; stack depth stays unchanged. | `state.nav.replace_top(Screen::…)` | Post-login redirect, replacing a loading/auth step. |
| **Reset** | Clears history so the target becomes the sole root screen. | `state.nav.set_root(Screen::…)` | Top-level tab or section switches, sign-out to Login. |

### Navigating back

To wire an explicit in-UI Back button (in addition to the exported app's default <kbd>Escape</kbd> binding), set a widget event to **Navigate Back** (`EventAction::NavigateBack`). It lowers to `state.nav.back()`, which is guard-aware rather than a raw stack pop.

## Screen transitions (`NavTransitionKind`)

Transitions can be set at two levels:

1. **Project Default Transition:** Applies to all `NavigateTo` edges unless overridden.
2. **Per-Edge Override:** Select any edge in Flow (or any `NavigateTo` event in Screens) to override its animation independently.

Available transition kinds:

- **SlidePush** — directional slide animation aligned with push/pop semantics.
- **Fade** — cross-fade between screens.
- **None** — instant swap with no motion.

When two edges between the same screen pair choose different transitions, codegen automatically emits `*_with_transition` calls so every edge honors its exact animation.

## Shared App Shell & `RouteOutlet`

Most real apps share persistent chrome across routed pages — a navigation sidebar, top app bar, or bottom tab bar that should stay mounted while only the page content transitions. Instead of duplicating navigation bars on every screen, designate one screen as the project's **App Shell**:

1. **Create or designate a shell screen:** Select a screen (with no widget selected) and toggle **App Shell** (`Screen::is_shell`) in the Inspector. Only one screen per project acts as the shell, and shell screens cannot be overlay screens or the start route themselves.
2. **Place a `RouteOutlet`:** Drop a **`RouteOutlet`** widget (or click the Inspector's quick-add action if the shell has none) where routed screens should render inside the shell's layout — for example, to the right of a sidebar `VStack` or below a top `Toolbar`.
3. **Opt screens in or out:** Every normal screen can toggle **Wrap in shell (`<Shell Name>`)** (`Screen::use_shell`) in the Screen Inspector, so login or onboarding screens can run full-bleed while main app screens share the shell.

### Dimmed canvas frame, active routes & responsive shells

- **Dimmed shell context on canvas:** When editing a routed screen wrapped by the shell, the canvas renders the shared shell chrome around your artboard at reduced opacity (`0.75`, non-interactive) with your active screen live inside the `RouteOutlet` — plus a clickable **Shell** badge on the artboard header to jump straight to editing the shell screen.
- **Active-route highlighting:** On any button or navigation control bound to `NavigateTo`, enable **Highlight when active route** in the Inspector's **Events** section. Canvas, Live Preview, and exported Rust automatically highlight the control (`ButtonVariant::Primary`, `IconButton::active(true)`, or an accent tint) whenever its target screen is the active route.
- **Responsive App Shell:** Combine [Responsive Overrides](./screens-and-layout.md#responsive-breakpoints-and-overrides) on the shell's outer container and nav bar (for example, switching an `HStack` sidebar layout at `Expanded`/`Regular` widths into a `VStack` header or bottom bar at `Compact` width) while keeping the single `RouteOutlet` in place.
- **Zero-remount export:** Exported `src/ui.rs` renders the shell once around `NavigationStack::new(&state.nav)` so persistent sidebars, toolbars, and scroll state never remount during route transitions.

## Overlay screens

Not every screen replaces the entire window. Any screen can be configured in the Inspector's **Presentation** section (`ScreenPresentation`) to appear layered over the current screen:

| Presentation | Visual Behavior | Default Backdrop Dismiss |
|---|---|---|
| **Replace** *(default)* | Standard full-page navigation on the `NavigationStack`. | — |
| **Modal** | Centered dialog container over a dimmed backdrop. | `true` |
| **Sheet** | Bottom sheet sliding up, configurable with `SheetDetent` sizing. | `true` |
| **Drawer** | Side panel sliding in from a logical edge (`Leading`, `Trailing`, `Top`, or `Bottom`) with configurable width/height. | `true` |
| **Fullscreen** | Full-viewport overlay with a translucent backdrop. | `false` |
| **Window** | Secondary native desktop OS window (`lumina_ui::WindowSpec` / `WindowManager`) with configurable title, launch behavior, multi-instance flag, resizability, titlebar decorations, transparency, and min/max bounds. | — |

Wire a widget event to **Present Overlay** (`EventAction::PresentOverlay`) to open an overlay screen (optionally overriding the screen's default presentation style), and wire close buttons inside the overlay to **Dismiss Overlay** (`EventAction::DismissOverlay`). You can override whether tapping outside dismisses the overlay via `dismiss_on_backdrop`.

## Secondary desktop windows & Close Behavior

Desktop apps with floating tool palettes, inspectors, or tear-off editors can set any non-start screen's presentation to **Window** (`ScreenPresentation::Window`) in the Screen Inspector:

- **Window properties:** Configure **Window Title** (defaults to the screen name), **Open on Launch** (spawns automatically at app startup via `.with_window(...)`), **Allow Multiple Copies** (opens a fresh instance on each trigger instead of focusing the existing window), **Resizable**, **Show Titlebar**, **Transparent Background**, and optional **Minimum Size** / **Maximum Size** constraints.
- **Project Close Behavior:** In the Screen Inspector's **Project** section, choose whether **Closing main window quits app** (`ClosePolicy::ExitOnPrimaryClose`, default) or **Quit when last window closes** (`ClosePolicy::ExitWhenAllClosed`).
- **Navigation & Flow:** Wire any button or event with **Navigate To** pointing at a **Window** screen — Flow renders a dashed **Opens window** edge, Live Preview opens a real secondary OS window on desktop (falling back to a floating preview frame on WebAssembly), and **Navigate Back** inside a secondary window closes that window. Design Lint flags unwired secondary windows with **Open on Launch** turned off (`UnreachableSecondaryWindow`) and offers a one-click **Enable Open on Launch** fix.

> [!TIP]
> Use **Overlay Screens** for custom-layout modals, slide-out filters, and inspector drawers. For simple "Are you sure? Confirm / Cancel" prompts or OK alerts, use [Confirmation Guards](./events-and-reactions.md#confirmation-guards) instead so you don't have to design a separate screen for each confirmation.

## Broken-link safety

Renaming a screen in Builder automatically updates all `NavigateTo` references across the project. If a target screen is deleted, **Flow** highlights every dangling arrow in red and lists the broken references in the top bar (and in pre-export validation) so you can retarget or remove them before exporting.
