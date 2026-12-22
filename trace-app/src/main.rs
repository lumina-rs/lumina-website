//! Lumina Trace Scope — client-side WebAssembly + WebGPU viewer.
//!
//! Preloads a realistic 48-frame capture immediately on startup and accepts
//! local `.lumina-trace` files via drag-and-drop or the host page's File API
//! picker (zero upload; everything runs locally in WebAssembly).

mod sample_trace;

use std::cell::RefCell;
use std::rc::Rc;

use lumina_ui::theme::{FrostedTheme, ObsidianTheme, ThemeContext};
use lumina_ui::tools::{TraceScopeCallbacks, TraceScopePanel};

#[cfg(target_arch = "wasm32")]
thread_local! {
    static ACTIVE_PANEL: RefCell<Option<TraceScopePanel>> = const { RefCell::new(None) };
}

/// Loads raw `.lumina-trace` bytes from the host page's File API or drag-and-drop
/// handler directly into the active Trace Scope panel.
#[cfg(target_arch = "wasm32")]
#[wasm_bindgen::prelude::wasm_bindgen]
pub fn load_lumina_trace_bytes(bytes: &[u8]) -> Result<(), String> {
    ACTIVE_PANEL.with(|slot| {
        let mut borrow = slot.borrow_mut();
        let Some(panel) = borrow.as_mut() else {
            return Err(String::from("Trace Scope panel not initialized yet"));
        };
        panel.load_bytes(bytes).map_err(|e| e.to_string())
    })
}

/// Loads a second `.lumina-trace` capture as the A/B comparison baseline.
#[cfg(target_arch = "wasm32")]
#[wasm_bindgen::prelude::wasm_bindgen]
pub fn load_lumina_baseline_bytes(bytes: &[u8]) -> Result<(), String> {
    ACTIVE_PANEL.with(|slot| {
        let mut borrow = slot.borrow_mut();
        let Some(panel) = borrow.as_mut() else {
            return Err(String::from("Trace Scope panel not initialized yet"));
        };
        panel.set_baseline_bytes(bytes).map_err(|e| e.to_string())
    })
}

/// Reloads the built-in 48-frame demo capture.
#[cfg(target_arch = "wasm32")]
#[wasm_bindgen::prelude::wasm_bindgen]
pub fn load_sample_trace() {
    ACTIVE_PANEL.with(|slot| {
        if let Some(panel) = slot.borrow_mut().as_mut() {
            panel.load_session(sample_trace::build_sample_session());
        }
    });
}

#[cfg(target_arch = "wasm32")]
fn initial_is_light() -> bool {
    web_sys::window()
        .and_then(|w| w.document())
        .and_then(|d| d.document_element())
        .and_then(|el| el.get_attribute("data-theme"))
        .as_deref()
        == Some("light")
}

#[cfg(target_arch = "wasm32")]
fn trigger_browser_download(filename: &str, mime: &str, bytes: &[u8]) -> Result<String, String> {
    use wasm_bindgen::JsCast;

    let window = web_sys::window().ok_or_else(|| String::from("no browser window"))?;
    let document = window
        .document()
        .ok_or_else(|| String::from("no document"))?;
    let uint8 = js_sys::Uint8Array::from(bytes);
    let parts = js_sys::Array::new();
    parts.push(&uint8.buffer());

    let opts = web_sys::BlobPropertyBag::new();
    opts.set_type(mime);
    let blob = web_sys::Blob::new_with_u8_array_sequence_and_options(&parts, &opts)
        .map_err(|_| String::from("failed to create Blob"))?;
    let url = web_sys::Url::create_object_url_with_blob(&blob)
        .map_err(|_| String::from("failed to create object URL"))?;

    let a = document
        .create_element("a")
        .map_err(|_| String::from("failed to create anchor"))?
        .dyn_into::<web_sys::HtmlAnchorElement>()
        .map_err(|_| String::from("anchor cast failed"))?;
    a.set_href(&url);
    a.set_download(filename);
    a.click();
    let _ = web_sys::Url::revoke_object_url(&url);
    Ok(format!("Downloaded {filename} ({} bytes)", bytes.len()))
}

fn apply_theme(is_light: bool) {
    if is_light {
        ThemeContext::set_current(ThemeContext::new(FrostedTheme::new(), FrostedTheme::new()));
    } else {
        ThemeContext::set_current(ThemeContext::new(
            ObsidianTheme::new(),
            ObsidianTheme::new(),
        ));
    }
}

fn main() {
    #[cfg(target_arch = "wasm32")]
    let is_light = initial_is_light();
    #[cfg(not(target_arch = "wasm32"))]
    let is_light = false;
    apply_theme(is_light);

    let mut panel = TraceScopePanel::new();
    panel.load_session(sample_trace::build_sample_session());

    #[cfg(target_arch = "wasm32")]
    {
        panel.set_callbacks(TraceScopeCallbacks {
            on_save_trace: Some(Rc::new(|bytes| {
                trigger_browser_download("capture.lumina-trace", "application/octet-stream", bytes)
            })),
            on_export_json: Some(Rc::new(|json| {
                trigger_browser_download("lumina-trace.json", "application/json", json.as_bytes())
            })),
            on_select_view: None,
        });
        ACTIVE_PANEL.with(|slot| {
            *slot.borrow_mut() = Some(panel.clone());
        });

        // Listen for postMessage file loads from try-trace.html
        if let Some(window) = web_sys::window() {
            use wasm_bindgen::JsCast;
            use wasm_bindgen::closure::Closure;

            let cb = Closure::<dyn FnMut(web_sys::MessageEvent)>::new(
                move |ev: web_sys::MessageEvent| {
                    let data = ev.data();
                    if let Ok(kind) = js_sys::Reflect::get(&data, &"type".into()) {
                        let kind_str = kind.as_string();
                        if kind_str.as_deref() == Some("lumina-load-trace")
                            && let Ok(buf) = js_sys::Reflect::get(&data, &"bytes".into())
                        {
                            let arr = js_sys::Uint8Array::new(&buf);
                            let bytes = arr.to_vec();
                            let _ = load_lumina_trace_bytes(&bytes);
                        } else if kind_str.as_deref() == Some("lumina-load-baseline")
                            && let Ok(buf) = js_sys::Reflect::get(&data, &"bytes".into())
                        {
                            let arr = js_sys::Uint8Array::new(&buf);
                            let bytes = arr.to_vec();
                            let _ = load_lumina_baseline_bytes(&bytes);
                        } else if kind_str.as_deref() == Some("lumina-load-sample") {
                            load_sample_trace();
                        }
                    }
                },
            );
            let _ = window.add_event_listener_with_callback("message", cb.as_ref().unchecked_ref());
            cb.forget();
        }
    }

    #[cfg(not(target_arch = "wasm32"))]
    {
        let _ = TraceScopeCallbacks::default();
        let _ = Rc::new(());
    }

    let _ = lumina_ui::app("Lumina Trace Scope")
        .size(1280, 800)
        .min_size(640, 480)
        .on_setup(|ctx| {
            #[cfg(target_arch = "wasm32")]
            if let Some(renderer) = ctx.renderer() {
                let _ = renderer.enable_font_fallback();
            }
            #[cfg(not(target_arch = "wasm32"))]
            let _ = ctx;
        })
        .build(move |_cx| panel.build_embedded_view())
        .run();
}
