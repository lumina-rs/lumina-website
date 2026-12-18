//! Lumina UI Widget Gallery — WASM Demo
//!
//! A curated widget showcase compiled to WebAssembly for embedding in the
//! Lumina website. Demonstrates buttons, toggles, sliders, radio groups,
//! tabs, select dropdowns, progress bars, and theme switching — all running
//! at 60fps in the browser.
//!
//! # Building
//!
//! ```bash
//! cd demo
//! trunk build --release   # ~4 MB output in dist/
//! trunk serve --release   # dev server at localhost:8090
//! ```

#![cfg(target_arch = "wasm32")]

use std::cell::RefCell;
use std::rc::Rc;
use std::sync::Arc;

use wasm_bindgen::prelude::*;
use web_time::Instant;

use lumina::{ColorScheme, Engine, FlexDirection, Renderer, Signal, Style, View, ViewTree};
use lumina_ui::layout::{hstack, label, spacer, vstack};
use lumina_ui::theme::{
    DefaultTheme, FrostedTheme, ObsidianTheme, Radius, Space, Theme, ThemeContext,
};
use lumina_ui::widgets::{
    ButtonVariant, button, progress_bar, radio_group, select, slider, spinner, tabs, toggle,
    toggle_knob_key,
};

use winit::application::ApplicationHandler;
use winit::dpi::LogicalSize;
use winit::event::WindowEvent;
use winit::event_loop::{ActiveEventLoop, ControlFlow, EventLoop};
use winit::platform::web::WindowAttributesExtWebSys;
use winit::window::{Window, WindowId};

// ─── Shared renderer state (async GPU init writes here) ─────────────────────

type SharedRenderer = Rc<RefCell<Option<Renderer<'static>>>>;

// ─── Application ────────────────────────────────────────────────────────────

struct App {
    window: Option<Arc<Window>>,
    renderer: SharedRenderer,
    engine: Engine,
    view_tree: Option<ViewTree>,

    // Theme (0 = Default, 1 = Frosted, 2 = Obsidian)
    theme_index: Signal<usize>,

    // Widget state
    active_tab: Signal<usize>,
    toggle_wifi: Signal<bool>,
    toggle_dark: Signal<bool>,
    toggle_notif: Signal<bool>,
    radio_sel: Signal<usize>,
    slider_val: Signal<f32>,
    progress_val: Signal<f32>,
    selected_opt: Signal<Option<usize>>,
    select_open: Signal<bool>,

    start_time: Instant,
    needs_rebuild: bool,
    gpu_ready: bool,
}

const THEME_NAMES: [&str; 3] = ["Default", "Frosted", "Obsidian"];

impl App {
    fn new() -> Self {
        let is_dark = ColorScheme::detect().is_dark();
        Self {
            window: None,
            renderer: Rc::new(RefCell::new(None)),
            engine: Engine::new(240),
            view_tree: None,

            theme_index: Signal::new(if is_dark { 2 } else { 0 }),

            active_tab: Signal::new(0),
            toggle_wifi: Signal::new(true),
            toggle_dark: Signal::new(is_dark),
            toggle_notif: Signal::new(true),
            radio_sel: Signal::new(1),
            slider_val: Signal::new(0.6),
            progress_val: Signal::new(0.65),
            selected_opt: Signal::new(Some(1)),
            select_open: Signal::new(false),

            start_time: Instant::now(),
            needs_rebuild: true,
            gpu_ready: false,
        }
    }

    fn theme(&self) -> Box<dyn Theme> {
        match self.theme_index.get_untracked() {
            0 => Box::new(DefaultTheme::new()),
            2 => Box::new(ObsidianTheme::new()),
            _ => Box::new(FrostedTheme::new()),
        }
    }

    // ── UI construction ─────────────────────────────────────────────────

    fn build_ui(&self) -> View {
        let theme = self.theme();
        let tc = theme.colors();
        let theme_idx = self.theme_index.get_untracked();
        let active_tab = self.active_tab.get_untracked();

        // Header
        let title = label("Lumina UI").font_size(20.0).color(tc.text).build();

        let theme_btn = button(&format!("Theme: {}", THEME_NAMES[theme_idx]))
            .variant(ButtonVariant::Ghost)
            .theme(&*theme)
            .build()
            .on_click({
                let idx = self.theme_index.clone();
                move || idx.update(|i| *i = (*i + 1) % 3)
            });

        let header = hstack([title, spacer().into(), theme_btn])
            // Flush with the page edge: the surrounding container already
            // insets, so a step here would double it.
            .padding(Space::Px(0.0))
            .build();

        // Tab bar
        let tab_bar = tabs(&["Controls", "Inputs", "Feedback"], &self.active_tab)
            .theme(&*theme)
            .build();

        // Tab content
        let content = match active_tab {
            0 => self.build_controls_tab(&*theme),
            1 => self.build_inputs_tab(&*theme),
            2 => self.build_feedback_tab(&*theme),
            _ => View::new(),
        };

        // Content card
        let content_card = View::new()
            .style(
                Style::new()
                    .flex_direction(FlexDirection::Column)
                    .background(tc.surface)
                    .corner_radius(Radius::Xl)
                    .border(1.0, tc.border)
                    .padding(Space::Xl),
            )
            .children(vec![content]);

        // Root layout
        View::new()
            .style(
                Style::new()
                    .flex_direction(FlexDirection::Column)
                    .width_percent(100.0)
                    .gap(Space::Lg)
                    .padding(Space::Xl),
            )
            .children(vec![header, tab_bar, content_card])
    }

    fn build_controls_tab(&self, theme: &dyn Theme) -> View {
        let tc = theme.colors();

        // ── Buttons ──
        let buttons_label = label("Buttons").font_size(15.0).color(tc.text).build();

        let btn_primary = button("Primary")
            .variant(ButtonVariant::Primary)
            .theme(theme)
            .build();
        let btn_secondary = button("Secondary")
            .variant(ButtonVariant::Secondary)
            .theme(theme)
            .build();
        let btn_ghost = button("Ghost")
            .variant(ButtonVariant::Ghost)
            .theme(theme)
            .build();
        let btn_danger = button("Danger")
            .variant(ButtonVariant::Danger)
            .theme(theme)
            .build();

        let buttons_row = hstack([btn_primary, btn_secondary, btn_ghost, btn_danger])
            .gap(Space::Md)
            .build();

        // ── Toggles ──
        let toggles_label = label("Toggles").font_size(15.0).color(tc.text).build();

        let t_wifi = toggle(&self.toggle_wifi, "Wi-Fi").theme(theme).build();
        let t_dark = toggle(&self.toggle_dark, "Dark Mode").theme(theme).build();
        let t_notif = toggle(&self.toggle_notif, "Notifications")
            .theme(theme)
            .build();

        let toggles_row = hstack([t_wifi, t_dark, t_notif]).gap(Space::Xl).build();

        // ── Radio Group ──
        let radio_label = label("Radio Group").font_size(15.0).color(tc.text).build();

        let radio = radio_group(&["Small", "Medium", "Large"], &self.radio_sel)
            .horizontal()
            .theme(theme)
            .build();

        vstack([
            buttons_label,
            buttons_row,
            toggles_label,
            toggles_row,
            radio_label,
            radio,
        ])
        .gap(Space::Lg)
        .build()
    }

    fn build_inputs_tab(&self, theme: &dyn Theme) -> View {
        let tc = theme.colors();

        // ── Slider ──
        let slider_label = label("Slider").font_size(15.0).color(tc.text).build();

        let val = self.slider_val.get_untracked();
        let sl = slider(&self.slider_val).theme(theme).build();

        let slider_info = label(&format!("Value: {:.0}%", val * 100.0))
            .font_size(12.0)
            .color(tc.text_secondary)
            .build();

        // ── Select ──
        let select_label = label("Select").font_size(15.0).color(tc.text).build();

        let sel = select(
            &["Small", "Medium", "Large", "Extra Large"],
            &self.selected_opt,
            &self.select_open,
        )
        .theme(theme)
        .build();

        vstack([slider_label, sl, slider_info, select_label, sel])
            .gap(Space::Lg)
            .build()
    }

    fn build_feedback_tab(&self, theme: &dyn Theme) -> View {
        let tc = theme.colors();

        // ── Progress ──
        let progress_label = label("Progress Bars")
            .font_size(15.0)
            .color(tc.text)
            .build();

        let pv = self.progress_val.get_untracked();
        let bar = progress_bar(pv).theme(theme).build();

        let bar_full = progress_bar(1.0).label("Complete").theme(theme).build();
        let bar_empty = progress_bar(0.0).label("Not started").theme(theme).build();

        let inc_btn = button("+10%")
            .variant(ButtonVariant::Secondary)
            .theme(theme)
            .build()
            .on_click({
                let pv = self.progress_val.clone();
                move || pv.update(|v| *v = (*v + 0.1).min(1.0))
            });

        let dec_btn = button("-10%")
            .variant(ButtonVariant::Secondary)
            .theme(theme)
            .build()
            .on_click({
                let pv = self.progress_val.clone();
                move || pv.update(|v| *v = (*v - 0.1).max(0.0))
            });

        // ── Spinner ──
        let spinner_label = label("Spinner").font_size(15.0).color(tc.text).build();
        let spin = spinner().theme(theme).build();

        vstack([
            progress_label,
            bar,
            hstack([bar_empty, bar_full]).gap(Space::Md).build(),
            hstack([dec_btn, inc_btn, spacer().into()])
                .gap(Space::Md)
                .build(),
            spinner_label,
            spin,
        ])
        .gap(Space::Lg)
        .build()
    }

    // ── Lifecycle ───────────────────────────────────────────────────────

    fn rebuild_ui(&mut self) {
        // The demo cycles themes itself, so light and dark slots share one theme.
        ThemeContext::set_current(ThemeContext::from_boxed(self.theme(), self.theme()));
        let view = self.build_ui();

        if let Some(ref mut tree) = self.view_tree {
            if let Err(e) = tree.set_root(view) {
                web_sys::console::error_1(&format!("set_root: {e}").into());
                return;
            }
        } else {
            let mut tree = match ViewTree::new(view) {
                Ok(t) => t,
                Err(e) => {
                    web_sys::console::error_1(&format!("ViewTree::new: {e}").into());
                    return;
                }
            };
            tree.set_overlay_resolver(Some(Box::new(lumina_ui::overlay::StandardResolver::new())));
            self.view_tree = Some(tree);
        }

        self.needs_rebuild = false;
    }

    /// Check if parent page requested a theme change via postMessage.
    /// Clears `__lumina_scheme` once consumed so the in-demo theme button
    /// continues to cycle freely afterwards.
    fn check_parent_theme(&mut self) {
        let Some(window) = web_sys::window() else {
            return;
        };
        let win_val = wasm_bindgen::JsValue::from(window);
        let key = wasm_bindgen::JsValue::from_str("__lumina_scheme");
        let scheme = js_sys::Reflect::get(&win_val, &key)
            .ok()
            .and_then(|v| v.as_string());

        if let Some(s) = scheme {
            let _ = js_sys::Reflect::set(&win_val, &key, &wasm_bindgen::JsValue::NULL);
            let target = match s.as_str() {
                "light" => 1, // Frosted
                "dark" => 2,  // Obsidian
                _ => return,
            };
            if self.theme_index.get_untracked() != target {
                self.theme_index.set(target);
            }
        }
    }

    fn check_state_changes(&mut self) {
        self.check_parent_theme();

        use std::cell::Cell;
        thread_local! {
            static LAST: Cell<(usize, usize, bool, bool, bool, usize, u32, u32, Option<usize>, bool)> =
                Cell::new((999, 999, false, false, false, 999, 0, 0, None, false));
        }

        let curr = (
            self.active_tab.get_untracked(),
            self.theme_index.get_untracked(),
            self.toggle_wifi.get_untracked(),
            self.toggle_dark.get_untracked(),
            self.toggle_notif.get_untracked(),
            self.radio_sel.get_untracked(),
            (self.slider_val.get_untracked() * 1000.0) as u32,
            (self.progress_val.get_untracked() * 1000.0) as u32,
            self.selected_opt.get_untracked(),
            self.select_open.get_untracked(),
        );

        LAST.with(|last| {
            if last.get() != curr {
                last.set(curr);
                self.needs_rebuild = true;
            }
        });

        // Feedback tab needs continuous rebuilds for spinner animation
        if self.active_tab.get_untracked() == 2 {
            self.needs_rebuild = true;
        }
    }
}

// ─── winit integration ──────────────────────────────────────────────────────

impl ApplicationHandler for App {
    fn resumed(&mut self, event_loop: &ActiveEventLoop) {
        if self.window.is_some() {
            return;
        }

        // Read actual iframe viewport size from the browser
        let dpr = web_sys::window()
            .map(|w| w.device_pixel_ratio())
            .unwrap_or(1.0);
        let (vw, vh) = web_sys::window()
            .map(|w| {
                let width = w
                    .inner_width()
                    .ok()
                    .and_then(|v| v.as_f64())
                    .unwrap_or(640.0);
                let height = w
                    .inner_height()
                    .ok()
                    .and_then(|v| v.as_f64())
                    .unwrap_or(520.0);
                (width as u32, height as u32)
            })
            .unwrap_or((640, 520));

        let attrs = Window::default_attributes()
            .with_title("Lumina Widget Gallery")
            .with_inner_size(LogicalSize::new(vw.max(1), vh.max(1)))
            .with_append(true);

        let window = Arc::new(
            event_loop
                .create_window(attrs)
                .expect("Failed to create window"),
        );
        self.window = Some(window.clone());

        // Spawn async GPU initialization at the physical viewport size rather
        // than window.inner_size(), which can still be 0x0 on initial iframe
        // layout before ResizeObserver fires.
        let phys_w = ((vw as f64 * dpr) as u32).max(1);
        let phys_h = ((vh as f64 * dpr) as u32).max(1);
        let renderer_slot = self.renderer.clone();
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
                    window.request_redraw();

                    // Signal ready to host page
                    if let Some(w) = web_sys::window() {
                        if let Ok(ev) = web_sys::Event::new("lumina-ready") {
                            let _ = w.dispatch_event(&ev);
                        }
                    }
                }
                Err(e) => {
                    web_sys::console::error_1(&format!("GPU init failed: {e}").into());
                    if let Some(w) = web_sys::window() {
                        if let Ok(ev) = web_sys::Event::new("lumina-fallback") {
                            let _ = w.dispatch_event(&ev);
                        }
                    }
                }
            }
        });

        self.start_time = Instant::now();
    }

    fn window_event(&mut self, _event_loop: &ActiveEventLoop, _id: WindowId, event: WindowEvent) {
        // Check if renderer is ready (async init may still be in progress)
        if !self.gpu_ready {
            if self.renderer.borrow().is_some() {
                if let Some(window) = &self.window {
                    let size = window.inner_size();
                    let scale = window.scale_factor() as f32;
                    if let Some(renderer) = self.renderer.borrow_mut().as_mut() {
                        renderer.set_scale_factor(scale);
                        if size.width > 0 && size.height > 0 {
                            renderer.resize(size.width, size.height);
                        }
                    }
                }
                self.gpu_ready = true;
                self.rebuild_ui();
            } else {
                return;
            }
        }

        // Dispatch to ViewTree for widget interaction
        {
            let mut renderer_ref = self.renderer.borrow_mut();
            if let (Some(renderer), Some(tree)) = (renderer_ref.as_mut(), self.view_tree.as_mut()) {
                renderer.dispatch_event(tree, &event);
            }
        }

        match event {
            WindowEvent::Resized(_) => {
                self.rebuild_ui();
            }

            WindowEvent::RedrawRequested => {
                self.check_state_changes();

                if self.needs_rebuild {
                    self.rebuild_ui();
                }

                let bg = self.theme().colors().background;

                let mut renderer_ref = self.renderer.borrow_mut();
                let Some(renderer) = renderer_ref.as_mut() else {
                    return;
                };
                // Keep surface backing size synced if iframe layout settled
                // after async GPU init (avoids a 1x1 blank canvas).
                if let Some(window) = &self.window {
                    let live = window.inner_size();
                    if live.width > 0
                        && live.height > 0
                        && (live.width, live.height) != renderer.physical_size()
                    {
                        renderer.set_scale_factor(window.scale_factor() as f32);
                        renderer.resize(live.width, live.height);
                    }
                }
                let Some(tree) = self.view_tree.as_mut() else {
                    return;
                };

                // Sync toggle knob animations
                {
                    let ctx = renderer.interaction_state_mut();
                    ctx.set_selected(toggle_knob_key("Wi-Fi"), self.toggle_wifi.get_untracked());
                    ctx.set_selected(
                        toggle_knob_key("Dark Mode"),
                        self.toggle_dark.get_untracked(),
                    );
                    ctx.set_selected(
                        toggle_knob_key("Notifications"),
                        self.toggle_notif.get_untracked(),
                    );
                }

                // Tick animations
                self.engine.update_timing();
                while self.engine.consume_tick() {
                    self.engine
                        .tick_animations(renderer.interaction_state_mut());
                    tree.update_overlay_animations(self.engine.tick_rate().as_secs_f32());
                }

                let clear_color = wgpu::Color {
                    r: bg.r as f64,
                    g: bg.g as f64,
                    b: bg.b as f64,
                    a: 1.0,
                };

                let time = self.start_time.elapsed().as_secs_f64();

                let result = renderer
                    .frame(clear_color, time)
                    .map(|frame| frame.animated_view_tree(tree).present());

                match result {
                    Ok(Ok(_)) => {}
                    Ok(Err(e)) => web_sys::console::error_1(&format!("Render: {e}").into()),
                    Err(e) => web_sys::console::error_1(&format!("Frame: {e}").into()),
                }

                if let Some(window) = &self.window {
                    window.request_redraw();
                }
            }

            _ => {}
        }
    }

    fn about_to_wait(&mut self, _event_loop: &ActiveEventLoop) {
        if let Some(window) = &self.window {
            window.request_redraw();
        }
    }
}

// ─── WASM entry point ───────────────────────────────────────────────────────

#[wasm_bindgen(start)]
pub fn main() {
    console_error_panic_hook::set_once();
    web_sys::console::log_1(&"Lumina Widget Gallery starting...".into());

    let event_loop = EventLoop::new().expect("Failed to create event loop");
    event_loop.set_control_flow(ControlFlow::Poll);

    let mut app = App::new();
    let _ = event_loop.run_app(&mut app);
}
