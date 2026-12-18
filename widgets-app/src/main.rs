//! Lumina UI Widget Gallery — WebAssembly + WebGPU harness.
//!
//! Runs the exact same 10-section `widgets_demo` scene as
//! `cargo run --example widgets_demo --features example-scenes` inside the
//! browser via `lumina_ui::app(...).run()`.

use lumina::{Key, Modifier, Shortcut};
use lumina_ui::example_scenes::widgets_demo::{self, Route, WidgetsDemoState};

const SECTION_KEYS: [Key; 10] = [
    Key::Num1,
    Key::Num2,
    Key::Num3,
    Key::Num4,
    Key::Num5,
    Key::Num6,
    Key::Num7,
    Key::Num8,
    Key::Num9,
    Key::Num0,
];

/// Match the website's `data-theme` attribute on startup when running in the browser.
#[cfg(target_arch = "wasm32")]
fn initial_theme_index() -> Option<usize> {
    let scheme = web_sys::window()
        .and_then(|w| w.document())
        .and_then(|d| d.document_element())
        .and_then(|el| el.get_attribute("data-theme"));
    match scheme.as_deref() {
        Some("light") => Some(1), // Frosted
        Some("dark") => Some(2),  // Obsidian
        _ => None,
    }
}

fn main() {
    let state = WidgetsDemoState::new();
    #[cfg(target_arch = "wasm32")]
    if let Some(idx) = initial_theme_index() {
        state.theme_choice.set(Some(idx));
    }
    state.apply_theme();

    let mut app = lumina_ui::app("Lumina UI — Widget Gallery")
        .size(1024, 720)
        .min_size(360, 480)
        .on_setup(|ctx| {
            #[cfg(target_arch = "wasm32")]
            if let Some(renderer) = ctx.renderer() {
                let _ = renderer.enable_font_fallback();
            }
            #[cfg(not(target_arch = "wasm32"))]
            let _ = ctx;
        })
        .global_shortcut(Shortcut::new(Modifier::Primary, Key::D), "Cycle Theme", {
            let state = state.clone();
            move || state.cycle_theme()
        });

    for (index, key) in SECTION_KEYS.into_iter().enumerate() {
        app = app.global_shortcut(Shortcut::new(Modifier::Primary, key), "Open Section", {
            let nav = state.nav.clone();
            move || {
                nav.pop_to_root();
                nav.push(Route::Section(index));
            }
        });
    }

    #[cfg(not(target_arch = "wasm32"))]
    {
        app = app.global_shortcut(Shortcut::new(Modifier::Primary, Key::Q), "Quit", || {
            lumina_ui::request_close();
        });
    }

    let _ = app
        .build(move |_cx| {
            let theme_index = state.theme_index();
            widgets_demo::scene(&state, theme_index)
        })
        .run();
}
