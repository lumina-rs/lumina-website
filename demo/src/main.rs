//! Lumina Surface — Interactive Compositor & Multi-Theme Hero Demo.
//!
//! Pairs a live GPU compositor stage on the left (draggable refractive/frosted
//! surface over a crisp architectural grid, faceted Lumina prism, and dark/light
//! luminance seam with real-time vibrant text and spring physics) with an
//! authentic multi-theme `lumina-ui` inspector on the right (`Glass`, `Win 11`,
//! `Breeze`, `Adwaita`, `Aqua`).
//!
//! Built on `lumina_ui::app(...)` so desktop native builds and WebAssembly/WebGPU
//! share zero-power `FramePacer` idling, `WebAccessibilityBridge`, overlay
//! resolution, and HiDPI rendering.

use std::cell::{Cell, RefCell};
use std::rc::Rc;
use std::time::Duration;

use lumina::math::Spring1D;
use lumina::{
    AlignItems, BackdropConfig, Color, ColorScheme, CursorStyle, DisplacementShape, EventResult,
    FlexDirection, GlassVariant, JustifyContent, LightingMode, Material, Overflow, PointerEvent,
    Position, Radius, ShadowMode, Signal, Space, Style, TextAlign, Transition, View,
};
use lumina_ui::layout::{Divider, columns, divider, hstack, label, spacer, vstack};
use lumina_ui::theme::{
    AdwaitaTheme, AquaTheme, BreezeTheme, ControlSize, GlassTheme, ShadowLevel, Theme,
    ThemeContext, Win11Theme, with_control_size,
};
use lumina_ui::widgets::{
    ButtonVariant, PanelVariant, TextFieldState, button, panel, segmented_control,
    segmented_control_controlled, slider, text_input, toggle,
};

// ─── Constants ──────────────────────────────────────────────────────────────

const THEME_LABELS: [&str; 5] = ["Glass", "Win 11", "Breeze", "Adwaita", "Aqua"];
const PRESET_LABELS: [&str; 3] = ["Lens", "Frosted", "Clear"];
const DEFAULT_CAPTION: &str = "Lumina";

const CARD_W: f32 = 166.0;
const CARD_H: f32 = 108.0;
const STAGE_MARGIN: f32 = 14.0;
const INSPECTOR_W: f32 = 228.0;
const STACK_BREAKPOINT: f32 = 440.0;
const BRAND_HIDE_BREAKPOINT: f32 = 490.0;

#[derive(Clone, Copy)]
struct PresetDefaults {
    blur: f32,
    refraction: f32,
}

fn preset_defaults(preset: usize) -> PresetDefaults {
    match preset {
        0 => PresetDefaults {
            blur: 4.0,
            refraction: 65.0,
        },
        1 => PresetDefaults {
            blur: 24.0,
            refraction: 0.0,
        },
        _ => PresetDefaults {
            blur: 2.0,
            refraction: 28.0,
        },
    }
}

// ─── Drag & Spring State ────────────────────────────────────────────────────

struct DragSession {
    start_pointer: [f32; 2],
    start_offset: [f32; 2],
    last_pointer: [f32; 2],
    velocity: [f32; 2],
}

struct PhysicsState {
    spring_x: Spring1D,
    spring_y: Spring1D,
    drag: Option<DragSession>,
    stage_size: [f32; 2],
    has_dragged: bool,
}

impl PhysicsState {
    fn new() -> Self {
        let motion = Transition::spring(Duration::from_millis(360), 0.18);
        Self {
            spring_x: Spring1D::new(0.0).configure(motion),
            spring_y: Spring1D::new(0.0).configure(motion),
            drag: None,
            stage_size: [316.0, 392.0],
            has_dragged: false,
        }
    }

    fn clamp_offset(&self, offset: [f32; 2]) -> [f32; 2] {
        let max_x = ((self.stage_size[0] - CARD_W) * 0.5 - STAGE_MARGIN).max(0.0);
        let max_y = ((self.stage_size[1] - CARD_H) * 0.5 - STAGE_MARGIN).max(0.0);
        [
            offset[0].clamp(-max_x, max_x),
            offset[1].clamp(-max_y, max_y),
        ]
    }

    fn is_animating(&self) -> bool {
        self.spring_x.is_animating() || self.spring_y.is_animating()
    }
}

// ─── Reactive State ─────────────────────────────────────────────────────────

#[derive(Clone)]
struct DemoState {
    is_dark: Signal<bool>,
    theme_index: Signal<usize>,
    preset: Signal<usize>,
    blur: Signal<f32>,
    refraction: Signal<f32>,
    vibrant_text: Signal<bool>,
    caption: TextFieldState,
    card_offset: Signal<(f32, f32)>,
    dragging: Signal<bool>,
    has_dragged: Signal<bool>,
    viewport: Signal<(f32, f32)>,
    stage_size: Signal<(f32, f32)>,
    clear_bg: Signal<Color>,
    physics: Rc<RefCell<PhysicsState>>,
}

impl DemoState {
    fn new(initial_dark: bool) -> Self {
        let defaults = preset_defaults(0);
        let clear_bg = Signal::new(Self::clear_color_for(0, initial_dark));
        Self {
            is_dark: Signal::new(initial_dark),
            theme_index: Signal::new(0),
            preset: Signal::new(0),
            blur: Signal::new(defaults.blur),
            refraction: Signal::new(defaults.refraction),
            vibrant_text: Signal::new(true),
            caption: TextFieldState::new(DEFAULT_CAPTION),
            card_offset: Signal::new((0.0, 0.0)),
            dragging: Signal::new(false),
            has_dragged: Signal::new(false),
            viewport: Signal::new((545.0, 436.0)),
            stage_size: Signal::new((316.0, 392.0)),
            clear_bg,
            physics: Rc::new(RefCell::new(PhysicsState::new())),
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
                    "Glass · Dark"
                } else {
                    "Glass · Light"
                }
            }
            1 => "Fluent 2",
            2 => "KDE Breeze",
            3 => "Adwaita",
            _ => "Aqua",
        }
    }

    fn clear_color_for(idx: usize, dark: bool) -> Color {
        if idx == 0 {
            if dark {
                Color::hex(0x171613)
            } else {
                Color::hex(0xf4f0e8)
            }
        } else {
            Self::make_theme(idx, dark).colors().background
        }
    }

    fn apply_preset(&self, next: usize) {
        let clamped = next.min(PRESET_LABELS.len() - 1);
        let d = preset_defaults(clamped);
        self.preset.set(clamped);
        self.blur.set(d.blur);
        self.refraction.set(d.refraction);
    }

    fn reset_all(&self) {
        self.apply_preset(0);
        self.vibrant_text.set(true);
        self.caption.set(DEFAULT_CAPTION);
        let mut phys = self.physics.borrow_mut();
        phys.drag = None;
        phys.spring_x.set_target(0.0);
        phys.spring_y.set_target(0.0);
        let cur = (phys.spring_x.position(), phys.spring_y.position());
        drop(phys);
        self.dragging.set(false);
        self.has_dragged.set(false);
        self.card_offset.set(cur);
    }

    fn tick_spring(&self, dt: f32) {
        let mut phys = self.physics.borrow_mut();
        if phys.drag.is_some() || !phys.is_animating() {
            return;
        }
        let _ = phys.spring_x.update(dt);
        let _ = phys.spring_y.update(dt);
        let pos = phys.clamp_offset([phys.spring_x.position(), phys.spring_y.position()]);
        drop(phys);
        self.card_offset.set((pos[0], pos[1]));
    }

    fn build_surface_material(
        &self,
        preset: usize,
        blur: f32,
        refraction_pct: f32,
        dark: bool,
    ) -> Material {
        let scheme = if dark {
            ColorScheme::Dark
        } else {
            ColorScheme::Light
        };
        let r = (refraction_pct / 100.0).clamp(0.0, 1.0);
        let blur = blur.clamp(0.0, 36.0);

        match preset {
            // Optical convex lens with cursor-reactive specular & caustic shadow
            0 => {
                let mut backdrop = BackdropConfig::default()
                    .blur_radius(blur)
                    .vibrancy(if dark { 1.12 } else { 1.08 })
                    .brightness(if dark { -0.04 } else { 0.03 });
                if r > 0.01 {
                    backdrop.displacement_shape = DisplacementShape::ConvexLens as u32;
                    backdrop.displacement_strength = 0.14 + 0.56 * r;
                    backdrop.displacement_edge_strength = 0.10 + 0.38 * r;
                    backdrop.displacement_ior = 1.0 + 0.65 * r;
                }
                let border = if dark {
                    Color::WHITE.with_alpha(0.18)
                } else {
                    Color::BLACK.with_alpha(0.14)
                };
                Material::new()
                    .corner_smoothing(0.6)
                    .backdrop_blur(backdrop)
                    .specular(0.38, 18.0)
                    .fresnel(0.42)
                    .light_position(0.35, 0.0)
                    .dynamic_lighting(LightingMode::Cursor, 0.48)
                    .bevel(0.12, 16.0)
                    .shadow(
                        20.0,
                        Color::BLACK.with_alpha(if dark { 0.34 } else { 0.16 }),
                        [0.0, 10.0],
                    )
                    .shadow_mode(ShadowMode::Caustic {
                        saturation_boost: 1.16,
                        brightness_boost: 0.05,
                    })
                    .border(1.0, border)
            }
            // Measured frosted glass (regular) with live blur & optional subtle lens
            1 => {
                let mut mat = Material::glass(GlassVariant::Regular, scheme);
                let mut backdrop = BackdropConfig::default()
                    .blur_radius(blur)
                    .vibrancy(if dark { 1.25 } else { 1.15 })
                    .brightness(if dark { -0.06 } else { 0.04 });
                backdrop.glass_fill_color = if dark {
                    Color::srgba(0.14, 0.13, 0.12, 0.34)
                } else {
                    Color::srgba(0.98, 0.97, 0.95, 0.52)
                };
                if r > 0.01 {
                    backdrop.displacement_shape = DisplacementShape::ConvexLens as u32;
                    backdrop.displacement_strength = 0.12 + 0.48 * r;
                    backdrop.displacement_edge_strength = 0.08 + 0.30 * r;
                    backdrop.displacement_ior = 1.0 + 0.55 * r;
                }
                mat = mat.backdrop_blur(backdrop).corner_smoothing(0.6).shadow(
                    18.0,
                    Color::BLACK.with_alpha(if dark { 0.30 } else { 0.12 }),
                    [0.0, 8.0],
                );
                mat
            }
            // High-clarity crystal glass
            _ => {
                let mut backdrop = BackdropConfig::default()
                    .blur_radius(blur)
                    .vibrancy(1.06)
                    .brightness(if dark { 0.02 } else { 0.04 });
                backdrop.glass_fill_color = if dark {
                    Color::WHITE.with_alpha(0.06)
                } else {
                    Color::WHITE.with_alpha(0.16)
                };
                if r > 0.01 {
                    backdrop.displacement_shape = DisplacementShape::ConvexLens as u32;
                    backdrop.displacement_strength = 0.10 + 0.50 * r;
                    backdrop.displacement_edge_strength = 0.08 + 0.34 * r;
                    backdrop.displacement_ior = 1.0 + 0.60 * r;
                }
                let border = if dark {
                    Color::WHITE.with_alpha(0.24)
                } else {
                    Color::BLACK.with_alpha(0.16)
                };
                Material::new()
                    .corner_smoothing(0.6)
                    .backdrop_blur(backdrop)
                    .specular(0.45, 22.0)
                    .fresnel(0.46)
                    .light_position(0.3, 0.0)
                    .dynamic_lighting(LightingMode::Cursor, 0.55)
                    .bevel(0.10, 12.0)
                    .shadow(
                        16.0,
                        Color::BLACK.with_alpha(if dark { 0.28 } else { 0.12 }),
                        [0.0, 8.0],
                    )
                    .border(1.0, border)
            }
        }
    }

    fn build_ui(&self, last_theme: &Cell<(usize, bool)>) -> View {
        let idx = self.theme_index.get();
        let dark = self.is_dark.get();
        let (vw, _vh) = self.viewport.get();

        // Sync ambient theme and clear background without causing recursive rebuilds.
        if last_theme.get() != (idx, dark) {
            last_theme.set((idx, dark));
            ThemeContext::set_current(ThemeContext::from_boxed(
                Self::make_theme(idx, dark),
                Self::make_theme(idx, dark),
            ));
            self.clear_bg.set(Self::clear_color_for(idx, dark));
        }

        let theme = Self::make_theme(idx, dark);
        let tc = theme.colors();
        let is_glass = idx == 0;
        let stacked = vw < STACK_BREAKPOINT;

        let top_bar = self.build_top_bar(&*theme, tc, is_glass, dark, vw);
        let stage = self.build_stage(dark, stacked);
        let inspector = self.build_inspector(&*theme, tc, idx, dark, stacked);

        let body = if stacked {
            vstack([stage, divider().build(), inspector])
                .gap(Space::None)
                .padding(Space::None)
                .build()
                .with_style(|s| s.width_percent(100.0).flex_grow(1.0).min_height(0.0))
        } else {
            columns([stage, Divider::vertical().build(), inspector])
                .gap(Space::None)
                .padding(Space::None)
                .build()
                .with_style(|s| s.width_percent(100.0).flex_grow(1.0).min_height(0.0))
        };

        View::new()
            .key("demo-root")
            .style(
                Style::new()
                    .width_percent(100.0)
                    .height_percent(100.0)
                    .flex_direction(FlexDirection::Column)
                    .background(tc.background)
                    .overflow(Overflow::Hidden),
            )
            .children(vec![top_bar, divider().build(), body])
    }

    fn build_top_bar(
        &self,
        theme: &dyn Theme,
        tc: &lumina_ui::theme::ThemeColors,
        is_glass: bool,
        dark: bool,
        vw: f32,
    ) -> View {
        let switcher = with_control_size(ControlSize::Small, || {
            segmented_control(&THEME_LABELS, &self.theme_index)
                .key("theme-switcher")
                .label("UI Theme")
                .theme(theme)
                .build()
        });

        let bar_bg = if is_glass {
            if dark {
                Color::hex(0x1f1e1a)
            } else {
                Color::hex(0xf5f2ea)
            }
        } else {
            tc.surface
        };

        let mut row_children: Vec<View> = Vec::with_capacity(3);
        if vw >= BRAND_HIDE_BREAKPOINT {
            let brand = hstack([
                Self::build_brand_mark(dark),
                label("Lumina").caption().secondary().theme(theme).build(),
            ])
            .gap(Space::Xs)
            .align(AlignItems::Center)
            .padding(Space::None)
            .build();
            row_children.push(brand);
            row_children.push(spacer().into());
        }
        row_children.push(switcher);

        let justify = if vw >= BRAND_HIDE_BREAKPOINT {
            JustifyContent::SpaceBetween
        } else {
            JustifyContent::Center
        };

        View::new()
            .key("top-chrome-bar")
            .style(
                Style::new()
                    .width_percent(100.0)
                    .flex_shrink(0.0)
                    .flex_direction(FlexDirection::Row)
                    .align(AlignItems::Center)
                    .justify(justify)
                    .padding_left(Space::Sm)
                    .padding_right(Space::Sm)
                    .padding_top(Space::Xs)
                    .padding_bottom(Space::Xs)
                    .background(bar_bg),
            )
            .children(row_children)
    }

    fn build_brand_mark(dark: bool) -> View {
        let (outer, inner, core) = if dark {
            (
                Color::hex(0xc99834),
                Color::hex(0xf1cf88),
                Color::hex(0x1c1b18),
            )
        } else {
            (
                Color::hex(0xa97b18),
                Color::hex(0xe8c264),
                Color::hex(0xf2eee5),
            )
        };

        View::new()
            .key("brand-mark")
            .a11y_hidden(true)
            .style(
                Style::new()
                    .size(14.0, 14.0)
                    .align(AlignItems::Center)
                    .justify(JustifyContent::Center),
            )
            .child(
                View::new()
                    .style(
                        Style::new()
                            .size(10.0, 10.0)
                            .rotate_degrees(45.0)
                            .corner_radius(Radius::Sm)
                            .gradient(inner, outer)
                            .gradient_angle_degrees(135.0)
                            .align(AlignItems::Center)
                            .justify(JustifyContent::Center),
                    )
                    .child(
                        View::new().style(
                            Style::new()
                                .size(4.0, 4.0)
                                .corner_radius(Radius::None)
                                .background(core),
                        ),
                    ),
            )
    }

    fn build_stage(&self, dark: bool, stacked: bool) -> View {
        let preset = self.preset.get();
        let blur = self.blur.get();
        let refraction = self.refraction.get();
        let vibrant = self.vibrant_text.get();
        let raw_caption = self.caption.get();
        let display_caption = if raw_caption.trim().is_empty() {
            DEFAULT_CAPTION
        } else {
            raw_caption.trim()
        };
        let (off_x, off_y) = self.card_offset.get();
        let is_dragging = self.dragging.get();
        let has_dragged = self.has_dragged.get();

        let backdrop = Self::build_stage_backdrop(dark);
        let lens_card = self.build_draggable_surface(
            preset,
            blur,
            refraction,
            vibrant,
            display_caption,
            off_x,
            off_y,
            is_dragging,
            dark,
        );

        let hint_color = if dark {
            Color::hex(0xf0eee9).with_alpha(if has_dragged { 0.26 } else { 0.48 })
        } else {
            Color::hex(0x1c1b19).with_alpha(if has_dragged { 0.24 } else { 0.44 })
        };

        let top_tag = View::new()
            .key("stage-tag")
            .a11y_hidden(true)
            .text("SDF · wgpu")
            .text_color(hint_color)
            .style(
                Style::new()
                    .position(Position::Absolute)
                    .left(12.0)
                    .top(10.0)
                    .font_size(10.0)
                    .pointer_events(false),
            );

        let bottom_hint = View::new()
            .key("stage-hint")
            .a11y_hidden(true)
            .text(if has_dragged {
                "Spring physics · 0 FPS idle"
            } else {
                "Drag surface across grid"
            })
            .text_color(hint_color)
            .style(
                Style::new()
                    .position(Position::Absolute)
                    .left(12.0)
                    .bottom(10.0)
                    .font_size(10.5)
                    .pointer_events(false),
            );

        let mut stage_style = Style::new()
            .position(Position::Relative)
            .flex_grow(1.0)
            .min_width(0.0)
            .min_height(0.0)
            .align(AlignItems::Center)
            .justify(JustifyContent::Center)
            .overflow(Overflow::Hidden);

        if stacked {
            stage_style = stage_style.width_percent(100.0).height(186.0);
        } else {
            stage_style = stage_style.height_percent(100.0);
        }

        View::new()
            .key("stage-canvas")
            .style(stage_style)
            .children(vec![backdrop, top_tag, bottom_hint, lens_card])
    }

    /// Crisp Studio-editorial architectural canvas: fine grid lines that make
    /// optical refraction unmistakable, a faceted Lumina gold/slate prism, and
    /// a high-contrast dark/light seam so vibrant text adapts per pixel.
    fn build_stage_backdrop(dark: bool) -> View {
        let (bg_a, bg_b) = if dark {
            (Color::hex(0x161512), Color::hex(0x1f1d18))
        } else {
            (Color::hex(0xf4f0e8), Color::hex(0xe8e1d3))
        };

        // High-contrast vertical luminance band on the right side of the stage.
        // Positioned at 43% from the right edge so the centered lens and its
        // bold caption straddle the seam at rest, showcasing vibrant text and
        // optical refraction immediately before dragging.
        let band_color = if dark {
            Color::hex(0xede7db)
        } else {
            Color::hex(0x1e1d1a)
        };
        let luminance_band = View::new()
            .key("stage-luminance-band")
            .a11y_hidden(true)
            .style(
                Style::new()
                    .position(Position::Absolute)
                    .right(0.0)
                    .top(0.0)
                    .width_percent(43.0)
                    .height_percent(100.0)
                    .background(band_color)
                    .pointer_events(false),
            );

        // Warm gold faceted diamond prism (Lumina mark echo) on the left-center.
        let gold_prism = View::new().key("stage-prism-gold").a11y_hidden(true).style(
            Style::new()
                .position(Position::Absolute)
                .left(34.0)
                .top(76.0)
                .size(116.0, 116.0)
                .rotate_degrees(45.0)
                .corner_radius(Radius::Lg)
                .gradient(
                    if dark {
                        Color::hex(0xf0ce7e)
                    } else {
                        Color::hex(0xe2b44b)
                    },
                    if dark {
                        Color::hex(0xb87622)
                    } else {
                        Color::hex(0xc48224)
                    },
                )
                .gradient_angle_degrees(135.0)
                .pointer_events(false),
        );

        // Cool slate-cobalt architectural plane for multi-hue optical bleed.
        let slate_plane = View::new()
            .key("stage-plane-slate")
            .a11y_hidden(true)
            .style(
                Style::new()
                    .position(Position::Absolute)
                    .left(18.0)
                    .bottom(44.0)
                    .size(136.0, 82.0)
                    .corner_radius(Radius::Lg)
                    .gradient(
                        if dark {
                            Color::hex(0x4b79a8).with_alpha(0.88)
                        } else {
                            Color::hex(0x5282b4).with_alpha(0.85)
                        },
                        if dark {
                            Color::hex(0x284361).with_alpha(0.84)
                        } else {
                            Color::hex(0x31567d).with_alpha(0.82)
                        },
                    )
                    .gradient_angle_degrees(140.0)
                    .pointer_events(false),
            );

        // Crisp accent bar crossing the dark/light seam horizontally.
        let horizon_bar = View::new()
            .key("stage-horizon-bar")
            .a11y_hidden(true)
            .style(
                Style::new()
                    .position(Position::Absolute)
                    .left(0.0)
                    .top_percent(50.0)
                    .width_percent(100.0)
                    .height(2.0)
                    .background(if dark {
                        Color::hex(0xe5be67).with_alpha(0.55)
                    } else {
                        Color::hex(0xc9932a).with_alpha(0.55)
                    })
                    .pointer_events(false),
            );

        // Architectural hairline grid — crisp straight lines make lens refraction pop.
        let line_color = if dark {
            Color::hex(0xf0eee9).with_alpha(0.15)
        } else {
            Color::hex(0x1c1b19).with_alpha(0.14)
        };
        let band_line_color = if dark {
            Color::hex(0x1c1b19).with_alpha(0.16)
        } else {
            Color::hex(0xf0eee9).with_alpha(0.16)
        };

        let mut children: Vec<View> = Vec::with_capacity(40);
        children.push(luminance_band);
        children.push(slate_plane);
        children.push(gold_prism);

        // Vertical grid hairlines across the stage.
        for i in 1..=14 {
            let x = i as f32 * 24.0;
            children.push(
                View::new().a11y_hidden(true).style(
                    Style::new()
                        .position(Position::Absolute)
                        .left(x)
                        .top(0.0)
                        .width(1.0)
                        .height_percent(100.0)
                        .background(if i >= 8 { band_line_color } else { line_color })
                        .pointer_events(false),
                ),
            );
        }

        // Horizontal grid hairlines across the stage.
        for j in 1..=16 {
            let y = j as f32 * 24.0;
            children.push(
                View::new().a11y_hidden(true).style(
                    Style::new()
                        .position(Position::Absolute)
                        .left(0.0)
                        .top(y)
                        .width_percent(100.0)
                        .height(1.0)
                        .background(line_color)
                        .pointer_events(false),
                ),
            );
        }

        children.push(horizon_bar);

        View::new()
            .key("stage-backdrop")
            .a11y_hidden(true)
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
            .children(children)
    }

    #[allow(clippy::too_many_arguments)]
    fn build_draggable_surface(
        &self,
        preset: usize,
        blur: f32,
        refraction: f32,
        vibrant: bool,
        caption: &str,
        off_x: f32,
        off_y: f32,
        is_dragging: bool,
        dark: bool,
    ) -> View {
        let material = self.build_surface_material(preset, blur, refraction, dark);
        let static_ink = if dark {
            Color::hex(0xf5f3ee)
        } else {
            Color::hex(0x161512)
        };
        let static_sub = static_ink.with_alpha(0.72);

        let grip = View::new().key("lens-grip").a11y_hidden(true).style(
            Style::new()
                .width(26.0)
                .height(3.0)
                .corner_radius(Radius::Full)
                .background(static_ink.with_alpha(0.32))
                .pointer_events(false),
        );

        let mut title_view = View::new()
            .key("lens-caption")
            .text(caption)
            .text_bold()
            .text_align(TextAlign::Center)
            .text_color(static_ink)
            .style(
                Style::new()
                    .width_percent(100.0)
                    .font_size(18.0)
                    .pointer_events(false),
            );
        if vibrant {
            title_view = title_view.text_vibrant_auto();
        }

        let ior = 1.0 + 0.65 * (refraction / 100.0).clamp(0.0, 1.0);
        let readout = if refraction > 0.5 {
            format!("{blur:.0}px blur · IOR {ior:.2}")
        } else {
            format!("{blur:.0}px blur · {}", PRESET_LABELS[preset])
        };

        let sub_color = if vibrant {
            static_ink.with_alpha(0.88)
        } else {
            static_sub
        };
        let mut sub_view = View::new()
            .key("lens-readout")
            .text(readout)
            .text_align(TextAlign::Center)
            .text_color(sub_color)
            .style(
                Style::new()
                    .width_percent(100.0)
                    .font_size(10.5)
                    .pointer_events(false),
            );
        if vibrant {
            sub_view = sub_view.text_vibrant_auto();
        }

        let phys_down = self.physics.clone();
        let offset_down = self.card_offset.clone();
        let dragging_down = self.dragging.clone();

        let phys_move = self.physics.clone();
        let offset_move = self.card_offset.clone();
        let dragged_move = self.has_dragged.clone();

        let phys_up = self.physics.clone();
        let dragging_up = self.dragging.clone();
        let offset_up = self.card_offset.clone();

        let (stage_w, stage_h) = self.stage_size.get();
        let card_left = ((stage_w - CARD_W) * 0.5 + off_x).round();
        let card_top = ((stage_h - CARD_H) * 0.5 + off_y).round();

        View::new()
            .key("draggable-surface")
            .label("Draggable optical glass surface")
            .style(
                Style::new()
                    .position(Position::Absolute)
                    .left(card_left)
                    .top(card_top)
                    .width(CARD_W)
                    .height(CARD_H)
                    .background(Color::TRANSPARENT)
                    .corner_radius(Radius::Xl)
                    .z_index(10.0)
                    .with_material(material)
                    .flex_direction(FlexDirection::Column)
                    .align(AlignItems::Center)
                    .justify(JustifyContent::SpaceBetween)
                    .padding_top(Space::Sm)
                    .padding_bottom(Space::Sm)
                    .padding_left(Space::Md)
                    .padding_right(Space::Md)
                    .cursor(if is_dragging {
                        CursorStyle::Grabbing
                    } else {
                        CursorStyle::Grab
                    }),
            )
            .children(vec![
                grip,
                vstack([title_view, sub_view])
                    .gap(Space::Xs)
                    .align(AlignItems::Center)
                    .padding(Space::None)
                    .build()
                    .with_style(|s| s.width_percent(100.0).pointer_events(false)),
                View::new()
                    .a11y_hidden(true)
                    .style(Style::new().height(3.0).pointer_events(false)),
            ])
            .on_pointer_down(move |e: &PointerEvent| {
                let (cx, cy) = offset_down.get_untracked();
                let mut phys = phys_down.borrow_mut();
                phys.drag = Some(DragSession {
                    start_pointer: [e.x, e.y],
                    start_offset: [cx, cy],
                    last_pointer: [e.x, e.y],
                    velocity: [0.0, 0.0],
                });
                phys.spring_x.set_position(cx);
                phys.spring_y.set_position(cy);
                phys.spring_x.set_target(cx);
                phys.spring_y.set_target(cy);
                drop(phys);
                dragging_down.set(true);
                EventResult::ConsumeAndCapture
            })
            .on_pointer_move(move |e: &PointerEvent| {
                let mut phys = phys_move.borrow_mut();
                let Some(session) = phys.drag.as_mut() else {
                    return EventResult::Propagate;
                };
                let step_x = e.x - session.last_pointer[0];
                let step_y = e.y - session.last_pointer[1];
                session.velocity = [
                    session.velocity[0] * 0.5 + step_x * 28.0,
                    session.velocity[1] * 0.5 + step_y * 28.0,
                ];
                session.last_pointer = [e.x, e.y];
                let raw = [
                    session.start_offset[0] + (e.x - session.start_pointer[0]),
                    session.start_offset[1] + (e.y - session.start_pointer[1]),
                ];
                let clamped = phys.clamp_offset(raw);
                phys.has_dragged = true;
                phys.spring_x.set_position(clamped[0]);
                phys.spring_y.set_position(clamped[1]);
                phys.spring_x.set_target(clamped[0]);
                phys.spring_y.set_target(clamped[1]);
                drop(phys);
                dragged_move.set(true);
                offset_move.set((clamped[0], clamped[1]));
                EventResult::Consume
            })
            .on_pointer_up(move |_e: &PointerEvent| {
                let mut phys = phys_up.borrow_mut();
                let Some(session) = phys.drag.take() else {
                    return EventResult::Propagate;
                };
                let cur = offset_up.get_untracked();
                let target = phys.clamp_offset([
                    cur.0 + session.velocity[0] * 0.10,
                    cur.1 + session.velocity[1] * 0.10,
                ]);
                let motion = Transition::spring(Duration::from_millis(340), 0.16);
                phys.spring_x = Spring1D::new(cur.0)
                    .configure(motion)
                    .with_velocity(session.velocity[0] * 0.6);
                phys.spring_y = Spring1D::new(cur.1)
                    .configure(motion)
                    .with_velocity(session.velocity[1] * 0.6);
                phys.spring_x.set_target(target[0]);
                phys.spring_y.set_target(target[1]);
                drop(phys);
                dragging_up.set(false);
                // Nudge one tick so spring inertia runs cleanly to rest.
                offset_up.set((cur.0 + 0.01, cur.1));
                EventResult::Consume
            })
    }

    fn build_inspector(
        &self,
        theme: &dyn Theme,
        tc: &lumina_ui::theme::ThemeColors,
        idx: usize,
        dark: bool,
        stacked: bool,
    ) -> View {
        let preset_val = self.preset.get();
        let blur_val = self.blur.get();
        let refraction_val = self.refraction.get();

        let state_preset = self.clone();
        let state_reset = self.clone();

        let controls = with_control_size(ControlSize::Small, || {
            let preset_picker =
                segmented_control_controlled(&PRESET_LABELS, Some(preset_val), move |next| {
                    state_preset.apply_preset(next)
                })
                .key("material-preset")
                .label("Material preset")
                .full_width(true)
                .theme(theme)
                .build();

            let blur_row = vstack([
                hstack([
                    label("Blur").caption().secondary().theme(theme).build(),
                    spacer().into(),
                    label(format!("{blur_val:.0} px"))
                        .caption()
                        .theme(theme)
                        .build(),
                ])
                .align(AlignItems::Center)
                .padding(Space::None)
                .build(),
                slider(&self.blur)
                    .key("blur-slider")
                    .range(0.0, 36.0)
                    .theme(theme)
                    .build()
                    .label("Blur radius"),
            ])
            .gap(Space::Xs)
            .padding(Space::None)
            .build();

            let refraction_row = vstack([
                hstack([
                    label("Refraction")
                        .caption()
                        .secondary()
                        .theme(theme)
                        .build(),
                    spacer().into(),
                    label(format!("{refraction_val:.0}%"))
                        .caption()
                        .theme(theme)
                        .build(),
                ])
                .align(AlignItems::Center)
                .padding(Space::None)
                .build(),
                slider(&self.refraction)
                    .key("refraction-slider")
                    .range(0.0, 100.0)
                    .theme(theme)
                    .build()
                    .label("Optical refraction"),
            ])
            .gap(Space::Xs)
            .padding(Space::None)
            .build();

            let vibrant_row = toggle(&self.vibrant_text, "Vibrant text")
                .theme(theme)
                .build()
                .key("vibrant-toggle");

            let caption_row = vstack([
                label("Caption").caption().secondary().theme(theme).build(),
                text_input(&self.caption)
                    .key("surface-caption-input")
                    .placeholder("Surface label")
                    .theme(theme)
                    .build(),
            ])
            .gap(Space::Xs)
            .padding(Space::None)
            .build();

            let footer = hstack([
                button("Reset")
                    .variant(ButtonVariant::Secondary)
                    .theme(theme)
                    .build()
                    .on_click(move || state_reset.reset_all()),
                spacer().into(),
                label(Self::theme_subtitle(idx, dark))
                    .caption()
                    .tertiary()
                    .theme(theme)
                    .build(),
            ])
            .align(AlignItems::Center)
            .padding(Space::None)
            .build();

            vec![
                preset_picker,
                blur_row,
                refraction_row,
                divider().build(),
                vibrant_row,
                caption_row,
                spacer().into(),
                divider().build(),
                footer,
            ]
        });

        let inspector_bg = if idx == 0 {
            if dark {
                Color::hex(0x1f1e1a)
            } else {
                Color::hex(0xf5f2ea)
            }
        } else {
            tc.surface
        };

        let mut inspector = panel()
            .variant(PanelVariant::Content)
            .elevation(ShadowLevel::None)
            .flush()
            .corner_radius(Radius::None)
            .border(0.0, Color::TRANSPARENT)
            .background(inspector_bg)
            .padding(Space::Md)
            .gap(Space::Md)
            .theme(theme)
            .build(controls)
            .key("inspector-pane");

        if stacked {
            inspector =
                inspector.with_style(|s| s.width_percent(100.0).flex_grow(1.0).min_height(0.0));
        } else {
            inspector = inspector
                .with_style(|s| s.width(INSPECTOR_W).flex_shrink(0.0).height_percent(100.0));
        }

        inspector
    }
}

// ─── Web Theme Sync Helpers ─────────────────────────────────────────────────

#[cfg(target_arch = "wasm32")]
fn read_initial_dark() -> bool {
    let window = match web_sys::window() {
        Some(w) => w,
        None => return true,
    };
    let scheme = js_sys::Reflect::get(&window, &wasm_bindgen::JsValue::from_str("__lumina_scheme"))
        .ok()
        .and_then(|v| v.as_string())
        .or_else(|| {
            window
                .document()
                .and_then(|d| d.document_element())
                .and_then(|el| el.get_attribute("data-theme"))
        });
    !matches!(scheme.as_deref(), Some("light"))
}

#[cfg(not(target_arch = "wasm32"))]
fn read_initial_dark() -> bool {
    std::env::var("LUMINA_DEMO_THEME").as_deref() != Ok("light")
}

// ─── Entry Point ────────────────────────────────────────────────────────────

fn main() {
    let initial_dark = read_initial_dark();
    let state = DemoState::new(initial_dark);
    let last_theme = Cell::new((usize::MAX, false));

    // Seed ambient theme immediately so initial controls match before first build.
    ThemeContext::set_current(ThemeContext::from_boxed(
        DemoState::make_theme(0, initial_dark),
        DemoState::make_theme(0, initial_dark),
    ));

    let tick_state = state.clone();
    let layout_state = state.clone();
    let build_state = state.clone();
    let setup_state = state.clone();
    let clear_bg = state.clear_bg.clone();

    let _ = lumina_ui::app("Lumina Surface")
        .size(545, 436)
        .min_size(320, 320)
        .background_signal(&clear_bg)
        .on_setup(move |ctx| {
            #[cfg(target_arch = "wasm32")]
            {
                use wasm_bindgen::JsCast;
                use wasm_bindgen::closure::Closure;

                if let Some(renderer) = ctx.renderer() {
                    let _ = renderer.enable_font_fallback();
                }

                // Wire instant theme updates from parent page postMessage & __lumina_on_scheme.
                let win_handle = ctx.window().cloned();
                let is_dark_sig = setup_state.is_dark.clone();
                if let Some(window) = web_sys::window() {
                    let cb = Closure::<dyn FnMut(String)>::new(move |scheme: String| {
                        let dark = match scheme.as_str() {
                            "light" => false,
                            "dark" => true,
                            _ => return,
                        };
                        if is_dark_sig.get_untracked() != dark {
                            is_dark_sig.set(dark);
                            if let Some(w) = &win_handle {
                                w.request_redraw();
                            }
                        }
                    });
                    let _ = js_sys::Reflect::set(
                        &window,
                        &wasm_bindgen::JsValue::from_str("__lumina_on_scheme"),
                        cb.as_ref().unchecked_ref(),
                    );
                    cb.forget();

                    if let Ok(ev) = web_sys::Event::new("lumina-ready") {
                        let _ = window.dispatch_event(&ev);
                    }
                }
            }
            #[cfg(not(target_arch = "wasm32"))]
            {
                let _ = (ctx, &setup_state);
            }
        })
        .on_tick(move |dt| {
            tick_state.tick_spring(dt);
        })
        .after_layout(move |tree| {
            if let Some((_, root_rect)) = tree.view_by_key("demo-root") {
                let next = (root_rect.width.round(), root_rect.height.round());
                if next.0 > 1.0 && next.1 > 1.0 && layout_state.viewport.get_untracked() != next {
                    layout_state.viewport.set(next);
                }
            }
            if let Some((_, stage_rect)) = tree.view_by_key("stage-canvas")
                && stage_rect.width > 1.0
                && stage_rect.height > 1.0
            {
                let next_stage = (stage_rect.width.round(), stage_rect.height.round());
                {
                    let mut phys = layout_state.physics.borrow_mut();
                    phys.stage_size = [next_stage.0, next_stage.1];
                }
                if layout_state.stage_size.get_untracked() != next_stage {
                    layout_state.stage_size.set(next_stage);
                }
            }
        })
        .build(move |_cx| build_state.build_ui(&last_theme))
        .run();
}
