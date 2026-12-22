//! Deterministic 48-frame synthetic `.lumina-trace` capture for the browser
//! Trace Scope showcase.
//!
//! Built directly as structured `TraceCapture` frames with exact microsecond
//! timestamps (zero `thread::sleep`), then round-tripped through the binary
//! `.lumina-trace` v1 codec so every lens exercises the real decode + index
//! pipeline.

use std::collections::HashMap;

use lumina_devtools::trace::{
    CallsiteInfo, CallsiteKind, FieldEntry, FieldValue, FrameChunk, TraceCapture,
    TraceCaptureMetadata, TraceLevel, TraceRecord, TraceSession, WireframeNode,
};

struct Builder {
    strings: Vec<String>,
    str_map: HashMap<String, u32>,
    callsites: Vec<CallsiteInfo>,
    next_wire: u64,
}

impl Builder {
    fn new() -> Self {
        Self {
            strings: Vec::new(),
            str_map: HashMap::new(),
            callsites: Vec::new(),
            next_wire: 1,
        }
    }

    fn s(&mut self, value: &str) -> u32 {
        if let Some(&idx) = self.str_map.get(value) {
            return idx;
        }
        let idx = self.strings.len() as u32;
        self.strings.push(value.to_owned());
        self.str_map.insert(value.to_owned(), idx);
        idx
    }

    fn cs(&mut self, name: &str, target: &str, level: TraceLevel, kind: CallsiteKind) -> u32 {
        let id = self.callsites.len() as u32;
        let name_i = self.s(name);
        let target_i = self.s(target);
        self.callsites.push(CallsiteInfo {
            id,
            name: name_i,
            target: target_i,
            level,
            kind,
            file: None,
            line: None,
        });
        id
    }

    fn wid(&mut self) -> u64 {
        let id = self.next_wire;
        self.next_wire += 1;
        id
    }
}

/// Builds a realistic 48-frame capture featuring steady 60 Hz frames, tooltip
/// and submenu interactions, a drag-and-drop sequence, and a 23.8 ms layout
/// churn + DualFilter blur + glyph-shelf eviction spike on frame #29.
pub fn build_sample_session() -> TraceSession {
    let mut b = Builder::new();

    let cs_frame = b.cs(
        "lumina.frame",
        "lumina::engine",
        TraceLevel::Trace,
        CallsiteKind::Span,
    );
    let cs_input = b.cs(
        "ViewTree::handle_window_event",
        "lumina::layout::view_tree_winit",
        TraceLevel::Trace,
        CallsiteKind::Span,
    );
    let cs_layout = b.cs(
        "ViewTree::compute_layout_with_text",
        "lumina::layout::view_tree",
        TraceLevel::Trace,
        CallsiteKind::Span,
    );
    let cs_diff = b.cs(
        "view_tree_diff_with_text",
        "lumina::layout::view_tree",
        TraceLevel::Debug,
        CallsiteKind::Span,
    );
    let cs_app = b.cs(
        "sync_inventory_rows",
        "inventory_studio::sync",
        TraceLevel::Info,
        CallsiteKind::Span,
    );
    let cs_comp = b.cs(
        "Compositor::render_clipped_quads",
        "lumina::compositor::clipped",
        TraceLevel::Trace,
        CallsiteKind::Span,
    );

    let cs_ev_drag = b.cs(
        "drag",
        "lumina::layout::drag",
        TraceLevel::Trace,
        CallsiteKind::Event,
    );
    let cs_ev_overlay = b.cs(
        "overlay",
        "lumina_ui::overlay::resolver",
        TraceLevel::Debug,
        CallsiteKind::Event,
    );
    let cs_ev_menu = b.cs(
        "menu",
        "lumina_ui::widgets::menu",
        TraceLevel::Debug,
        CallsiteKind::Event,
    );
    let cs_ev_back = b.cs(
        "back",
        "lumina_ui::back",
        TraceLevel::Debug,
        CallsiteKind::Event,
    );
    let cs_ev_diff = b.cs(
        "diff",
        "lumina::layout::view_tree",
        TraceLevel::Debug,
        CallsiteKind::Event,
    );
    let cs_ev_dmg = b.cs(
        "damage",
        "lumina::engine::damage",
        TraceLevel::Trace,
        CallsiteKind::Event,
    );
    let cs_ev_quad = b.cs(
        "quad",
        "lumina::compositor::diagnostics",
        TraceLevel::Trace,
        CallsiteKind::Event,
    );
    let cs_ev_text = b.cs(
        "text",
        "lumina::compositor::diagnostics",
        TraceLevel::Trace,
        CallsiteKind::Event,
    );
    let cs_ev_gpu = b.cs(
        "gpu",
        "lumina::compositor::frame_capture",
        TraceLevel::Debug,
        CallsiteKind::Event,
    );
    let cs_ev_blur = b.cs(
        "blur",
        "lumina::backend::pipelines::blur_plan",
        TraceLevel::Debug,
        CallsiteKind::Event,
    );
    let cs_ev_shelf = b.cs(
        "shelf",
        "lumina::text::shelf_packer",
        TraceLevel::Debug,
        CallsiteKind::Event,
    );
    let cs_ev_warn = b.cs(
        "warn",
        "inventory_studio::sync",
        TraceLevel::Warn,
        CallsiteKind::Event,
    );

    // Interned field names & repeated labels
    let f_created = b.s("created");
    let f_style = b.s("style_updated");
    let f_children = b.s("children_updated");
    let f_reused = b.s("fully_reused");
    let f_rect = b.s("rect");
    let f_view_id = b.s("view_id");
    let f_instances = b.s("instances");
    let f_batches = b.s("batches");
    let f_has_blur = b.s("has_blur");
    let f_mat_count = b.s("material_count");
    let f_buffer = b.s("buffer");
    let f_glyphs = b.s("glyphs");
    let f_pipeline = b.s("pipeline");
    let f_gpu_frame = b.s("gpu_frame");
    let f_gpu_us = b.s("gpu_us");
    let f_pass = b.s("pass");
    let f_gpu_total = b.s("gpu_total_us");
    let f_rows = b.s("rows");

    let s_bg = b.s("background");
    let s_fg = b.s("foreground");
    let s_styled = b.s("styled");
    let s_role = b.s("GenericContainer");

    let m_diff = b.s("layout diff with text complete");
    let m_dmg = b.s("Damage region marked");
    let m_quad = b.s("quad buffer upload");
    let m_text = b.s("text buffer upload");
    let m_gpu_pass = b.s("GPU pass timing");
    let m_gpu_frame = b.s("GPU frame timing");
    let m_tooltip = b.s("tooltip shown");
    let m_submenu = b.s("menu: submenu opened");
    let m_back = b.s("back request consumed by overlay layer");
    let m_dismiss = b.s("overlay dismissed");
    let m_drag_new = b.s("DragInteraction::new — pending");
    let m_drag_enter = b.s("DragInteraction — entered target");
    let m_drag_drop = b.s("DragInteraction — dropped on target");
    let m_dual = b.s("Kawase cannot reach sigma; escalating to DualFilter");
    let m_shelf = b.s("Evicted a glyph atlas shelf");
    let m_unkeyed = b.s("unkeyed repeater rebuilt 18 rows");

    let p_shape = b.s("shape_pass");
    let p_blur = b.s("dual_filter_blur");
    let p_text = b.s("styled_text");
    let p_comp = b.s("composite");

    let k_root = b.s("app_root");
    let k_sidebar = b.s("sidebar");
    let k_main = b.s("main_area");
    let k_toolbar = b.s("toolbar");
    let k_grid = b.s("content_grid");
    let k_orders = b.s("card_orders");
    let k_metrics = b.s("card_metrics");
    let k_insp = b.s("card_inspector");

    let wireframe = vec![
        WireframeNode {
            view_id: 1,
            parent_id: None,
            key: Some(k_root),
            role: s_role,
            bounds: [0.0, 0.0, 1280.0, 800.0],
        },
        WireframeNode {
            view_id: 2,
            parent_id: Some(1),
            key: Some(k_sidebar),
            role: s_role,
            bounds: [0.0, 0.0, 240.0, 800.0],
        },
        WireframeNode {
            view_id: 3,
            parent_id: Some(1),
            key: Some(k_main),
            role: s_role,
            bounds: [240.0, 0.0, 1040.0, 800.0],
        },
        WireframeNode {
            view_id: 4,
            parent_id: Some(3),
            key: Some(k_toolbar),
            role: s_role,
            bounds: [240.0, 0.0, 1040.0, 48.0],
        },
        WireframeNode {
            view_id: 5,
            parent_id: Some(3),
            key: Some(k_grid),
            role: s_role,
            bounds: [240.0, 48.0, 1040.0, 752.0],
        },
        WireframeNode {
            view_id: 6,
            parent_id: Some(5),
            key: Some(k_orders),
            role: s_role,
            bounds: [264.0, 72.0, 320.0, 260.0],
        },
        WireframeNode {
            view_id: 7,
            parent_id: Some(5),
            key: Some(k_metrics),
            role: s_role,
            bounds: [600.0, 72.0, 360.0, 260.0],
        },
        WireframeNode {
            view_id: 8,
            parent_id: Some(5),
            key: Some(k_insp),
            role: s_role,
            bounds: [976.0, 72.0, 280.0, 520.0],
        },
    ];

    let mut frames = Vec::with_capacity(48);
    let mut clock_us: u64 = 0;

    for frame in 1_u64..=48 {
        let is_spike = frame == 29;
        let is_menu = frame == 14 || frame == 18;
        let is_drag = (24..=29).contains(&frame);

        let start_us = clock_us;
        let mut cursor = start_us;
        let mut records = Vec::with_capacity(32);

        let f_id = b.wid();
        records.push(TraceRecord::SpanOpen {
            wire_id: f_id,
            parent_id: None,
            callsite_id: cs_frame,
            ts_us: start_us,
            fields: Vec::new(),
        });

        // Input span
        let in_id = b.wid();
        let in_dur = if is_spike || is_menu { 90 } else { 35 };
        records.push(TraceRecord::SpanOpen {
            wire_id: in_id,
            parent_id: Some(f_id),
            callsite_id: cs_input,
            ts_us: cursor,
            fields: Vec::new(),
        });
        if frame == 10 {
            records.push(TraceRecord::Event {
                span_id: Some(in_id),
                callsite_id: cs_ev_overlay,
                ts_us: cursor + 15,
                message: Some(m_tooltip),
                fields: Vec::new(),
            });
        }
        if frame == 14 {
            records.push(TraceRecord::Event {
                span_id: Some(in_id),
                callsite_id: cs_ev_menu,
                ts_us: cursor + 20,
                message: Some(m_submenu),
                fields: Vec::new(),
            });
        }
        if frame == 18 {
            records.push(TraceRecord::Event {
                span_id: Some(in_id),
                callsite_id: cs_ev_back,
                ts_us: cursor + 20,
                message: Some(m_back),
                fields: Vec::new(),
            });
            records.push(TraceRecord::Event {
                span_id: Some(in_id),
                callsite_id: cs_ev_overlay,
                ts_us: cursor + 35,
                message: Some(m_dismiss),
                fields: Vec::new(),
            });
        }
        if frame == 24 {
            records.push(TraceRecord::Event {
                span_id: Some(in_id),
                callsite_id: cs_ev_drag,
                ts_us: cursor + 12,
                message: Some(m_drag_new),
                fields: vec![FieldEntry {
                    name: f_view_id,
                    value: FieldValue::ViewId(6),
                }],
            });
        }
        if frame == 26 {
            records.push(TraceRecord::Event {
                span_id: Some(in_id),
                callsite_id: cs_ev_drag,
                ts_us: cursor + 12,
                message: Some(m_drag_enter),
                fields: vec![FieldEntry {
                    name: f_view_id,
                    value: FieldValue::ViewId(7),
                }],
            });
        }
        if is_spike {
            records.push(TraceRecord::Event {
                span_id: Some(in_id),
                callsite_id: cs_ev_drag,
                ts_us: cursor + 25,
                message: Some(m_drag_drop),
                fields: vec![FieldEntry {
                    name: f_view_id,
                    value: FieldValue::ViewId(7),
                }],
            });
        }
        cursor += in_dur;
        records.push(TraceRecord::SpanClose {
            wire_id: in_id,
            duration_us: in_dur,
        });

        // Layout + Diff span
        let lay_id = b.wid();
        let lay_dur = if is_spike {
            14_400
        } else if is_menu {
            2_600
        } else {
            780
        };
        records.push(TraceRecord::SpanOpen {
            wire_id: lay_id,
            parent_id: Some(f_id),
            callsite_id: cs_layout,
            ts_us: cursor,
            fields: Vec::new(),
        });
        if is_spike || is_menu {
            let diff_id = b.wid();
            let diff_dur = lay_dur - 120;
            records.push(TraceRecord::SpanOpen {
                wire_id: diff_id,
                parent_id: Some(lay_id),
                callsite_id: cs_diff,
                ts_us: cursor + 40,
                fields: Vec::new(),
            });
            let (cr, st, ch, re) = if is_spike {
                (18, 9, 4, 69)
            } else {
                (3, 2, 1, 94)
            };
            records.push(TraceRecord::Event {
                span_id: Some(diff_id),
                callsite_id: cs_ev_diff,
                ts_us: cursor + diff_dur,
                message: Some(m_diff),
                fields: vec![
                    FieldEntry {
                        name: f_created,
                        value: FieldValue::U64(cr),
                    },
                    FieldEntry {
                        name: f_style,
                        value: FieldValue::U64(st),
                    },
                    FieldEntry {
                        name: f_children,
                        value: FieldValue::U64(ch),
                    },
                    FieldEntry {
                        name: f_reused,
                        value: FieldValue::U64(re),
                    },
                ],
            });
            records.push(TraceRecord::SpanClose {
                wire_id: diff_id,
                duration_us: diff_dur,
            });
        } else {
            records.push(TraceRecord::Event {
                span_id: Some(lay_id),
                callsite_id: cs_ev_diff,
                ts_us: cursor + 500,
                message: Some(m_diff),
                fields: vec![
                    FieldEntry {
                        name: f_created,
                        value: FieldValue::U64(0),
                    },
                    FieldEntry {
                        name: f_style,
                        value: FieldValue::U64(1),
                    },
                    FieldEntry {
                        name: f_children,
                        value: FieldValue::U64(0),
                    },
                    FieldEntry {
                        name: f_reused,
                        value: FieldValue::U64(99),
                    },
                ],
            });
        }
        cursor += lay_dur;
        records.push(TraceRecord::SpanClose {
            wire_id: lay_id,
            duration_us: lay_dur,
        });

        // User app span on spike frame
        if is_spike {
            let app_id = b.wid();
            let app_dur = 6_250;
            records.push(TraceRecord::SpanOpen {
                wire_id: app_id,
                parent_id: Some(f_id),
                callsite_id: cs_app,
                ts_us: cursor,
                fields: vec![FieldEntry {
                    name: f_rows,
                    value: FieldValue::U64(240),
                }],
            });
            records.push(TraceRecord::Event {
                span_id: Some(app_id),
                callsite_id: cs_ev_warn,
                ts_us: cursor + 4_100,
                message: Some(m_unkeyed),
                fields: vec![FieldEntry {
                    name: f_rows,
                    value: FieldValue::U64(240),
                }],
            });
            cursor += app_dur;
            records.push(TraceRecord::SpanClose {
                wire_id: app_id,
                duration_us: app_dur,
            });
        }

        // Compositor span
        let comp_id = b.wid();
        let comp_dur = if is_spike {
            3_050
        } else if is_drag {
            1_150
        } else {
            920
        };
        records.push(TraceRecord::SpanOpen {
            wire_id: comp_id,
            parent_id: Some(f_id),
            callsite_id: cs_comp,
            ts_us: cursor,
            fields: Vec::new(),
        });
        if is_spike {
            for rect in [
                [264.0_f32, 72.0, 320.0, 260.0],
                [600.0, 72.0, 360.0, 260.0],
                [240.0, 0.0, 1040.0, 48.0],
            ] {
                records.push(TraceRecord::Event {
                    span_id: Some(comp_id),
                    callsite_id: cs_ev_dmg,
                    ts_us: cursor + 200,
                    message: Some(m_dmg),
                    fields: vec![FieldEntry {
                        name: f_rect,
                        value: FieldValue::Rect(rect),
                    }],
                });
            }
            records.push(TraceRecord::Event {
                span_id: Some(comp_id),
                callsite_id: cs_ev_blur,
                ts_us: cursor + 600,
                message: Some(m_dual),
                fields: Vec::new(),
            });
            records.push(TraceRecord::Event {
                span_id: Some(comp_id),
                callsite_id: cs_ev_shelf,
                ts_us: cursor + 900,
                message: Some(m_shelf),
                fields: Vec::new(),
            });
            records.push(TraceRecord::Event {
                span_id: Some(comp_id),
                callsite_id: cs_ev_quad,
                ts_us: cursor + 1_200,
                message: Some(m_quad),
                fields: vec![
                    FieldEntry {
                        name: f_instances,
                        value: FieldValue::U64(168),
                    },
                    FieldEntry {
                        name: f_batches,
                        value: FieldValue::U64(14),
                    },
                    FieldEntry {
                        name: f_has_blur,
                        value: FieldValue::Bool(true),
                    },
                    FieldEntry {
                        name: f_mat_count,
                        value: FieldValue::U64(5),
                    },
                    FieldEntry {
                        name: f_buffer,
                        value: FieldValue::Str(s_fg),
                    },
                ],
            });
            records.push(TraceRecord::Event {
                span_id: Some(comp_id),
                callsite_id: cs_ev_text,
                ts_us: cursor + 1_600,
                message: Some(m_text),
                fields: vec![
                    FieldEntry {
                        name: f_glyphs,
                        value: FieldValue::U64(640),
                    },
                    FieldEntry {
                        name: f_pipeline,
                        value: FieldValue::Str(s_styled),
                    },
                ],
            });
        } else {
            let rect = if is_drag {
                [264.0_f32, 72.0, 320.0, 260.0]
            } else {
                [264.0, 72.0, 180.0, 44.0]
            };
            records.push(TraceRecord::Event {
                span_id: Some(comp_id),
                callsite_id: cs_ev_dmg,
                ts_us: cursor + 120,
                message: Some(m_dmg),
                fields: vec![FieldEntry {
                    name: f_rect,
                    value: FieldValue::Rect(rect),
                }],
            });
            records.push(TraceRecord::Event {
                span_id: Some(comp_id),
                callsite_id: cs_ev_quad,
                ts_us: cursor + 400,
                message: Some(m_quad),
                fields: vec![
                    FieldEntry {
                        name: f_instances,
                        value: FieldValue::U64(if is_drag { 124 } else { 96 }),
                    },
                    FieldEntry {
                        name: f_batches,
                        value: FieldValue::U64(if is_drag { 4 } else { 3 }),
                    },
                    FieldEntry {
                        name: f_has_blur,
                        value: FieldValue::Bool(is_drag),
                    },
                    FieldEntry {
                        name: f_mat_count,
                        value: FieldValue::U64(2),
                    },
                    FieldEntry {
                        name: f_buffer,
                        value: FieldValue::Str(if is_drag { s_fg } else { s_bg }),
                    },
                ],
            });
            records.push(TraceRecord::Event {
                span_id: Some(comp_id),
                callsite_id: cs_ev_text,
                ts_us: cursor + 600,
                message: Some(m_text),
                fields: vec![
                    FieldEntry {
                        name: f_glyphs,
                        value: FieldValue::U64(310),
                    },
                    FieldEntry {
                        name: f_pipeline,
                        value: FieldValue::Str(s_styled),
                    },
                ],
            });
        }
        cursor += comp_dur;
        records.push(TraceRecord::SpanClose {
            wire_id: comp_id,
            duration_us: comp_dur,
        });

        // 1-frame-delayed GPU timings aligned onto previous frame
        if frame > 1 {
            let prev = frame - 1;
            let prev_spike = prev == 29;
            let passes = [
                (p_shape, if prev_spike { 2140.0 } else { 620.0 }),
                (p_blur, if prev_spike { 1680.0 } else { 240.0 }),
                (p_text, if prev_spike { 920.0 } else { 380.0 }),
                (p_comp, 310.0),
            ];
            let mut total = 0.0;
            for (pass_str, us) in passes {
                total += us;
                records.push(TraceRecord::Event {
                    span_id: Some(f_id),
                    callsite_id: cs_ev_gpu,
                    ts_us: cursor,
                    message: Some(m_gpu_pass),
                    fields: vec![
                        FieldEntry {
                            name: f_gpu_frame,
                            value: FieldValue::U64(prev),
                        },
                        FieldEntry {
                            name: f_gpu_us,
                            value: FieldValue::F64(us),
                        },
                        FieldEntry {
                            name: f_pass,
                            value: FieldValue::Str(pass_str),
                        },
                    ],
                });
            }
            records.push(TraceRecord::Event {
                span_id: Some(f_id),
                callsite_id: cs_ev_gpu,
                ts_us: cursor,
                message: Some(m_gpu_frame),
                fields: vec![
                    FieldEntry {
                        name: f_gpu_frame,
                        value: FieldValue::U64(prev),
                    },
                    FieldEntry {
                        name: f_gpu_total,
                        value: FieldValue::F64(total),
                    },
                ],
            });
        }

        let end_us = cursor;
        records.push(TraceRecord::SpanClose {
            wire_id: f_id,
            duration_us: end_us.saturating_sub(start_us),
        });

        frames.push(FrameChunk {
            frame_number: frame,
            start_us,
            end_us,
            viewport: (1280, 800),
            dropped_before: 0,
            records,
            wireframe: if frame == 1 {
                Some(wireframe.clone())
            } else {
                None
            },
        });
        clock_us = start_us + 16_667_u64.max(end_us - start_us + 200);
    }

    let mut metadata = TraceCaptureMetadata::default();
    metadata.app_name = String::from("inventory-studio");
    metadata.platform = String::from("webgpu-demo");
    metadata.target_fps = 60.0;
    metadata.viewport = (1280, 800);

    let capture = TraceCapture {
        metadata,
        strings: b.strings,
        callsites: b.callsites,
        frames,
    };
    let encoded = capture.encode_bytes();
    TraceCapture::decode_bytes(&encoded)
        .unwrap_or(capture)
        .into_session()
}
