//! Lumina Interactive Multi-Theme Demo — compiled to WebAssembly + WebGPU.
//!
//! Renders a compact, authentic `lumina-ui` mini-app that switches cleanly
//! across five built-in themes (`Glass`, `Win 11`, `Breeze`, `Adwaita`,
//! `Aqua`). Only `Glass` uses `GlassTheme`'s measured frosted-glass panel
//! over a calm static backdrop; desktop themes render on their native opaque
//! surfaces with zero backdrop-blur passes.
//!
//! Driven by `FramePacer` + `ControlFlow::Wait` and `animated_clipped_view_tree`
//! so idle CPU/GPU usage is zero and child widgets stay razor-sharp above glass.

use std::cell::{Cell, RefCell};
use std::rc::Rc;
use std::sync::Arc;
use std::time::Duration;
use web_time::Instant;

use lumina::{
    AlignItems, Color, DecideInputs, Effect, Engine, FlexDirection, FramePacer, JustifyContent,
    Overflow, Pace, Position, Radius, Renderer, Shape, Signal, Space, Style, View, ViewTree,
};
use lumina_ui::theme::{
    AdwaitaTheme, AquaTheme, BreezeTheme, GlassTheme, Theme, ThemeContext, Win11Theme,
};
use lumina_ui::widgets::{
    BadgeVariant, ButtonVariant, PanelVariant, TextFieldState, badge, button, checkbox, panel,
    progress_bar, segmented_control, slider, text_input, toggle,
};
use lumina_ui::{hstack, label, spacer, vstack};
use wasm_bindgen::JsCast;
use wasm_bindgen::closure::Closure;
use wasm_bindgen::prelude::*;
use winit::application::ApplicationHandler;
use winit::dpi::LogicalSize;
use winit::event::WindowEvent;
use winit::event_loop::{ActiveEventLoop, ControlFlow, EventLoop, EventLoopProxy};
use winit::platform::web::WindowAttributesExtWebSys;
use winit::window::{Window, WindowId};

// ─── Constants ──────────────────────────────────────────────────────────────

const THEME_LABELS: [&str; 5] = ["Glass", "Win 11", "Breeze", "Adwaita", "Aqua"];
const DEFAULT_TITLE: &str = "Lumina Studio";
const DEFAULT_LEVEL: f32 = 68.0;
const CARET_BLINK_INTERVAL: Duration = Duration::from_millis(500);

// ─── User Events ────────────────────────────────────────────────────────────

#[derive(Debug, Clone, Copy)]
enum DemoEvent {
    GpuReady,
    SchemeChanged(bool),
}

// ─── Reactive App State ─────────────────────────────────────────────────────

#[derive(Clone)]
struct DemoState {
    is_dark: Signal<bool>,
    theme_index: Signal<usize>,
    title: TextFieldState,
    level: Signal<f32>,
    live_sync: Signal<bool>,
    muted: Signal<bool>,
    apply_count: Signal<u32>,
    viewport: Signal<(u32, u32)>,
    blink_tick: Signal<u64>,
}

impl DemoState {
    fn new(initial_dark: bool) -> Self {
        Self {
            is_dark: Signal::new(initial_dark),
            theme_index: Signal::new(0),
            title: TextFieldState::new(DEFAULT_TITLE),
            level: Signal::new(DEFAULT_LEVEL),
            live_sync: Signal::new(true),
            muted: Signal::new(false),
            apply_count: Signal::new(0),
            viewport: Signal::new((515, 411)),
            blink_tick: Signal::new(0),
        }
    }

    fn make_theme(idx: usize, dark: bool) -> Box<dyn Theme> {
        match idx {
            0 => {
                if dark {
                    Box::new(GlassTheme::dark())
                } else {
                    Box::new(GlassTheme::light())
                }
            }
            1 => {
                if dark {
                    Box::new(Win11Theme::dark())
                } else {
                    Box::new(Win11Theme::new())
                }
            }
            2 => {
                if dark {
                    Box::new(BreezeTheme::dark())
                } else {
                    Box::new(BreezeTheme::new())
                }
            }
            3 => {
                if dark {
                    Box::new(AdwaitaTheme::dark())
                } else {
                    Box::new(AdwaitaTheme::new())
                }
            }
            _ => Box::new(AquaTheme::new()),
        }
    }

    fn theme_subtitle(idx: usize, dark: bool) -> &'static str {
        match idx {
            0 => {
                if dark {
                    "Glass / Dark"
                } else {
                    "Glass / Light"
                }
            }
            1 => "Fluent 2",
            2 => "KDE Breeze",
            3 => "GNOME Adwaita",
            _ => "Classic Aqua",
        }
    }

    fn clear_color(&self) -> Color {
        let idx = self.theme_index.get_untracked();
        let dark = self.is_dark.get_untracked();
        if idx == 0 {
            if dark {
                Color::hex(0x191815)
            } else {
                Color::hex(0xf6f2e8)
            }
        } else {
            Self::make_theme(idx, dark).colors().background
        }
    }

    fn build_ui(&self, last_theme: &Cell<(usize, bool)>) -> View {
        let _ = self.blink_tick.get();
        let idx = self.theme_index.get();
        let dark = self.is_dark.get();
        let (vw_u, vh_u) = self.viewport.get();
        let vw = vw_u as f32;
        let vh = vh_u as f32;

        // Keep ambient ThemeContext in sync without triggering recursive rebuilds.
        if last_theme.get() != (idx, dark) {
            last_theme.set((idx, dark));
            ThemeContext::set_current(ThemeContext::from_boxed(
                Self::make_theme(idx, dark),
                Self::make_theme(idx, dark),
            ));
        }

        let theme = Self::make_theme(idx, dark);
        let tc = theme.colors();
        let is_glass = idx == 0;

        // Reactive widget reads.
        let raw_title = self.title.get();
        let display_title = if raw_title.trim().is_empty() {
            DEFAULT_TITLE
        } else {
            raw_title.trim()
        };
        let level_val = self.level.get().clamp(0.0, 100.0);
        let is_live = self.live_sync.get();
        let is_muted = self.muted.get();
        let applies = self.apply_count.get();

        // ── Top theme switcher (native segmented_control, zero glass wrapper) ──
        let switcher = segmented_control(&THEME_LABELS, &self.theme_index)
            .theme(&*theme)
            .build();

        let switcher_row = View::new()
            .key("theme-switcher-row")
            .style(
                Style::new()
                    .width_percent(100.0)
                    .flex_direction(FlexDirection::Row)
                    .justify(JustifyContent::Center),
            )
            .child(switcher);

        // ── Card header: live workspace title + semantic status badge ──
        let (status_text, status_variant) = if is_muted {
            ("Muted".to_string(), BadgeVariant::Warning)
        } else if applies > 0 {
            (format!("Saved #{applies}"), BadgeVariant::Success)
        } else if is_live {
            ("Live".to_string(), BadgeVariant::Success)
        } else {
            ("Paused".to_string(), BadgeVariant::Default)
        };

        let header = hstack([
            label(display_title).font_size(15.0).color(tc.text).build(),
            spacer().into(),
            badge(status_text)
                .variant(status_variant)
                .theme(&*theme)
                .build(),
        ])
        .align(AlignItems::Center)
        .gap(Space::Sm)
        .padding(Space::Px(0.0))
        .build();

        let divider = View::new().key("card-divider").style(
            Style::new()
                .width_percent(100.0)
                .height(1.0)
                .background(tc.border.with_alpha(if is_glass { 0.45 } else { 0.65 })),
        );

        // ── Workspace name input (real GPU-shaped cosmic-text input) ──
        let name_row = vstack([
            label("Workspace")
                .font_size(11.5)
                .color(tc.text_secondary)
                .build(),
            text_input(&self.title)
                .key("workspace-title-input")
                .placeholder("Workspace name")
                .theme(&*theme)
                .build(),
        ])
        .gap(Space::Xs)
        .padding(Space::Px(0.0))
        .build();

        // ── Output level slider + linked progress bar ──
        let effective_level = if is_muted { 0.0 } else { level_val };
        let level_readout = if is_muted {
            "Muted".to_string()
        } else {
            format!("{:.0}%", effective_level)
        };

        let level_row = vstack([
            hstack([
                label("Output Level")
                    .font_size(11.5)
                    .color(tc.text_secondary)
                    .build(),
                spacer().into(),
                label(level_readout).font_size(11.5).color(tc.text).build(),
            ])
            .align(AlignItems::Center)
            .padding(Space::Px(0.0))
            .build(),
            slider(&self.level)
                .range(0.0, 100.0)
                .theme(&*theme)
                .build()
                .label("Output Level"),
            progress_bar(effective_level / 100.0)
                .key("output-level-bar")
                .theme(&*theme)
                .build(),
        ])
        .gap(Space::Px(6.0))
        .padding(Space::Px(0.0))
        .build();

        // ── Interactive toggles row ──
        let mute_toggle = checkbox(is_muted, "Mute").theme(&*theme).build().on_click({
            let muted_sig = self.muted.clone();
            move || muted_sig.update(|m| *m = !*m)
        });

        let controls_row = hstack([
            toggle(&self.live_sync, "Live sync").theme(&*theme).build(),
            spacer().into(),
            mute_toggle,
        ])
        .align(AlignItems::Center)
        .padding(Space::Px(0.0))
        .build();

        // ── Actions row ──
        let apply_btn = button("Apply")
            .variant(ButtonVariant::Primary)
            .theme(&*theme)
            .build()
            .on_click({
                let count = self.apply_count.clone();
                let muted = self.muted.clone();
                move || {
                    if muted.get_untracked() {
                        muted.set(false);
                    }
                    count.update(|c| *c = c.wrapping_add(1));
                }
            });

        let reset_btn = button("Reset")
            .variant(ButtonVariant::Secondary)
            .theme(&*theme)
            .build()
            .on_click({
                let title = self.title.clone();
                let level = self.level.clone();
                let live = self.live_sync.clone();
                let muted = self.muted.clone();
                let count = self.apply_count.clone();
                move || {
                    title.set(DEFAULT_TITLE);
                    level.set(DEFAULT_LEVEL);
                    live.set(true);
                    muted.set(false);
                    count.set(0);
                }
            });

        let theme_tag = label(Self::theme_subtitle(idx, dark))
            .font_size(11.0)
            .color(tc.text_secondary)
            .build();

        let actions_row = hstack([apply_btn, reset_btn, spacer().into(), theme_tag])
            .gap(Space::Sm)
            .align(AlignItems::Center)
            .padding(Space::Px(0.0))
            .build();

        // ── Main panel: authentic per-theme Chrome surface ──
        // Glass uses GlassTheme's measured frosted glass; Win 11, Breeze,
        // Adwaita, and Aqua render their authentic opaque/tonal panels.
        let card_w = (vw - 36.0).clamp(280.0, 444.0);
        let card = panel()
            .variant(PanelVariant::Chrome)
            .theme(&*theme)
            .padding(Space::Px(16.0))
            .gap(Space::Px(10.0))
            .build(vec![
                header,
                divider,
                name_row,
                level_row,
                controls_row,
                actions_row,
            ])
            .key("demo-card")
            .with_style(|s| s.width(card_w));

        let foreground = View::new()
            .key("demo-foreground")
            .style(
                Style::new()
                    .width_percent(100.0)
                    .height_percent(100.0)
                    .flex_direction(FlexDirection::Column)
                    .align(AlignItems::Center)
                    .justify(JustifyContent::Center)
                    .gap(Space::Px(12.0))
                    .padding_top(Space::Px(12.0))
                    .padding_bottom(Space::Px(34.0))
                    .padding_left(Space::Px(14.0))
                    .padding_right(Space::Px(14.0)),
            )
            .children(vec![switcher_row, card]);

        if is_glass {
            let backdrop = Self::build_glass_backdrop(vw, vh, dark);
            View::new()
                .key("demo-root")
                .style(
                    Style::new()
                        .width_percent(100.0)
                        .height_percent(100.0)
                        .overflow(Overflow::Hidden),
                )
                .children(vec![backdrop, foreground])
        } else {
            View::new()
                .key("demo-root")
                .style(
                    Style::new()
                        .width_percent(100.0)
                        .height_percent(100.0)
                        .background(tc.background)
                        .overflow(Overflow::Hidden),
                )
                .child(foreground)
        }
    }

    /// Quiet, static warm architectural backdrop shown only for `GlassTheme`
    /// so its real measured backdrop blur has clean, site-native contrast.
    fn build_glass_backdrop(vw: f32, vh: f32, dark: bool) -> View {
        let (bg_a, bg_b) = if dark {
            (Color::hex(0x181714), Color::hex(0x241f18))
        } else {
            (Color::hex(0xf6f2e8), Color::hex(0xe9dec8))
        };

        let scale = (vw.min(vh) / 410.0).clamp(0.75, 1.45);

        // Warm amber-gold disc (top-right, matching lumina-rs.org accent)
        let amber_size = 240.0 * scale;
        let amber = View::new().key("glass-bg-amber").style(
            Style::new()
                .position(Position::Absolute)
                .left(vw * 0.54)
                .top(-32.0 * scale)
                .size(amber_size, amber_size)
                .shape(Shape::Ellipse)
                .gradient(
                    if dark {
                        Color::hex(0xe5be67).with_alpha(0.72)
                    } else {
                        Color::hex(0xf0be52).with_alpha(0.82)
                    },
                    if dark {
                        Color::hex(0xa8641d).with_alpha(0.55)
                    } else {
                        Color::hex(0xd68424).with_alpha(0.65)
                    },
                )
                .gradient_angle_degrees(135.0)
                .pointer_events(false),
        );

        // Muted slate-blue disc (bottom-left, subtle cool counterpoint)
        let slate_size = 210.0 * scale;
        let slate = View::new().key("glass-bg-slate").style(
            Style::new()
                .position(Position::Absolute)
                .left(-28.0 * scale)
                .top(vh * 0.46)
                .size(slate_size, slate_size)
                .shape(Shape::Ellipse)
                .gradient(
                    if dark {
                        Color::hex(0x466d94).with_alpha(0.62)
                    } else {
                        Color::hex(0x6c96c2).with_alpha(0.68)
                    },
                    if dark {
                        Color::hex(0x263a52).with_alpha(0.50)
                    } else {
                        Color::hex(0x486e99).with_alpha(0.55)
                    },
                )
                .gradient_angle_degrees(145.0)
                .pointer_events(false),
        );

        // Subtle warm architectural accent band behind center-right
        let ribbon_w = 180.0 * scale;
        let ribbon_h = 84.0 * scale;
        let ribbon = View::new().key("glass-bg-ribbon").style(
            Style::new()
                .position(Position::Absolute)
                .left(vw * 0.56)
                .top(vh * 0.62)
                .size(ribbon_w, ribbon_h)
                .corner_radius(Radius::Full)
                .gradient(
                    if dark {
                        Color::hex(0xc96b4b).with_alpha(0.45)
                    } else {
                        Color::hex(0xdc7f5a).with_alpha(0.52)
                    },
                    if dark {
                        Color::hex(0xe5be67).with_alpha(0.32)
                    } else {
                        Color::hex(0xe8b850).with_alpha(0.42)
                    },
                )
                .gradient_angle_degrees(25.0)
                .pointer_events(false),
        );

        View::new()
            .key("glass-backdrop")
            .style(
                Style::new()
                    .position(Position::Absolute)
                    .left(0.0)
                    .top(0.0)
                    .width_percent(100.0)
                    .height_percent(100.0)
                    .gradient(bg_a, bg_b)
                    .gradient_angle_degrees(135.0)
                    .pointer_events(false),
            )
            .children(vec![amber, slate, ribbon])
    }
}

// ─── Application Shell ──────────────────────────────────────────────────────

struct App {
    proxy: EventLoopProxy<DemoEvent>,
    window: Option<Arc<Window>>,
    renderer: Rc<RefCell<Option<Renderer<'static>>>>,
    view_tree: Option<ViewTree>,
    engine: Engine,
    pacer: FramePacer,
    start_time: Instant,
    last_frame_instant: Instant,
    gpu_ready: bool,
    animations_active: bool,
    ime_active: bool,
    last_blink_phase: bool,
    state: DemoState,
    pending_view: Rc<RefCell<Option<View>>>,
    _build_effect: Option<Effect>,
    _scheme_listener: Option<Closure<dyn FnMut(String)>>,
}

impl App {
    fn new(proxy: EventLoopProxy<DemoEvent>) -> Self {
        let initial_dark = read_initial_scheme().unwrap_or(true);
        let state = DemoState::new(initial_dark);

        // Register JS callback so parent `postMessage({ type: 'lumina-theme' })`
        // wakes `ControlFlow::Wait` immediately with zero polling.
        let scheme_listener = register_scheme_callback(proxy.clone());

        Self {
            proxy,
            window: None,
            renderer: Rc::new(RefCell::new(None)),
            view_tree: None,
            engine: Engine::new(60),
            pacer: FramePacer::new(Instant::now()),
            start_time: Instant::now(),
            last_frame_instant: Instant::now(),
            gpu_ready: false,
            animations_active: false,
            ime_active: false,
            last_blink_phase: true,
            state,
            pending_view: Rc::new(RefCell::new(None)),
            _build_effect: None,
            _scheme_listener: scheme_listener,
        }
    }

    fn install_reactive_builder(&mut self) {
        if self._build_effect.is_some() {
            return;
        }
        let state = self.state.clone();
        let pending = self.pending_view.clone();
        let last_theme = Cell::new((usize::MAX, false));

        self._build_effect = Some(Effect::new(move || {
            lumina_ui::reset_build_ids();
            let view = state.build_ui(&last_theme);
            *pending.borrow_mut() = Some(view);
        }));
    }

    fn apply_pending_view(&mut self) -> bool {
        let Some(view) = self.pending_view.borrow_mut().take() else {
            return false;
        };

        if let Some(ref mut tree) = self.view_tree {
            if let Err(e) = tree.set_root(view) {
                web_sys::console::error_1(&format!("set_root: {e}").into());
                return false;
            }
        } else {
            let mut tree = match ViewTree::new(view) {
                Ok(t) => t,
                Err(e) => {
                    web_sys::console::error_1(&format!("ViewTree::new: {e}").into());
                    return false;
                }
            };
            tree.set_overlay_resolver(Some(Box::new(lumina_ui::overlay::StandardResolver::new())));
            self.view_tree = Some(tree);
        }

        if let Some(renderer) = self.renderer.borrow_mut().as_mut() {
            lumina_ui::run_post_build(renderer.interaction_state_mut());
        }
        true
    }

    fn sync_initial_scheme(&self) {
        if let Some(dark) = read_initial_scheme()
            && self.state.is_dark.get_untracked() != dark
        {
            self.state.is_dark.set(dark);
        }
    }

    fn sync_viewport(&mut self) {
        let Some(window) = &self.window else {
            return;
        };
        let live = window.inner_size();
        let scale = window.scale_factor() as f32;
        if let Some(renderer) = self.renderer.borrow_mut().as_mut() {
            if live.width > 0
                && live.height > 0
                && (live.width, live.height) != renderer.physical_size()
            {
                renderer.set_scale_factor(scale);
                renderer.resize(live.width, live.height);
            }
            let (lw, lh) = renderer.size();
            let next = (lw.round().max(1.0) as u32, lh.round().max(1.0) as u32);
            if self.state.viewport.get_untracked() != next {
                self.state.viewport.set(next);
            }
        }
    }

    fn caret_blink_deadline(&self, now: Instant) -> Option<Instant> {
        if self.ime_active {
            Some(now + CARET_BLINK_INTERVAL)
        } else {
            None
        }
    }
}

fn read_initial_scheme() -> Option<bool> {
    let window = web_sys::window()?;
    let win_val = JsValue::from(window);
    let key = JsValue::from_str("__lumina_scheme");
    match js_sys::Reflect::get(&win_val, &key)
        .ok()
        .and_then(|v| v.as_string())
        .as_deref()
    {
        Some("light") => Some(false),
        Some("dark") => Some(true),
        _ => None,
    }
}

fn register_scheme_callback(
    proxy: EventLoopProxy<DemoEvent>,
) -> Option<Closure<dyn FnMut(String)>> {
    let window = web_sys::window()?;
    let closure = Closure::wrap(Box::new(move |scheme: String| {
        let dark = match scheme.as_str() {
            "light" => false,
            "dark" => true,
            _ => return,
        };
        let _ = proxy.send_event(DemoEvent::SchemeChanged(dark));
    }) as Box<dyn FnMut(String)>);

    let win_val = JsValue::from(window);
    let key = JsValue::from_str("__lumina_on_scheme");
    let _ = js_sys::Reflect::set(&win_val, &key, closure.as_ref().unchecked_ref());
    Some(closure)
}

// ─── winit integration ──────────────────────────────────────────────────────

impl ApplicationHandler<DemoEvent> for App {
    fn resumed(&mut self, event_loop: &ActiveEventLoop) {
        if self.window.is_some() {
            self.pacer.observe_resumed(Instant::now());
            return;
        }

        let dpr = web_sys::window()
            .map(|w| w.device_pixel_ratio())
            .unwrap_or(1.0);
        let (vw, vh) = web_sys::window()
            .map(|w| {
                let width = w
                    .inner_width()
                    .ok()
                    .and_then(|v| v.as_f64())
                    .unwrap_or(515.0);
                let height = w
                    .inner_height()
                    .ok()
                    .and_then(|v| v.as_f64())
                    .unwrap_or(411.0);
                (width.max(1.0) as u32, height.max(1.0) as u32)
            })
            .unwrap_or((515, 411));

        self.state.viewport.set((vw, vh));

        let attrs = Window::default_attributes()
            .with_title("Lumina UI Multi-Theme Demo")
            .with_inner_size(LogicalSize::new(vw, vh))
            .with_append(true);

        let window = Arc::new(
            event_loop
                .create_window(attrs)
                .expect("Failed to create window"),
        );
        self.window = Some(window.clone());

        let phys_w = ((vw as f64 * dpr) as u32).max(1);
        let phys_h = ((vh as f64 * dpr) as u32).max(1);
        let renderer_slot = self.renderer.clone();
        let proxy = self.proxy.clone();

        wasm_bindgen_futures::spawn_local(async move {
            match Renderer::new(
                wgpu::SurfaceTarget::Window(Box::new(window.clone())),
                phys_w,
                phys_h,
            )
            .await
            {
                Ok(mut r) => {
                    r.set_scale_factor(window.scale_factor() as f32);
                    let live = window.inner_size();
                    if live.width > 0 && live.height > 0 {
                        r.resize(live.width, live.height);
                    }
                    r.set_window(window.clone());
                    *renderer_slot.borrow_mut() = Some(r);
                    let _ = proxy.send_event(DemoEvent::GpuReady);
                    window.request_redraw();

                    if let Some(w) = web_sys::window()
                        && let Ok(ev) = web_sys::Event::new("lumina-ready")
                    {
                        let _ = w.dispatch_event(&ev);
                    }
                }
                Err(e) => {
                    web_sys::console::error_1(&format!("GPU init failed: {e}").into());
                    if let Some(w) = web_sys::window()
                        && let Ok(ev) = web_sys::Event::new("lumina-fallback")
                    {
                        let _ = w.dispatch_event(&ev);
                    }
                }
            }
        });
    }

    fn user_event(&mut self, _event_loop: &ActiveEventLoop, event: DemoEvent) {
        let now = Instant::now();
        match event {
            DemoEvent::GpuReady => {
                self.gpu_ready = true;
                self.sync_initial_scheme();
                self.sync_viewport();
                self.install_reactive_builder();
                self.apply_pending_view();
                self.pacer.activity().request_frame();
            }
            DemoEvent::SchemeChanged(dark) => {
                if self.state.is_dark.get_untracked() != dark {
                    self.state.is_dark.set(dark);
                }
                self.pacer.mark_input(now);
            }
        }
    }

    fn window_event(&mut self, _event_loop: &ActiveEventLoop, _id: WindowId, event: WindowEvent) {
        let now = Instant::now();
        self.pacer.observe_window_event(&event, now);

        if !self.gpu_ready {
            if self.renderer.borrow().is_some() {
                self.gpu_ready = true;
                self.sync_initial_scheme();
                self.sync_viewport();
                self.install_reactive_builder();
                self.apply_pending_view();
            } else {
                return;
            }
        }

        // Dispatch input events to the ViewTree.
        let handled = {
            let mut renderer_ref = self.renderer.borrow_mut();
            if let (Some(renderer), Some(tree)) = (renderer_ref.as_mut(), self.view_tree.as_mut()) {
                renderer.dispatch_event(tree, &event)
            } else {
                false
            }
        };
        if handled {
            self.pacer.activity().request_frame();
        }

        match event {
            WindowEvent::Resized(_) | WindowEvent::ScaleFactorChanged { .. } => {
                self.sync_viewport();
                self.pacer.activity().request_frame();
            }

            WindowEvent::RedrawRequested => {
                self.sync_viewport();
                self.apply_pending_view();

                if self.pacer.take_resume_pending() {
                    self.engine.reset_after_idle();
                    self.last_frame_instant = now;
                }

                let frame_dt = now
                    .saturating_duration_since(self.last_frame_instant)
                    .as_secs_f32()
                    .clamp(0.0, 0.1);
                self.last_frame_instant = now;

                let mut renderer_ref = self.renderer.borrow_mut();
                let Some(renderer) = renderer_ref.as_mut() else {
                    return;
                };
                let Some(tree) = self.view_tree.as_mut() else {
                    return;
                };

                self.engine.update_timing();
                let mut active = false;
                let dt = self.engine.tick_rate().as_secs_f32();
                while self.engine.consume_tick() {
                    active |= renderer.interaction_state_mut().update_animations(dt);
                    active |= tree.update_overlay_animations(dt);
                }

                // Lay out the ViewTree before `animated_clipped_view_tree`,
                // which expects a pre-laid-out tree (unlike `animated_view_tree`).
                let (w, h) = renderer.size();
                if let Err(e) = renderer.layout_view_tree(tree, w, h, frame_dt) {
                    web_sys::console::error_1(&format!("Layout: {e}").into());
                }
                renderer.resolve_images(tree);
                lumina_ui::run_post_build(renderer.interaction_state_mut());
                match renderer.layout_pending_overlays(tree, w, h) {
                    Ok(true) => renderer.resolve_images(tree),
                    Ok(false) => {}
                    Err(e) => web_sys::console::error_1(&format!("Overlay layout: {e}").into()),
                }

                let bg = self.state.clear_color();
                let clear_color = wgpu::Color {
                    r: bg.r as f64,
                    g: bg.g as f64,
                    b: bg.b as f64,
                    a: 1.0,
                };
                let time = self.pacer.time(now);
                let alpha = self.engine.interpolation_alpha();

                let result = renderer
                    .frame(clear_color, time)
                    .and_then(|frame| frame.animated_clipped_view_tree(tree, alpha).present());

                self.pacer.observe_frame_result(&result, now);
                match result {
                    Ok(output) => {
                        self.ime_active = output.ime_allowed;
                        if output.ime_allowed {
                            let elapsed = self.start_time.elapsed().as_millis() as u64;
                            let phase = (elapsed / 500).is_multiple_of(2);
                            if phase != self.last_blink_phase {
                                self.last_blink_phase = phase;
                                self.state.blink_tick.update(|t| *t = t.wrapping_add(1));
                            }
                        }
                    }
                    Err(e) => {
                        web_sys::console::error_1(&format!("Render: {e}").into());
                    }
                }

                active |= tree.has_animating_sizes()
                    || tree.has_pending_overlay_animation()
                    || renderer.interaction_state().is_animating()
                    || renderer.interaction_state().state_changed();
                self.animations_active = active;
            }

            _ => {}
        }
    }

    fn about_to_wait(&mut self, event_loop: &ActiveEventLoop) {
        if !self.gpu_ready || self.window.is_none() {
            event_loop.set_control_flow(ControlFlow::Wait);
            return;
        }

        if self.pending_view.borrow().is_some() {
            self.pacer.activity().request_frame();
        }

        let now = Instant::now();
        let external_deadline = self.caret_blink_deadline(now);
        let pace = self.pacer.decide(
            now,
            DecideInputs {
                animations_active: self.animations_active,
                has_continuous: false,
                external_deadline,
            },
        );

        match pace {
            Pace::Render => {
                if let Some(window) = &self.window {
                    window.request_redraw();
                }
                event_loop.set_control_flow(ControlFlow::Wait);
            }
            Pace::WakeAt(deadline) => {
                event_loop.set_control_flow(ControlFlow::WaitUntil(deadline));
            }
            Pace::Sleep => {
                event_loop.set_control_flow(ControlFlow::Wait);
            }
        }
    }
}

// ─── WASM entry point ───────────────────────────────────────────────────────

#[wasm_bindgen(start)]
pub fn main() {
    console_error_panic_hook::set_once();

    let event_loop = EventLoop::<DemoEvent>::with_user_event()
        .build()
        .expect("Failed to create event loop");
    event_loop.set_control_flow(ControlFlow::Wait);

    let proxy = event_loop.create_proxy();
    let mut app = App::new(proxy);
    let _ = event_loop.run_app(&mut app);
}
