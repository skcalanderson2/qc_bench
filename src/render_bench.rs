//! Procedural 15 mK Cryogenic QPU Chip & Waveguide Circuit Renderer (`egui::Painter`).

use crate::model::*;
use crate::quantum::phase_color_and_glyph;
use crate::sim::{ChipSim, DragStrokeMode};
use egui::{
    Align2, Color32, CornerRadius, FontId, Painter, Pos2, Rect, Sense, Stroke, StrokeKind, Ui, Vec2,
};

pub struct BenchAction {
    pub inspect_doc: Option<&'static str>,
}

/// Draws a procedural 3-star badge without relying on missing Unicode star glyphs.
pub fn draw_star_trio(p: &Painter, left_center: Pos2, star_r: f32, earned: u8) {
    let spacing = star_r * 2.45;
    for i in 0..3u8 {
        let cx = left_center.x + star_r + (i as f32) * spacing;
        let cy = left_center.y;
        let lit = i < earned;
        let fill = if lit {
            ACCENT_AMBER
        } else {
            Color32::from_rgb(30, 38, 52)
        };
        let stroke = if lit {
            Color32::from_rgb(255, 232, 130)
        } else {
            Color32::from_rgb(68, 82, 104)
        };
        let mut pts = Vec::with_capacity(10);
        for k in 0..10 {
            let ang = -std::f32::consts::FRAC_PI_2 + (k as f32) * std::f32::consts::PI / 5.0;
            let r = if k % 2 == 0 { star_r } else { star_r * 0.44 };
            pts.push(Pos2::new(cx + r * ang.cos(), cy + r * ang.sin()));
        }
        // Draw 5 triangles from center to perimeter segments (convex-safe star!)
        let center = Pos2::new(cx, cy);
        for k in 0..10 {
            let a = pts[k];
            let b = pts[(k + 1) % 10];
            p.add(egui::Shape::convex_polygon(
                vec![center, a, b],
                fill,
                Stroke::NONE,
            ));
        }
        p.add(egui::Shape::closed_line(pts, Stroke::new(1.1_f32, stroke)));
    }
}

pub fn draw_qpu_bench(ui: &mut Ui, sim: &mut ChipSim, allow_input: bool) -> BenchAction {
    let mut action = BenchAction { inspect_doc: None };

    // Top pinned Cryogenic QPU HUD bar
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = 6.0;

        // Live State Preview [L]
        let prev_on = sim.align_preview;
        let prev_btn = egui::Button::new(
            egui::RichText::new(if prev_on {
                "PREVIEW: ON [L]"
            } else {
                "PREVIEW: OFF [L]"
            })
            .strong()
            .size(10.5)
            .color(if prev_on { BG_DARK } else { ACCENT_CYAN }),
        )
        .fill(if prev_on {
            ACCENT_CYAN
        } else {
            Color32::from_rgb(18, 30, 44)
        })
        .stroke(Stroke::new(1.0_f32, ACCENT_CYAN))
        .corner_radius(CornerRadius::same(4))
        .min_size(Vec2::new(108.0, 22.0));
        if ui
            .add_enabled(allow_input, prev_btn)
            .on_hover_text("Toggle Live Ideal Statevector & Bloch Preview while editing [L]")
            .clicked()
        {
            sim.align_preview = !sim.align_preview;
            sim.pending_sfx.push(crate::sim::SfxEvent::Select);
        }

        // Undo / Redo pills (ASCII-safe)
        let u_en = allow_input && sim.can_undo();
        let u_btn = egui::Button::new(
            egui::RichText::new("UNDO")
                .strong()
                .size(10.0)
                .color(if u_en { TEXT_WHITE } else { TEXT_MUTED }),
        )
        .fill(PANEL_BG)
        .stroke(Stroke::new(1.0_f32, GRID_LINE))
        .corner_radius(CornerRadius::same(4))
        .min_size(Vec2::new(46.0, 22.0));
        if ui
            .add_enabled(u_en, u_btn)
            .on_hover_text("Undo last gate edit [Cmd/Ctrl+Z]")
            .clicked()
        {
            sim.undo();
        }

        let r_en = allow_input && sim.can_redo();
        let r_btn = egui::Button::new(
            egui::RichText::new("REDO")
                .strong()
                .size(10.0)
                .color(if r_en { TEXT_WHITE } else { TEXT_MUTED }),
        )
        .fill(PANEL_BG)
        .stroke(Stroke::new(1.0_f32, GRID_LINE))
        .corner_radius(CornerRadius::same(4))
        .min_size(Vec2::new(46.0, 22.0));
        if ui
            .add_enabled(r_en, r_btn)
            .on_hover_text("Redo gate edit [Cmd/Ctrl+Shift+Z]")
            .clicked()
        {
            sim.redo();
        }

        // Gate & Depth counter vs Par + Physical QPU Pulse / Coherence Budget HUD
        let used = sim.user_placed_count();
        let depth = sim.circuit_depth();
        let par_str = if sim.sandbox_mode && !sim.challenge_mode {
            format!("GATES: {used}  |  DEPTH: {depth}")
        } else {
            let par = if sim.challenge_mode {
                sim.challenge_par
            } else {
                sim.current_level().par_gates
            };
            format!("GATES: {used} (PAR {par})  |  DEPTH: {depth}")
        };
        ui.label(
            egui::RichText::new(par_str)
                .monospace()
                .size(11.0)
                .color(ACCENT_AMBER),
        );

        let (pulse_ns, virt_z_cnt) = sim.physical_schedule_ns();
        let t2_pct = (pulse_ns as f64 / 80_000.0) * 100.0; // 80 us superconducting T2 window
        let budget_col = if t2_pct < 2.0 {
            ACCENT_GREEN
        } else if t2_pct < 8.0 {
            ACCENT_AMBER
        } else {
            ACCENT_RED
        };
        let vz_tag = if virt_z_cnt > 0 {
            format!("  [{virt_z_cnt} Virt-Z 0ns]")
        } else {
            String::new()
        };
        ui.label(
            egui::RichText::new(format!(" |  PULSE: {pulse_ns}ns ({t2_pct:.2}% T2){vz_tag}"))
                .monospace()
                .size(10.5)
                .color(budget_col),
        )
        .on_hover_text(format!(
            "Physical Superconducting QPU Schedule: {pulse_ns} ns / 80,000 ns T2 coherence window ({t2_pct:.2}%)\n\
             Zero-Time Virtual-Z Gates on Chip: {virt_z_cnt} (Z & Dial Rz execute in 0ns FPGA frame software!)\n\
             Hardware Timings: 1Q=20ns | Echo=40ns | 2Q=60ns | Feedforward=80ns | SWAP=140ns | CCX/CSWAP=220ns | MCM=350ns"
        ));

        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            if sim.sandbox_mode && !sim.challenge_mode {
                // Sandbox quick Qubit / Column resize buttons
                for (lbl, dq, dc) in [("+T", 0isize, 2isize), ("-T", 0, -2), ("+Q", 1, 0), ("-Q", -1, 0)] {
                    let btn = egui::Button::new(
                        egui::RichText::new(lbl).strong().size(10.0).color(ACCENT_PURPLE),
                    )
                    .fill(Color32::from_rgb(28, 22, 46))
                    .stroke(Stroke::new(1.0_f32, ACCENT_PURPLE))
                    .corner_radius(CornerRadius::same(4))
                    .min_size(Vec2::new(28.0, 21.0));
                    if ui
                        .add_enabled(allow_input, btn)
                        .on_hover_text("Resize Sandbox QPU qubits (1..8) or time columns (4..36)")
                        .clicked()
                    {
                        let nq = (sim.num_qubits as isize + dq).clamp(1, MAX_QUBITS as isize) as usize;
                        let nc = (sim.num_cols as isize + dc).clamp(4, MAX_COLS as isize) as usize;
                        sim.resize_sandbox_grid(nq, nc);
                        sim.pending_sfx.push(crate::sim::SfxEvent::Select);
                    }
                }
            }

            let topo_txt = if sim.restricted_topology {
                "COUPLED TOPOLOGY"
            } else {
                "ALL-TO-ALL"
            };
            let topo_col = if sim.restricted_topology {
                ACCENT_ORANGE
            } else {
                ACCENT_TEAL
            };
            ui.label(
                egui::RichText::new(format!(
                    "{topo_txt}  |  {}Q x {}T",
                    sim.num_qubits, sim.num_cols
                ))
                .monospace()
                .size(10.5)
                .color(topo_col),
            );
        });
    });
    ui.add_space(4.0);

    // Solid scrollbars when circuit exceeds viewport
    let mut style = (*ui.ctx().style()).clone();
    style.spacing.scroll = egui::style::ScrollStyle::solid();
    ui.set_style(style);

    let avail = ui.available_size();
    let left_port_w = 88.0_f32;
    let right_port_w = 104.0_f32;
    let top_ruler_h = 26.0_f32;
    let pad = 12.0_f32;

    let content_w = (left_port_w + (sim.num_cols as f32) * BENCH_TILE_PX + right_port_w + pad * 2.0)
        .max(avail.x);
    let content_h = (top_ruler_h + (sim.num_qubits as f32) * BENCH_TILE_PX + pad * 2.0)
        .max(avail.y);

    egui::ScrollArea::both()
        .id_salt("qpu_bench_scroll")
        .drag_to_scroll(false)
        .auto_shrink([false, false])
        .show(ui, |ui| {
            let (canvas_rect, resp) =
                ui.allocate_exact_size(Vec2::new(content_w, content_h), Sense::click_and_drag());
            let p = ui.painter_at(canvas_rect);

            // Background machined cryo plate
            p.rect_filled(canvas_rect, CornerRadius::same(8), BG_DARK);
            p.rect_stroke(
                canvas_rect,
                CornerRadius::same(8),
                Stroke::new(1.0_f32, GRID_LINE),
                StrokeKind::Inside,
            );

            // Center the QPU die inside extra viewport space if window is spacious
            let board_w = left_port_w + (sim.num_cols as f32) * BENCH_TILE_PX + right_port_w;
            let board_h = top_ruler_h + (sim.num_qubits as f32) * BENCH_TILE_PX;
            let origin_x = canvas_rect.left() + ((content_w - board_w) * 0.5).max(pad);
            let origin_y = canvas_rect.top() + ((content_h - board_h) * 0.5).max(pad);

            let grid_left = origin_x + left_port_w;
            let grid_top = origin_y + top_ruler_h;
            let grid_rect = Rect::from_min_size(
                Pos2::new(grid_left, grid_top),
                Vec2::new(
                    (sim.num_cols as f32) * BENCH_TILE_PX,
                    (sim.num_qubits as f32) * BENCH_TILE_PX,
                ),
            );

            // Silicon/Sapphire Cryo Die Substrate
            p.rect_filled(grid_rect, CornerRadius::same(6), GRID_BG);
            p.rect_stroke(
                grid_rect,
                CornerRadius::same(6),
                Stroke::new(1.5_f32, Color32::from_rgb(44, 60, 84)),
                StrokeKind::Inside,
            );

            // Column nanosecond headers + subtle grid lines + breadboard cryo vias
            for c in 0..sim.num_cols {
                let cx = grid_left + (c as f32 + 0.5) * BENCH_TILE_PX;
                p.text(
                    Pos2::new(cx, origin_y + 6.0),
                    Align2::CENTER_TOP,
                    format!("t{c}"),
                    FontId::monospace(10.0),
                    TEXT_MUTED,
                );
                let x_line = grid_left + (c as f32) * BENCH_TILE_PX;
                if c > 0 {
                    p.line_segment(
                        [
                            Pos2::new(x_line, grid_rect.top()),
                            Pos2::new(x_line, grid_rect.bottom()),
                        ],
                        Stroke::new(1.0_f32, GRID_LINE),
                    );
                }
                for q in 0..=sim.num_qubits {
                    let vy = grid_top + (q as f32) * BENCH_TILE_PX;
                    p.circle_filled(Pos2::new(x_line, vy), 2.3, CHIP_VIA);
                }
            }

            // Draw physical QPU inter-rail coupler bridges when `restricted_topology` is enabled
            if sim.restricted_topology {
                for &(qa, qb) in &sim.couplers {
                    if qa < sim.num_qubits && qb < sim.num_qubits {
                        let ya = grid_top + (qa as f32 + 0.5) * BENCH_TILE_PX;
                        let yb = grid_top + (qb as f32 + 0.5) * BENCH_TILE_PX;
                        for c in 0..sim.num_cols {
                            let cx = grid_left + (c as f32 + 0.5) * BENCH_TILE_PX;
                            p.line_segment(
                                [Pos2::new(cx, ya), Pos2::new(cx, yb)],
                                Stroke::new(3.0_f32, Color32::from_rgba_unmultiplied(56, 189, 248, 26)),
                            );
                        }
                        // Left coupler bracket indicator
                        let bx = grid_left - 8.0;
                        p.line_segment(
                            [Pos2::new(bx, ya), Pos2::new(bx, yb)],
                            Stroke::new(2.2_f32, ACCENT_TEAL),
                        );
                        p.circle_filled(Pos2::new(bx, (ya + yb) * 0.5), 3.2, ACCENT_TEAL);
                    }
                }
            }

            // Horizontal gold superconducting coplanar waveguide rails + Left SMA Ports + Right Readouts
            let disp_reg = sim.displayed_register().clone();
            for q in 0..sim.num_qubits {
                let ry = grid_top + (q as f32 + 0.5) * BENCH_TILE_PX;
                if q > 0 {
                    let sep_y = grid_top + (q as f32) * BENCH_TILE_PX;
                    p.line_segment(
                        [
                            Pos2::new(grid_rect.left(), sep_y),
                            Pos2::new(grid_rect.right(), sep_y),
                        ],
                        Stroke::new(1.0_f32, Color32::from_rgb(25, 34, 48)),
                    );
                }

                // Coplanar waveguide ground shield + bright gold signal trace
                p.line_segment(
                    [
                        Pos2::new(grid_rect.left() - 10.0, ry),
                        Pos2::new(grid_rect.right() + 10.0, ry),
                    ],
                    Stroke::new(6.0_f32, Color32::from_rgb(36, 32, 22)),
                );
                p.line_segment(
                    [
                        Pos2::new(grid_rect.left() - 10.0, ry),
                        Pos2::new(grid_rect.right() + 10.0, ry),
                    ],
                    Stroke::new(2.2_f32, RAIL_GOLD),
                );

                // Left SMA Input Port
                let sma_rect = Rect::from_center_size(
                    Pos2::new(origin_x + left_port_w * 0.5 - 4.0, ry),
                    Vec2::new(74.0, 42.0),
                );
                let init_st = sim.init_states.get(q).copied().unwrap_or(InitState::Zero);
                p.rect_filled(sma_rect, CornerRadius::same(6), Color32::from_rgb(20, 28, 42));
                p.rect_stroke(
                    sma_rect,
                    CornerRadius::same(6),
                    Stroke::new(1.5_f32, init_st.color()),
                    StrokeKind::Inside,
                );
                p.text(
                    Pos2::new(sma_rect.left() + 7.0, ry - 8.0),
                    Align2::LEFT_CENTER,
                    format!("q[{q}]"),
                    FontId::monospace(10.5),
                    TEXT_MUTED,
                );
                p.text(
                    Pos2::new(sma_rect.right() - 7.0, ry - 8.0),
                    Align2::RIGHT_CENTER,
                    init_st.label(),
                    FontId::monospace(12.0),
                    init_st.color(),
                );
                p.text(
                    Pos2::new(sma_rect.center().x, ry + 10.0),
                    Align2::CENTER_CENTER,
                    if sim.sandbox_mode && !sim.challenge_mode {
                        "TAP: INIT"
                    } else {
                        "15mK IN"
                    },
                    FontId::proportional(9.0),
                    TEXT_MUTED,
                );

                if allow_input
                    && sim.sandbox_mode
                    && !sim.challenge_mode
                    && resp.clicked()
                    && resp
                        .interact_pointer_pos()
                        .is_some_and(|pt| sma_rect.contains(pt))
                {
                    sim.init_states[q] = sim.init_states[q].cycle_next();
                    sim.write_board_to_sandbox_bp();
                    sim.reset_pulse_state();
                    sim.pending_sfx.push(crate::sim::SfxEvent::Select);
                }

                // Right Dispersive Readout Resonator Capsule
                let bloch = disp_reg.qubit_bloch(q);
                let det_rect = Rect::from_center_size(
                    Pos2::new(grid_rect.right() + right_port_w * 0.5 + 4.0, ry),
                    Vec2::new(88.0, 46.0),
                );
                let det_col = if bloch.p1 > 0.85 {
                    ACCENT_RED
                } else if bloch.p1 < 0.15 {
                    ACCENT_CYAN
                } else {
                    ACCENT_GREEN
                };
                p.rect_filled(det_rect, CornerRadius::same(6), Color32::from_rgb(16, 23, 35));
                p.rect_stroke(
                    det_rect,
                    CornerRadius::same(6),
                    Stroke::new(1.4_f32, det_col),
                    StrokeKind::Inside,
                );
                p.text(
                    Pos2::new(det_rect.left() + 7.0, ry - 10.0),
                    Align2::LEFT_CENTER,
                    format!("P1:{:>3.0}%", bloch.p1 * 100.0),
                    FontId::monospace(10.5),
                    TEXT_WHITE,
                );
                // Mini purity / Z bar
                let bar_bg = Rect::from_min_size(
                    Pos2::new(det_rect.left() + 7.0, ry + 3.0),
                    Vec2::new(det_rect.width() - 14.0, 6.0),
                );
                p.rect_filled(bar_bg, CornerRadius::same(3), Color32::from_rgb(28, 38, 54));
                let fill_w = (bar_bg.width() * (bloch.p1 as f32)).clamp(0.0, bar_bg.width());
                if fill_w > 0.5 {
                    p.rect_filled(
                        Rect::from_min_size(bar_bg.min, Vec2::new(fill_w, 6.0)),
                        CornerRadius::same(3),
                        det_col,
                    );
                }
                let pur_lbl = if bloch.purity < 0.75 {
                    "ENTANGLED"
                } else {
                    "PURE"
                };
                p.text(
                    Pos2::new(det_rect.center().x, ry + 15.5),
                    Align2::CENTER_CENTER,
                    pur_lbl,
                    FontId::proportional(8.8),
                    if bloch.purity < 0.75 {
                        ACCENT_PURPLE
                    } else {
                        TEXT_MUTED
                    },
                );
            }

            // Draw glowing pairwise Entanglement Chords near the readout side!
            for qa in 0..sim.num_qubits {
                for qb in (qa + 1)..sim.num_qubits {
                    let ent = disp_reg.pair_entanglement(qa, qb);
                    if ent > 0.08 {
                        let ya = grid_top + (qa as f32 + 0.5) * BENCH_TILE_PX;
                        let yb = grid_top + (qb as f32 + 0.5) * BENCH_TILE_PX;
                        let x_base = grid_rect.right() + 4.0;
                        let bulge = 14.0 + (qb - qa) as f32 * 7.0;
                        let alpha = (ent * 225.0).clamp(45.0, 235.0) as u8;
                        let chord_col =
                            Color32::from_rgba_unmultiplied(167, 139, 250, alpha);
                        let mut pts = Vec::with_capacity(17);
                        for k in 0..=16 {
                            let t = k as f32 / 16.0;
                            let ang = t * std::f32::consts::PI;
                            pts.push(Pos2::new(
                                x_base - ang.sin() * bulge,
                                ya + (yb - ya) * t,
                            ));
                        }
                        p.add(egui::Shape::line(pts, Stroke::new(2.6_f32, chord_col)));
                    }
                }
            }

            // Cell Hazards (drawn beneath gates so gates placed inside ANHARM/DEPHASE remain legible!)
            for &(col, q, haz) in &sim.hazards {
                if col >= sim.num_cols || q >= sim.num_qubits {
                    continue;
                }
                let cell = cell_rect(grid_left, grid_top, col, q).shrink(5.0);
                let hc = haz.color();
                let bg = Color32::from_rgba_unmultiplied(hc.r(), hc.g(), hc.b(), 34);
                p.rect_filled(cell, CornerRadius::same(6), bg);
                p.rect_stroke(
                    cell,
                    CornerRadius::same(6),
                    Stroke::new(1.3_f32, hc),
                    StrokeKind::Inside,
                );
                if haz == CellHazard::ZzCrosstalk && q + 1 < sim.num_qubits {
                    // Draw parasitic wavy ZZ link down to q + 1
                    let c_bot = cell_rect(grid_left, grid_top, col, q + 1).shrink(5.0);
                    let mut zig = Vec::new();
                    for k in 0..=8 {
                        let t = k as f32 / 8.0;
                        let zx = cell.center().x + if k % 2 == 0 { -4.0 } else { 4.0 };
                        let zy = cell.bottom() + (c_bot.top() - cell.bottom()) * t;
                        zig.push(Pos2::new(zx, zy));
                    }
                    p.add(egui::Shape::line(zig, Stroke::new(1.6_f32, ACCENT_PURPLE)));
                }
                p.text(
                    Pos2::new(cell.center().x, cell.bottom() - 8.0),
                    Align2::CENTER_CENTER,
                    haz.label(),
                    FontId::monospace(8.5),
                    hc,
                );
            }

            // Fixed Multi-Rail Black-Box Oracles & Fault Channels
            for blk in &sim.fixed_blocks {
                if blk.col >= sim.num_cols || blk.q_end >= sim.num_qubits {
                    continue;
                }
                let top_c = cell_rect(grid_left, grid_top, blk.col, blk.q_start);
                let bot_c = cell_rect(grid_left, grid_top, blk.col, blk.q_end);
                let box_r = Rect::from_min_max(
                    Pos2::new(top_c.left() + 6.0, top_c.top() + 8.0),
                    Pos2::new(bot_c.right() - 6.0, bot_c.bottom() - 8.0),
                );
                let bcol = match blk.kind {
                    FixedBlockKind::BitFlipFault3Q | FixedBlockKind::PhaseFlipFault3Q => ACCENT_RED,
                    FixedBlockKind::ShorMod4 => ACCENT_TEAL,
                    _ => ACCENT_PURPLE,
                };
                p.rect_filled(box_r, CornerRadius::same(8), Color32::from_rgb(26, 20, 44));
                p.rect_stroke(
                    box_r,
                    CornerRadius::same(8),
                    Stroke::new(2.0_f32, bcol),
                    StrokeKind::Inside,
                );
                p.text(
                    box_r.center(),
                    Align2::CENTER_CENTER,
                    blk.kind.title(),
                    FontId::monospace(9.5),
                    TEXT_WHITE,
                );
                for rq in blk.q_start..=blk.q_end {
                    let ry = grid_top + (rq as f32 + 0.5) * BENCH_TILE_PX;
                    p.circle_filled(Pos2::new(box_r.left(), ry), 3.0, bcol);
                    p.circle_filled(Pos2::new(box_r.right(), ry), 3.0, bcol);
                }
            }

            // Placed Quantum Gates & Multi-Qubit Bridges
            for op in &sim.ops {
                if op.col >= sim.num_cols {
                    continue;
                }
                draw_placed_op(&p, grid_left, grid_top, op, sim.colorblind_mode);
            }

            // Pending Multi-Qubit Anchor Highlight & Ghost Connector
            let pointer_pos = resp.hover_pos().or_else(|| resp.interact_pointer_pos());
            let hovered_cell: Option<(usize, usize)> = pointer_pos.and_then(|pt| {
                if !grid_rect.contains(pt) {
                    return None;
                }
                let c = ((pt.x - grid_left) / BENCH_TILE_PX).floor() as usize;
                let q = ((pt.y - grid_top) / BENCH_TILE_PX).floor() as usize;
                if c < sim.num_cols && q < sim.num_qubits {
                    Some((c, q))
                } else {
                    None
                }
            });

            if let Some(pcol) = sim.pending_col {
                let cx = grid_left + (pcol as f32 + 0.5) * BENCH_TILE_PX;
                for (idx, &pq) in sim.pending_qubits.iter().enumerate() {
                    let py = grid_top + (pq as f32 + 0.5) * BENCH_TILE_PX;
                    p.circle_stroke(Pos2::new(cx, py), 18.0, Stroke::new(2.2_f32, ACCENT_AMBER));
                    p.text(
                        Pos2::new(cx, py - 24.0),
                        Align2::CENTER_CENTER,
                        format!("CTL{}", idx + 1),
                        FontId::monospace(9.0),
                        ACCENT_AMBER,
                    );
                    if let Some((_, hq)) = hovered_cell {
                        if hq != pq {
                            let hy = grid_top + (hq as f32 + 0.5) * BENCH_TILE_PX;
                            let coupled_ok = sim
                                .selected
                                .or(match sim.sandbox_tool {
                                    SandboxTool::Gate(g) => Some(g),
                                    _ => None,
                                })
                                .is_none_or(|g| !g.requires_coupler() || sim.is_coupled(pq, hq));
                            let ghost_c = if coupled_ok { ACCENT_CYAN } else { ACCENT_RED };
                            p.line_segment(
                                [Pos2::new(cx, py), Pos2::new(cx, hy)],
                                Stroke::new(2.0_f32, ghost_c),
                            );
                            p.circle_stroke(Pos2::new(cx, hy), 14.0, Stroke::new(1.8_f32, ghost_c));
                        }
                    }
                }
            }

            // Touch-Erase Red Reticle or Hover Highlight
            if let Some((hc, hq)) = hovered_cell {
                let hr = cell_rect(grid_left, grid_top, hc, hq).shrink(4.0);
                if sim.erase_mode {
                    p.rect_stroke(
                        hr,
                        CornerRadius::same(6),
                        Stroke::new(2.0_f32, ACCENT_RED),
                        StrokeKind::Inside,
                    );
                    p.line_segment(
                        [hr.left_top() + Vec2::splat(8.0), hr.right_bottom() - Vec2::splat(8.0)],
                        Stroke::new(1.6_f32, ACCENT_RED),
                    );
                    p.line_segment(
                        [
                            Pos2::new(hr.right() - 8.0, hr.top() + 8.0),
                            Pos2::new(hr.left() + 8.0, hr.bottom() - 8.0),
                        ],
                        Stroke::new(1.6_f32, ACCENT_RED),
                    );
                } else {
                    p.rect_stroke(
                        hr,
                        CornerRadius::same(6),
                        Stroke::new(1.2_f32, Color32::from_rgba_unmultiplied(238, 244, 252, 90)),
                        StrokeKind::Inside,
                    );
                }
            }

            // Animated Microwave Control Wavefront + Wavepackets + Particles/Shockwaves
            if let Some(wf_col) = sim.wavefront_col_pos() {
                let wx = grid_left + wf_col * BENCH_TILE_PX;
                if wx >= grid_rect.left() && wx <= grid_rect.right() + 12.0 {
                    let glow_r = Rect::from_min_max(
                        Pos2::new(wx - 14.0, grid_rect.top()),
                        Pos2::new(wx + 14.0, grid_rect.bottom()),
                    );
                    p.rect_filled(
                        glow_r,
                        CornerRadius::ZERO,
                        Color32::from_rgba_unmultiplied(56, 189, 248, 28),
                    );
                    p.line_segment(
                        [
                            Pos2::new(wx, grid_rect.top() - 4.0),
                            Pos2::new(wx, grid_rect.bottom() + 4.0),
                        ],
                        Stroke::new(2.4_f32, ACCENT_CYAN),
                    );

                    // Per-rail traveling wavepacket orb colored by Bloch/phase state
                    let amps = sim.live_reg.representative_amplitudes();
                    for q in 0..sim.num_qubits {
                        let ry = grid_top + (q as f32 + 0.5) * BENCH_TILE_PX;
                        let bloch = sim.live_reg.qubit_bloch(q);
                        let dom_phase = dominant_qubit_phase(&amps, sim.num_qubits, q);
                        let (orb_col, ph_glyph) = phase_color_and_glyph(dom_phase);
                        p.circle_filled(
                            Pos2::new(wx, ry),
                            11.0,
                            Color32::from_rgba_unmultiplied(orb_col.r(), orb_col.g(), orb_col.b(), 65),
                        );
                        p.circle_filled(Pos2::new(wx, ry), 5.8, orb_col);
                        p.circle_filled(Pos2::new(wx, ry), 2.4, TEXT_WHITE);
                        if sim.colorblind_mode {
                            p.text(
                                Pos2::new(wx, ry - 16.0),
                                Align2::CENTER_CENTER,
                                ph_glyph,
                                FontId::monospace(9.5),
                                TEXT_WHITE,
                            );
                        } else if bloch.purity < 0.75 {
                            p.circle_stroke(Pos2::new(wx, ry), 9.0, Stroke::new(1.5_f32, ACCENT_PURPLE));
                        }
                    }
                }
            }

            for sw in &sim.shockwaves {
                let sx = grid_left + (sw.col + 0.5) * BENCH_TILE_PX;
                let sy = grid_top + (sw.q + 0.5) * BENCH_TILE_PX;
                let a = (sw.alpha * 220.0).clamp(0.0, 255.0) as u8;
                let c = Color32::from_rgba_unmultiplied(sw.color.r(), sw.color.g(), sw.color.b(), a);
                p.circle_stroke(Pos2::new(sx, sy), sw.radius, Stroke::new(2.0_f32, c));
            }
            for pt in &sim.particles {
                let px = grid_left + (pt.x + 0.5) * BENCH_TILE_PX;
                let py = grid_top + (pt.y + 0.5) * BENCH_TILE_PX;
                let a = (pt.life * 240.0).clamp(0.0, 255.0) as u8;
                let c = Color32::from_rgba_unmultiplied(pt.color.r(), pt.color.g(), pt.color.b(), a);
                p.circle_filled(Pos2::new(px, py), 2.6, c);
            }

            // Mouse / Touch / Click-and-Drag Interaction & Rich Hover Tooltips
            let (shift_held, pri_pressed, pri_down, sec_pressed, sec_down) = ui.input(|i| {
                (
                    i.modifiers.shift,
                    i.pointer.button_pressed(egui::PointerButton::Primary),
                    i.pointer.button_down(egui::PointerButton::Primary),
                    i.pointer.button_pressed(egui::PointerButton::Secondary),
                    i.pointer.button_down(egui::PointerButton::Secondary),
                )
            });

            if !allow_input || (!pri_down && !sec_down) {
                sim.end_drag_stroke();
            }

            if let Some((hc, hq)) = hovered_cell {
                if allow_input {
                    if shift_held && resp.clicked() {
                        if let Some(op) = sim.op_at(hc, hq) {
                            action.inspect_doc = Some(op.kind.doc_key());
                        } else if let Some(blk) = sim.fixed_block_at(hc, hq) {
                            action.inspect_doc = Some(blk.kind.doc_key());
                        } else if let Some(haz) = sim.cell_hazard(hc, hq) {
                            action.inspect_doc = Some(haz.doc_key());
                        }
                    } else if resp.middle_clicked() {
                        if let Some(op) = sim.op_at(hc, hq) {
                            action.inspect_doc = Some(op.kind.doc_key());
                        } else if let Some(blk) = sim.fixed_block_at(hc, hq) {
                            action.inspect_doc = Some(blk.kind.doc_key());
                        } else if let Some(haz) = sim.cell_hazard(hc, hq) {
                            action.inspect_doc = Some(haz.doc_key());
                        }
                    } else if !shift_held {
                        // Right-click or Right-drag erases across cells
                        if sec_pressed || (sec_down && sim.is_dragging_stroke()) {
                            sim.apply_drag_cell(hc, hq, DragStrokeMode::Erase);
                        } else if pri_pressed {
                            if let Some(mode) = sim.active_drag_mode_for_primary(hc, hq) {
                                sim.apply_drag_cell(hc, hq, mode);
                            }
                        } else if pri_down && sim.is_dragging_stroke() {
                            if let Some(mode) = sim.current_drag_stroke() {
                                sim.apply_drag_cell(hc, hq, mode);
                            }
                        } else if !sim.is_dragging_stroke()
                            && sim.active_drag_mode_for_primary(hc, hq).is_none()
                            && (resp.clicked()
                                || (resp.drag_stopped_by(egui::PointerButton::Primary)
                                    && resp.drag_delta().length() < 18.0))
                        {
                            // Multi-qubit 2Q/3Q anchor click, CycleInit, ToggleCoupler, or ToggleLock
                            sim.click_cell(hc, hq);
                        }
                    }
                }

                // Informative hover tooltip
                if let Some(op) = sim.op_at(hc, hq) {
                    let lock_tag = if op.fixed { " [FIXED]" } else { "" };
                    let ang_tag = if op.kind.is_angle_dial() {
                        format!(" ({:+.1} deg)", op.angle_degrees())
                    } else {
                        String::new()
                    };
                    let ns = op.kind.pulse_ns();
                    let dur_tag = if ns == 0 {
                        "0ns Virtual-Z (software frame shift)".to_string()
                    } else {
                        format!("{ns}ns microwave pulse")
                    };
                    resp.on_hover_text(format!(
                        "{}{}{}\n{}  |  {}\n(Shift+Click for Unitary Matrix & QPU Physics)",
                        op.kind.name(),
                        ang_tag,
                        lock_tag,
                        op.kind.desc(),
                        dur_tag
                    ));
                } else if let Some(blk) = sim.fixed_block_at(hc, hq) {
                    resp.on_hover_text(format!(
                        "{}\nLocked multi-rail quantum oracle / fault block.\n(Shift+Click for Physics Spec)",
                        blk.kind.title()
                    ));
                } else if let Some(haz) = sim.cell_hazard(hc, hq) {
                    resp.on_hover_text(format!(
                        "{}\n(Shift+Click for QPU Physics & Mitigation Tip)",
                        haz.label()
                    ));
                }
            }
        });

    action
}

fn cell_rect(grid_left: f32, grid_top: f32, col: usize, q: usize) -> Rect {
    Rect::from_min_size(
        Pos2::new(
            grid_left + (col as f32) * BENCH_TILE_PX,
            grid_top + (q as f32) * BENCH_TILE_PX,
        ),
        Vec2::splat(BENCH_TILE_PX),
    )
}

fn dominant_qubit_phase(amps: &[crate::quantum::Complex], num_qubits: usize, q: usize) -> f64 {
    let mask = 1usize << (num_qubits - 1 - q);
    let mut best_p = 0.0;
    let mut best_ang = 0.0;
    for (i, c) in amps.iter().enumerate() {
        if (i & mask) != 0 && c.norm_sqr() > best_p {
            best_p = c.norm_sqr();
            best_ang = c.arg();
        }
    }
    best_ang
}

fn draw_placed_op(
    p: &Painter,
    grid_left: f32,
    grid_top: f32,
    op: &PlacedOp,
    colorblind_mode: bool,
) {
    let col_x = grid_left + (op.col as f32 + 0.5) * BENCH_TILE_PX;
    let col_accent = op.kind.color();
    let arity = op.kind.arity();

    if arity >= 2 {
        let (min_q, max_q) = op.span_range();
        let y0 = grid_top + (min_q as f32 + 0.5) * BENCH_TILE_PX;
        let y1 = grid_top + (max_q as f32 + 0.5) * BENCH_TILE_PX;
        if matches!(op.kind, Placeable::CxFeed | Placeable::CzFeed | Placeable::CsFeed) {
            // Classical double-wire feedforward connector!
            p.line_segment(
                [Pos2::new(col_x - 2.2, y0), Pos2::new(col_x - 2.2, y1)],
                Stroke::new(1.6_f32, ACCENT_AMBER),
            );
            p.line_segment(
                [Pos2::new(col_x + 2.2, y0), Pos2::new(col_x + 2.2, y1)],
                Stroke::new(1.6_f32, ACCENT_AMBER),
            );
        } else {
            p.line_segment(
                [Pos2::new(col_x, y0), Pos2::new(col_x, y1)],
                Stroke::new(2.8_f32, col_accent),
            );
        }
    }

    if arity >= 2 && op.fixed {
        let top_q = op.span_range().0;
        let top_y = grid_top + (top_q as f32 + 0.5) * BENCH_TILE_PX;
        p.text(
            Pos2::new(col_x, top_y - 22.0),
            Align2::CENTER_CENTER,
            "FIXED",
            FontId::monospace(8.0),
            ACCENT_AMBER,
        );
    }

    match op.kind {
        Placeable::Cnot => {
            let cy = grid_top + (op.qubits[0] as f32 + 0.5) * BENCH_TILE_PX;
            let ty = grid_top + (op.qubits[1] as f32 + 0.5) * BENCH_TILE_PX;
            p.circle_filled(Pos2::new(col_x, cy), 6.5, col_accent);
            p.circle_filled(Pos2::new(col_x, ty), 15.0, Color32::from_rgb(24, 18, 42));
            p.circle_stroke(Pos2::new(col_x, ty), 15.0, Stroke::new(2.2_f32, col_accent));
            p.line_segment(
                [Pos2::new(col_x - 9.0, ty), Pos2::new(col_x + 9.0, ty)],
                Stroke::new(2.0_f32, TEXT_WHITE),
            );
            p.line_segment(
                [Pos2::new(col_x, ty - 9.0), Pos2::new(col_x, ty + 9.0)],
                Stroke::new(2.0_f32, TEXT_WHITE),
            );
        }
        Placeable::Cz | Placeable::Cp90 | Placeable::CpM90 | Placeable::Cp45 | Placeable::CpM45 => {
            let y0 = grid_top + (op.qubits[0] as f32 + 0.5) * BENCH_TILE_PX;
            let y1 = grid_top + (op.qubits[1] as f32 + 0.5) * BENCH_TILE_PX;
            p.circle_filled(Pos2::new(col_x, y0), 6.5, col_accent);
            let box_r = Rect::from_center_size(Pos2::new(col_x, y1), Vec2::new(34.0, 28.0));
            p.rect_filled(box_r, CornerRadius::same(6), Color32::from_rgb(16, 28, 38));
            p.rect_stroke(
                box_r,
                CornerRadius::same(6),
                Stroke::new(2.0_f32, col_accent),
                StrokeKind::Inside,
            );
            p.text(
                box_r.center(),
                Align2::CENTER_CENTER,
                op.kind.badge(),
                FontId::monospace(11.5),
                TEXT_WHITE,
            );
        }
        Placeable::Swap => {
            for &rq in &op.qubits[..2] {
                let ry = grid_top + (rq as f32 + 0.5) * BENCH_TILE_PX;
                draw_swap_cross(p, Pos2::new(col_x, ry), 9.0, col_accent);
            }
        }
        Placeable::Ccx => {
            for &cq in &op.qubits[..2] {
                let cy = grid_top + (cq as f32 + 0.5) * BENCH_TILE_PX;
                p.circle_filled(Pos2::new(col_x, cy), 6.5, col_accent);
            }
            let ty = grid_top + (op.qubits[2] as f32 + 0.5) * BENCH_TILE_PX;
            p.circle_filled(Pos2::new(col_x, ty), 15.5, Color32::from_rgb(24, 18, 42));
            p.circle_stroke(Pos2::new(col_x, ty), 15.5, Stroke::new(2.2_f32, col_accent));
            p.line_segment(
                [Pos2::new(col_x - 9.0, ty), Pos2::new(col_x + 9.0, ty)],
                Stroke::new(2.0_f32, TEXT_WHITE),
            );
            p.line_segment(
                [Pos2::new(col_x, ty - 9.0), Pos2::new(col_x, ty + 9.0)],
                Stroke::new(2.0_f32, TEXT_WHITE),
            );
        }
        Placeable::Cswap => {
            let cy = grid_top + (op.qubits[0] as f32 + 0.5) * BENCH_TILE_PX;
            p.circle_filled(Pos2::new(col_x, cy), 6.5, col_accent);
            for &sq in &op.qubits[1..3] {
                let sy = grid_top + (sq as f32 + 0.5) * BENCH_TILE_PX;
                draw_swap_cross(p, Pos2::new(col_x, sy), 9.0, col_accent);
            }
        }
        Placeable::CxFeed | Placeable::CzFeed | Placeable::CsFeed => {
            let cy = grid_top + (op.qubits[0] as f32 + 0.5) * BENCH_TILE_PX;
            let ty = grid_top + (op.qubits[1] as f32 + 0.5) * BENCH_TILE_PX;
            p.rect_filled(
                Rect::from_center_size(Pos2::new(col_x, cy), Vec2::splat(13.0)),
                CornerRadius::same(3),
                ACCENT_AMBER,
            );
            let tgt_r = Rect::from_center_size(Pos2::new(col_x, ty), Vec2::new(40.0, 32.0));
            p.rect_filled(tgt_r, CornerRadius::same(6), Color32::from_rgb(36, 28, 14));
            p.rect_stroke(
                tgt_r,
                CornerRadius::same(6),
                Stroke::new(2.0_f32, ACCENT_AMBER),
                StrokeKind::Inside,
            );
            let lbl = match op.kind {
                Placeable::CxFeed => "c:X",
                Placeable::CzFeed => "c:Z",
                _ => "c:S",
            };
            p.text(
                tgt_r.center(),
                Align2::CENTER_CENTER,
                lbl,
                FontId::monospace(12.0),
                TEXT_WHITE,
            );
        }
        _ => {
            // Single-qubit gate / hardware tile
            let ry = grid_top + (op.qubits[0] as f32 + 0.5) * BENCH_TILE_PX;
            let box_r = Rect::from_center_size(Pos2::new(col_x, ry), Vec2::new(46.0, 42.0));
            let fill = if op.fixed {
                Color32::from_rgb(22, 28, 40)
            } else {
                Color32::from_rgb(20, 30, 46)
            };
            p.rect_filled(box_r, CornerRadius::same(7), fill);
            p.rect_stroke(
                box_r,
                CornerRadius::same(7),
                Stroke::new(if op.fixed { 1.4_f32 } else { 2.1_f32 }, col_accent),
                StrokeKind::Inside,
            );
            if op.fixed {
                // Corner rivets indicating factory-wired chip gate
                for corner in [
                    box_r.left_top() + Vec2::splat(4.0),
                    Pos2::new(box_r.right() - 4.0, box_r.top() + 4.0),
                ] {
                    p.circle_filled(corner, 1.6, TEXT_MUTED);
                }
            }
            if colorblind_mode {
                // Distinct top geometric notch for A11Y differentiation
                p.line_segment(
                    [
                        Pos2::new(box_r.left() + 6.0, box_r.top() + 4.0),
                        Pos2::new(box_r.right() - 6.0, box_r.top() + 4.0),
                    ],
                    Stroke::new(2.0_f32, col_accent),
                );
            }
            if op.kind.is_angle_dial() {
                p.text(
                    Pos2::new(box_r.center().x, ry - 7.0),
                    Align2::CENTER_CENTER,
                    op.kind.badge(),
                    FontId::monospace(12.0),
                    if op.fixed { col_accent } else { TEXT_WHITE },
                );
                let ang_str = if op.angle_tenths % 10 == 0 {
                    format!("{:+}", op.angle_tenths / 10)
                } else {
                    format!("{:+.1}", op.angle_degrees())
                };
                p.text(
                    Pos2::new(box_r.center().x, ry + 9.0),
                    Align2::CENTER_CENTER,
                    ang_str,
                    FontId::monospace(9.5),
                    col_accent,
                );
            } else {
                p.text(
                    box_r.center(),
                    Align2::CENTER_CENTER,
                    op.kind.badge(),
                    FontId::monospace(13.5),
                    if op.fixed { col_accent } else { TEXT_WHITE },
                );
            }
        }
    }
}

fn draw_swap_cross(p: &Painter, center: Pos2, r: f32, color: Color32) {
    p.circle_filled(center, r + 4.0, Color32::from_rgb(26, 24, 18));
    p.line_segment(
        [
            Pos2::new(center.x - r, center.y - r),
            Pos2::new(center.x + r, center.y + r),
        ],
        Stroke::new(2.5_f32, color),
    );
    p.line_segment(
        [
            Pos2::new(center.x - r, center.y + r),
            Pos2::new(center.x + r, center.y - r),
        ],
        Stroke::new(2.5_f32, color),
    );
}
