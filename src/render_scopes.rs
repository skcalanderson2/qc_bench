//! Bottom 3-pane Quantum Diagnostic & Bloch-Sphere Telemetry Deck (`src/render_scopes.rs`).

use crate::model::*;
use crate::quantum::{phase_color_and_glyph, BlochInfo};
use crate::render_bench::draw_star_trio;
use crate::sim::{compute_chsh_s, ChipSim, FRAMES_PER_COL};
use egui::{
    Align2, Color32, CornerRadius, FontId, Painter, Pos2, Rect, Stroke, StrokeKind, Ui, Vec2,
};

pub struct DeckAction {
    pub jump_level: Option<usize>,
    pub toggle_sandbox: bool,
    pub open_inspector: bool,
    pub open_hint: bool,
    pub open_why: bool,
    pub open_lab_report: bool,
    pub open_video: bool,
    pub open_challenge_info: bool,
}

fn draw_dashed_hline(p: &Painter, x1: f32, x2: f32, y: f32, color: Color32) {
    let mut x = x1;
    while x < x2 {
        p.line_segment(
            [Pos2::new(x, y), Pos2::new((x + 5.0).min(x2), y)],
            Stroke::new(1.0_f32, color),
        );
        x += 9.0;
    }
}

fn draw_scope_frame(p: &Painter, rect: Rect, title: &str, readout: &str, readout_col: Color32) {
    p.rect_filled(rect, CornerRadius::same(6), Color32::from_rgb(10, 14, 22));
    p.rect_stroke(
        rect,
        CornerRadius::same(6),
        Stroke::new(1.0_f32, Color32::from_rgb(36, 48, 66)),
        StrokeKind::Inside,
    );
    let plot_top = rect.top() + 18.0;
    let plot_bot = rect.bottom() - 6.0;
    for frac in [0.25f32, 0.5, 0.75] {
        let gy = plot_top + (plot_bot - plot_top) * frac;
        p.line_segment(
            [
                Pos2::new(rect.left() + 6.0, gy),
                Pos2::new(rect.right() - 6.0, gy),
            ],
            Stroke::new(1.0_f32, Color32::from_rgb(18, 26, 38)),
        );
    }
    p.text(
        Pos2::new(rect.left() + 7.0, rect.top() + 4.0),
        Align2::LEFT_TOP,
        title,
        FontId::proportional(10.5),
        TEXT_MUTED,
    );
    if !readout.is_empty() {
        let title_reserve = (title.len() as f32) * 6.2 + 20.0;
        let avail = (rect.width() - title_reserve).max(48.0);
        let max_chars = (avail / 6.1).floor().max(8.0) as usize;
        let clipped: String = if readout.chars().count() > max_chars {
            let keep = max_chars.saturating_sub(3);
            format!("{}...", readout.chars().take(keep).collect::<String>())
        } else {
            readout.to_string()
        };
        p.text(
            Pos2::new(rect.right() - 7.0, rect.top() + 4.0),
            Align2::RIGHT_TOP,
            clipped,
            FontId::monospace(10.0),
            readout_col,
        );
    }
}

/// Procedural 3D-projected wire Bloch sphere with equatorial shadow, breadcrumb trail, axes, and purity ring.
pub fn draw_bloch_sphere(
    p: &Painter,
    center: Pos2,
    r: f32,
    bloch: BlochInfo,
    trail: &[(f32, f32, f32)],
    label: &str,
    colorblind: bool,
) {
    // Sphere backdrop & rim
    p.circle_filled(center, r, Color32::from_rgb(14, 20, 32));
    let rim_col = if bloch.purity < 0.75 {
        ACCENT_PURPLE
    } else {
        Color32::from_rgb(62, 82, 110)
    };
    p.circle_stroke(center, r, Stroke::new(1.3_f32, rim_col));

    // Tilted 3D equatorial ellipse
    let eq_ry = r * 0.32;
    let mut eq_pts = Vec::with_capacity(25);
    for k in 0..=24 {
        let a = (k as f32 / 24.0) * std::f32::consts::TAU;
        eq_pts.push(Pos2::new(center.x + r * a.cos(), center.y + eq_ry * a.sin()));
    }
    p.add(egui::Shape::line(
        eq_pts,
        Stroke::new(1.0_f32, Color32::from_rgb(34, 48, 68)),
    ));

    // Z axis (|0> top, |1> bottom)
    p.line_segment(
        [
            Pos2::new(center.x, center.y - r),
            Pos2::new(center.x, center.y + r),
        ],
        Stroke::new(1.0_f32, Color32::from_rgb(38, 52, 72)),
    );

    // 3D Breadcrumb Trail across executed/previewed gate columns
    if trail.len() >= 2 {
        let mut screen_pts: Vec<Pos2> = Vec::with_capacity(trail.len());
        for &(tx, ty, tz) in trail {
            let pt = Pos2::new(
                center.x + r * (ty * 0.86 - tx * 0.42),
                center.y + r * (-tz * 0.88 + tx * 0.25),
            );
            if screen_pts
                .last()
                .is_none_or(|prev| prev.distance(pt) > 1.2)
            {
                screen_pts.push(pt);
            }
        }
        if screen_pts.len() >= 2 {
            p.add(egui::Shape::line(
                screen_pts.clone(),
                Stroke::new(1.4_f32, Color32::from_rgba_unmultiplied(251, 191, 36, 150)),
            ));
            for &pt in &screen_pts[..screen_pts.len() - 1] {
                p.circle_filled(pt, 1.9, Color32::from_rgba_unmultiplied(251, 191, 36, 210));
            }
        }
    }

    // Project 3D Bloch coordinates (x = front-left, y = right, z = up):
    // Standard isometric-style projection:
    //   screen_x = y * 0.88 - x * 0.42
    //   screen_y = -z * 0.90 + x * 0.26
    let bx = bloch.x as f32;
    let by = bloch.y as f32;
    let bz = bloch.z as f32;
    let tip = Pos2::new(
        center.x + r * (by * 0.86 - bx * 0.42),
        center.y + r * (-bz * 0.88 + bx * 0.25),
    );
    let eq_tip = Pos2::new(
        center.x + r * (by * 0.86 - bx * 0.42),
        center.y + r * (bx * 0.25),
    );

    if bloch.radius > 0.06 {
        // Dashed vertical drop to equator for instant 3D depth cue
        p.line_segment(
            [eq_tip, tip],
            Stroke::new(1.0_f32, Color32::from_rgba_unmultiplied(138, 154, 178, 95)),
        );
        p.line_segment(
            [center, eq_tip],
            Stroke::new(1.0_f32, Color32::from_rgba_unmultiplied(56, 189, 248, 80)),
        );
        let vec_col = if bz > 0.7 {
            ACCENT_CYAN
        } else if bz < -0.7 {
            ACCENT_RED
        } else {
            ACCENT_GREEN
        };
        p.line_segment([center, tip], Stroke::new(2.4_f32, vec_col));
        p.circle_filled(tip, 3.6, vec_col);
        p.circle_filled(tip, 1.5, TEXT_WHITE);
    } else {
        // Maximally entangled / mixed core at origin!
        p.circle_filled(center, 4.5, ACCENT_PURPLE);
        p.circle_stroke(center, 8.0, Stroke::new(1.2_f32, ACCENT_PURPLE));
    }

    p.text(
        Pos2::new(center.x, center.y - r - 8.0),
        Align2::CENTER_CENTER,
        label,
        FontId::monospace(9.5),
        TEXT_WHITE,
    );
    let sub = if colorblind {
        format!("z:{:+.1}", bloch.z)
    } else if bloch.purity < 0.75 {
        "EPR".to_string()
    } else {
        format!("P1:{:.0}%", bloch.p1 * 100.0)
    };
    p.text(
        Pos2::new(center.x, center.y + r + 8.0),
        Align2::CENTER_CENTER,
        sub,
        FontId::monospace(8.5),
        if bloch.purity < 0.75 {
            ACCENT_PURPLE
        } else {
            TEXT_MUTED
        },
    );
}

pub fn draw_telemetry_deck(
    ui: &mut Ui,
    sim: &mut ChipSim,
    has_video: bool,
    allow_input: bool,
) -> DeckAction {
    let mut action = DeckAction {
        jump_level: None,
        toggle_sandbox: false,
        open_inspector: false,
        open_hint: false,
        open_why: false,
        open_lab_report: false,
        open_video: false,
        open_challenge_info: false,
    };

    let header_title = if sim.sandbox_mode {
        format!("SANDBOX: {}", sim.sandbox_bp.name)
    } else if sim.challenge_mode {
        sim.challenge_title.clone()
    } else {
        sim.current_level().title.to_string()
    };
    let header_col = if sim.sandbox_mode {
        ACCENT_PURPLE
    } else if sim.challenge_mode {
        ACCENT_AMBER
    } else {
        ACCENT_CYAN
    };

    // Row 1: Title + Stars (left) | Action Pills + Playback + Clock + Status (right)
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = 6.0;
        ui.label(egui::RichText::new(&header_title).strong().size(14.0).color(header_col));
        if !sim.sandbox_mode {
            let earned = if sim.challenge_mode {
                if sim.sim_state == SimState::Success {
                    sim.compute_current_stars()
                } else {
                    0
                }
            } else {
                sim.level_stars.get(&sim.level_idx).copied().unwrap_or(0)
            };
            let (s_rect, _) = ui.allocate_exact_size(Vec2::new(48.0, 16.0), egui::Sense::hover());
            draw_star_trio(ui.painter(), Pos2::new(s_rect.left() + 2.0, s_rect.center().y), 5.8, earned);
        }

        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            let (st_fg, st_bg) = sim.sim_state.colors();
            egui::Frame::NONE
                .fill(st_bg)
                .stroke(Stroke::new(1.0_f32, st_fg))
                .corner_radius(CornerRadius::same(4))
                .inner_margin(egui::Margin::symmetric(8, 2))
                .show(ui, |ui| {
                    ui.label(
                        egui::RichText::new(sim.sim_state.label())
                            .strong()
                            .size(10.5)
                            .color(st_fg),
                    );
                });

            let ns_now = (sim.pulse_frame / FRAMES_PER_COL) * 10;
            ui.label(
                egui::RichText::new(format!("T+{ns_now:03}ns"))
                    .monospace()
                    .size(11.0)
                    .color(TEXT_MUTED),
            );

            // Single-Step (+10ns) Column Debugger
            let step_active = sim.sim_active && sim.paused;
            let step_btn = egui::Button::new(
                egui::RichText::new("STEP")
                    .strong()
                    .size(9.5)
                    .color(if step_active { BG_DARK } else { ACCENT_CYAN }),
            )
            .fill(if step_active {
                ACCENT_CYAN
            } else {
                Color32::from_rgb(18, 34, 48)
            })
            .stroke(Stroke::new(1.0_f32, ACCENT_CYAN))
            .corner_radius(CornerRadius::same(4))
            .min_size(Vec2::new(42.0, 20.0));
            if ui
                .add_enabled(allow_input, step_btn)
                .on_hover_text("Advance +10ns (1 gate column) and inspect Bloch/ket state [.]")
                .clicked()
            {
                sim.step_one_column();
                sim.pending_sfx.push(crate::sim::SfxEvent::Select);
            }

            // Play / Pause (`>` / `||` ASCII-safe)
            let is_running = sim.sim_active && !sim.paused;
            let pause_btn = egui::Button::new(
                egui::RichText::new(if is_running { "||" } else { ">" })
                    .strong()
                    .size(10.5)
                    .color(if sim.paused { ACCENT_AMBER } else { ACCENT_GREEN }),
            )
            .fill(Color32::from_rgb(18, 30, 42))
            .stroke(Stroke::new(1.0_f32, GRID_LINE))
            .corner_radius(CornerRadius::same(4))
            .min_size(Vec2::new(26.0, 20.0));
            if ui
                .add_enabled(allow_input, pause_btn)
                .on_hover_text("Fire pulse or pause/resume [SPACE / P]")
                .clicked()
            {
                if sim.sim_active {
                    sim.paused = !sim.paused;
                    sim.pending_sfx.push(crate::sim::SfxEvent::Select);
                } else {
                    sim.fire_pulse();
                }
            }

            // Speed cycle pill
            let spd_lbl = if (sim.sim_speed - 0.5).abs() < 0.05 {
                "0.5x"
            } else if (sim.sim_speed - 2.0).abs() < 0.05 {
                "2x"
            } else {
                "1x"
            };
            let spd_btn = egui::Button::new(
                egui::RichText::new(spd_lbl).monospace().size(9.5).color(TEXT_WHITE),
            )
            .fill(PANEL_BG)
            .stroke(Stroke::new(1.0_f32, GRID_LINE))
            .corner_radius(CornerRadius::same(4))
            .min_size(Vec2::new(34.0, 20.0));
            if ui
                .add_enabled(allow_input, spd_btn)
                .on_hover_text("Cycle microwave pulse animation speed (0.5x / 1x / 2x)")
                .clicked()
            {
                sim.sim_speed = if sim.sim_speed < 0.8 {
                    1.0
                } else if sim.sim_speed < 1.5 {
                    2.0
                } else {
                    0.5
                };
                sim.pending_sfx.push(crate::sim::SfxEvent::Select);
            }

            // QASM / State Inspector [K]
            let qasm_btn = egui::Button::new(
                egui::RichText::new("QASM / |psi> [K]")
                    .strong()
                    .size(9.5)
                    .color(ACCENT_TEAL),
            )
            .fill(Color32::from_rgb(16, 36, 38))
            .stroke(Stroke::new(1.0_f32, ACCENT_TEAL))
            .corner_radius(CornerRadius::same(4))
            .min_size(Vec2::new(92.0, 20.0));
            if ui
                .add_enabled(allow_input, qasm_btn)
                .on_hover_text("Open Live Statevector, 1024-Shot Sampler & OpenQASM 3.0 Inspector [K]")
                .clicked()
            {
                action.open_inspector = true;
            }

            // Lab Report [G]
            let rep_btn = egui::Button::new(
                egui::RichText::new(format!("REPORT ({}/{}) [G]", sim.total_stars(), sim.levels.len() * 3))
                    .strong()
                    .size(9.5)
                    .color(ACCENT_AMBER),
            )
            .fill(Color32::from_rgb(38, 30, 16))
            .stroke(Stroke::new(1.0_f32, ACCENT_AMBER))
            .corner_radius(CornerRadius::same(4))
            .min_size(Vec2::new(98.0, 20.0));
            if ui
                .add_enabled(allow_input, rep_btn)
                .on_hover_text("Open 33-Lab Quantum Lab Report & Printable Completion Certificate [G]")
                .clicked()
            {
                action.open_lab_report = true;
            }

            if sim.challenge_mode {
                let solved = sim.sim_state == SimState::Success;
                let c_lbl = if solved {
                    "VERIFY CODE [H]"
                } else {
                    "CHALLENGE [H]"
                };
                let c_col = if solved { ACCENT_GREEN } else { ACCENT_AMBER };
                let c_btn = egui::Button::new(
                    egui::RichText::new(c_lbl)
                        .strong()
                        .size(9.5)
                        .color(if solved { BG_DARK } else { c_col }),
                )
                .fill(if solved {
                    ACCENT_GREEN
                } else {
                    Color32::from_rgb(38, 30, 16)
                })
                .stroke(Stroke::new(1.0_f32, c_col))
                .corner_radius(CornerRadius::same(4))
                .min_size(Vec2::new(92.0, 20.0));
                if ui
                    .add_enabled(allow_input, c_btn)
                    .on_hover_text("View Instructor Challenge Briefing & Student Verification Code [H]")
                    .clicked()
                {
                    action.open_challenge_info = true;
                }
            } else if !sim.sandbox_mode {
                let why_btn = egui::Button::new(
                    egui::RichText::new("WHY? [W]").strong().size(9.5).color(ACCENT_GREEN),
                )
                .fill(Color32::from_rgb(14, 38, 30))
                .stroke(Stroke::new(1.0_f32, ACCENT_GREEN))
                .corner_radius(CornerRadius::same(4))
                .min_size(Vec2::new(58.0, 20.0));
                if ui
                    .add_enabled(allow_input, why_btn)
                    .on_hover_text("Why this lab's concepts & technology matter in quantum computing [W]")
                    .clicked()
                {
                    action.open_why = true;
                }

                let hint_btn = egui::Button::new(
                    egui::RichText::new("HINT [I]").strong().size(9.5).color(ACCENT_PURPLE),
                )
                .fill(Color32::from_rgb(30, 22, 46))
                .stroke(Stroke::new(1.0_f32, ACCENT_PURPLE))
                .corner_radius(CornerRadius::same(4))
                .min_size(Vec2::new(54.0, 20.0));
                if ui
                    .add_enabled(allow_input, hint_btn)
                    .on_hover_text("Open 2-Tier Progressive Physics Hint [I]")
                    .clicked()
                {
                    action.open_hint = true;
                }

                if has_video {
                    let vid_btn = egui::Button::new(
                        egui::RichText::new("> VIDEO [V]").strong().size(9.5).color(ACCENT_RED),
                    )
                    .fill(Color32::from_rgb(44, 18, 26))
                    .stroke(Stroke::new(1.0_f32, ACCENT_RED))
                    .corner_radius(CornerRadius::same(4))
                    .min_size(Vec2::new(68.0, 20.0));
                    if ui
                        .add_enabled(allow_input, vid_btn)
                        .on_hover_text("Watch Conceptual Lab Video Guide [V]")
                        .clicked()
                    {
                        action.open_video = true;
                    }
                }
            }
        });
    });

    // Row 2: Live status message + Target badge
    ui.horizontal(|ui| {
        ui.label(
            egui::RichText::new(&sim.status_msg)
                .size(11.5)
                .color(sim.status_color),
        );
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            let tgt = sim.active_target();
            ui.label(
                egui::RichText::new(tgt.short_badge())
                    .monospace()
                    .strong()
                    .size(10.5)
                    .color(ACCENT_GREEN),
            );
        });
    });

    // Row 3: 3-Pane Oscilloscope Deck
    let avail_w = ui.available_width();
    let scope_h = 104.0_f32;
    let gap = 8.0_f32;
    let pane_w = ((avail_w - gap * 2.0) / 3.0).max(160.0);

    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = gap;

        // PANE 1: Statevector Amplitude & Phase Spectrum
        let (r1, _) = ui.allocate_exact_size(Vec2::new(pane_w, scope_h), egui::Sense::hover());
        let p1 = ui.painter_at(r1);
        let reg = sim.displayed_register();
        let probs = reg.basis_probabilities();
        let amps = reg.representative_amplitudes();
        let ket_short = reg.format_ket_string(2);
        draw_scope_frame(&p1, r1, "STATEVECTOR |psi>", &ket_short, ACCENT_CYAN);

        let plot1 = Rect::from_min_max(
            Pos2::new(r1.left() + 8.0, r1.top() + 20.0),
            Pos2::new(r1.right() - 8.0, r1.bottom() - 16.0),
        );
        let dim = probs.len();
        let indices: Vec<usize> = if dim <= 16 {
            (0..dim).collect()
        } else {
            let mut ranked: Vec<(usize, f64)> = probs.iter().copied().enumerate().collect();
            ranked.sort_by(|a, b| b.1.partial_cmp(&a.1).unwrap_or(std::cmp::Ordering::Equal));
            ranked.truncate(16);
            ranked.sort_by_key(|(idx, _)| *idx);
            ranked.into_iter().map(|(idx, _)| idx).collect()
        };
        let n_bars = indices.len().max(1);
        let slot_w = plot1.width() / (n_bars as f32);
        let bar_w = (slot_w * 0.68).clamp(3.0, 28.0);
        for (bi, &state_idx) in indices.iter().enumerate() {
            let pr = probs[state_idx] as f32;
            let bh = (plot1.height() * pr).clamp(1.0, plot1.height());
            let bx = plot1.left() + (bi as f32 + 0.5) * slot_w;
            let (bcol, glyph) = phase_color_and_glyph(amps[state_idx].arg());
            let brect = Rect::from_min_max(
                Pos2::new(bx - bar_w * 0.5, plot1.bottom() - bh),
                Pos2::new(bx + bar_w * 0.5, plot1.bottom()),
            );
            p1.rect_filled(
                brect,
                CornerRadius::same(2),
                if pr > 0.005 {
                    bcol
                } else {
                    Color32::from_rgb(28, 36, 48)
                },
            );
            if sim.colorblind_mode && pr > 0.04 {
                p1.text(
                    Pos2::new(bx, (plot1.bottom() - bh - 6.0).max(plot1.top() + 4.0)),
                    Align2::CENTER_CENTER,
                    glyph,
                    FontId::monospace(8.0),
                    TEXT_WHITE,
                );
            }
            if n_bars <= 8 {
                p1.text(
                    Pos2::new(bx, r1.bottom() - 8.0),
                    Align2::CENTER_CENTER,
                    format!("{state_idx:0width$b}", width = reg.num_qubits),
                    FontId::monospace(8.5),
                    TEXT_MUTED,
                );
            }
        }

        // PANE 2: Per-Qubit 3D Bloch Sphere Array
        let (r2, _) = ui.allocate_exact_size(Vec2::new(pane_w, scope_h), egui::Sense::hover());
        let p2 = ui.painter_at(r2);
        let max_ent = {
            let mut m = 0.0_f64;
            for a in 0..reg.num_qubits {
                for b in (a + 1)..reg.num_qubits {
                    m = m.max(reg.pair_entanglement(a, b));
                }
            }
            m
        };
        let ent_txt = if max_ent > 0.05 {
            format!("EPR: {:.0}%", max_ent * 100.0)
        } else {
            "SEPARABLE".to_string()
        };
        draw_scope_frame(
            &p2,
            r2,
            "BLOCH SPHERES",
            &ent_txt,
            if max_ent > 0.05 { ACCENT_PURPLE } else { ACCENT_GREEN },
        );
        let show_q = reg.num_qubits.min(5);
        let slot_q = (r2.width() - 12.0) / (show_q as f32);
        let sph_r = (slot_q * 0.36).clamp(13.0, 25.0);
        for q in 0..show_q {
            let cx = r2.left() + 6.0 + (q as f32 + 0.5) * slot_q;
            let cy = r2.top() + 56.0;
            draw_bloch_sphere(
                &p2,
                Pos2::new(cx, cy),
                sph_r,
                reg.qubit_bloch(q),
                sim.displayed_bloch_trail(q),
                &format!("q{q}"),
                sim.colorblind_mode,
            );
        }

        // PANE 3: Adaptive Fidelity / CHSH / Coherence Scope
        let (r3, _) = ui.allocate_exact_size(Vec2::new(pane_w, scope_h), egui::Sense::hover());
        let p3 = ui.painter_at(r3);
        let plot3 = Rect::from_min_max(
            Pos2::new(r3.left() + 8.0, r3.top() + 22.0),
            Pos2::new(r3.right() - 8.0, r3.bottom() - 8.0),
        );

        if matches!(sim.active_target(), TargetSpec::ChshGame { .. }) {
            let (s_val, win_p) = compute_chsh_s(reg);
            draw_scope_frame(
                &p3,
                r3,
                "CHSH BELL CORRELATOR",
                &format!("S={s_val:.2} ({:.1}%)", win_p * 100.0),
                if s_val > 2.05 { ACCENT_GREEN } else { ACCENT_AMBER },
            );
            let s_norm = (s_val as f32 / 3.0).clamp(0.0, 1.0);
            let classical_x = plot3.left() + plot3.width() * (2.0 / 3.0);
            let tsirelson_x = plot3.left() + plot3.width() * (2.8284 / 3.0);
            let bar_r = Rect::from_min_size(
                Pos2::new(plot3.left(), plot3.center().y - 10.0),
                Vec2::new(plot3.width() * s_norm, 20.0),
            );
            p3.rect_filled(
                bar_r,
                CornerRadius::same(4),
                if s_val > 2.7 { ACCENT_GREEN } else { ACCENT_PURPLE },
            );
            p3.line_segment(
                [Pos2::new(classical_x, plot3.top()), Pos2::new(classical_x, plot3.bottom())],
                Stroke::new(1.5_f32, ACCENT_RED),
            );
            p3.text(
                Pos2::new(classical_x - 3.0, plot3.top() + 2.0),
                Align2::RIGHT_TOP,
                "Classical S=2.0",
                FontId::monospace(8.5),
                ACCENT_RED,
            );
            p3.line_segment(
                [Pos2::new(tsirelson_x, plot3.top()), Pos2::new(tsirelson_x, plot3.bottom())],
                Stroke::new(1.4_f32, ACCENT_CYAN),
            );
        } else {
            let cur_fid = sim
                .fidelity_trace
                .last()
                .copied()
                .unwrap_or(0.0)
                .clamp(0.0, 1.0);
            let coh = reg.coherence as f32;
            let goal_thresh = match sim.active_target() {
                TargetSpec::FullState { min_fidelity, .. }
                | TargetSpec::SingleQubitState { min_fidelity, .. }
                | TargetSpec::ChannelTransfer { min_fidelity, .. }
                | TargetSpec::SubregisterBellPair { min_fidelity, .. }
                | TargetSpec::ErrorDetect422 { min_fidelity, .. }
                | TargetSpec::MagicStateInjection { min_fidelity, .. }
                | TargetSpec::LogicalGate422 { min_fidelity, .. } => min_fidelity as f32,
                TargetSpec::BasisProbability { min_prob, .. }
                | TargetSpec::ShorPeriod4Spectrum { min_prob, .. }
                | TargetSpec::BasisSubsetProbability { min_prob, .. } => min_prob as f32,
                TargetSpec::BombTester { min_safe_prob, .. } => min_safe_prob as f32,
                _ => 0.96,
            }
            .clamp(0.1, 0.99);
            draw_scope_frame(
                &p3,
                r3,
                "FIDELITY & CRYO COHERENCE",
                &format!("F:{:>3.0}% C:{:>3.0}%", cur_fid * 100.0, coh * 100.0),
                if cur_fid >= goal_thresh { ACCENT_GREEN } else { ACCENT_CYAN },
            );

            // Target threshold dashed line matched to the active lab's goal threshold
            let thresh_y = plot3.bottom() - plot3.height() * goal_thresh;
            draw_dashed_hline(&p3, plot3.left(), plot3.right(), thresh_y, ACCENT_GREEN);

            if sim.fidelity_trace.len() >= 2 {
                let n_pts = sim.fidelity_trace.len() - 1;
                let mut f_pts = Vec::with_capacity(sim.fidelity_trace.len());
                let mut c_pts = Vec::with_capacity(sim.coherence_trace.len());
                for (i, &fv) in sim.fidelity_trace.iter().enumerate() {
                    let tx = plot3.left() + plot3.width() * (i as f32 / n_pts as f32);
                    let fy = plot3.bottom() - plot3.height() * fv.clamp(0.0, 1.0);
                    f_pts.push(Pos2::new(tx, fy));
                }
                for (i, &cv) in sim.coherence_trace.iter().enumerate() {
                    let tx = plot3.left() + plot3.width() * (i as f32 / n_pts as f32);
                    let cy = plot3.bottom() - plot3.height() * cv.clamp(0.0, 1.0);
                    c_pts.push(Pos2::new(tx, cy));
                }
                p3.add(egui::Shape::line(c_pts, Stroke::new(1.3_f32, ACCENT_AMBER)));
                p3.add(egui::Shape::line(f_pts, Stroke::new(2.2_f32, ACCENT_CYAN)));
            }
        }
    });

    // Row 4: Lab 0 Primer + 32 Campaign Level Pills (`0..32`) + SANDBOX [S] Pill
    ui.add_space(3.0);
    ui.horizontal_wrapped(|ui| {
        ui.spacing_mut().item_spacing = Vec2::new(2.2, 2.8);
        for idx in 0..sim.levels.len() {
            let is_cur = !sim.sandbox_mode && !sim.challenge_mode && sim.level_idx == idx;
            let done = sim.completed_levels.contains(&idx);
            let stars = sim.level_stars.get(&idx).copied().unwrap_or(0);
            let is_primer = idx == 0;
            let fg = if is_cur {
                BG_DARK
            } else if done {
                ACCENT_GREEN
            } else if is_primer {
                ACCENT_AMBER
            } else {
                TEXT_MUTED
            };
            let bg = if is_cur {
                if is_primer { ACCENT_AMBER } else { ACCENT_CYAN }
            } else if stars == 3 {
                Color32::from_rgb(18, 42, 34)
            } else if done {
                Color32::from_rgb(16, 34, 30)
            } else if is_primer {
                Color32::from_rgb(38, 30, 16)
            } else {
                PANEL_BG
            };
            let bd = if is_cur {
                if is_primer { ACCENT_AMBER } else { ACCENT_CYAN }
            } else if done {
                ACCENT_GREEN
            } else if is_primer {
                ACCENT_AMBER
            } else {
                GRID_LINE
            };
            let lbl = if is_primer {
                "LAB 0".to_string()
            } else {
                format!("{idx}")
            };
            let min_w = if is_primer { 38.0 } else { 18.5 };
            let btn = egui::Button::new(
                egui::RichText::new(lbl)
                    .strong()
                    .size(9.5)
                    .color(fg),
            )
            .fill(bg)
            .stroke(Stroke::new(1.0_f32, bd))
            .corner_radius(CornerRadius::same(4))
            .min_size(Vec2::new(min_w, 19.0));
            if ui
                .add_enabled(allow_input, btn)
                .on_hover_text(sim.levels[idx].title)
                .clicked()
            {
                action.jump_level = Some(idx);
            }
        }

        let sb_on = sim.sandbox_mode;
        let sb_btn = egui::Button::new(
            egui::RichText::new("SANDBOX [S]")
                .strong()
                .size(9.5)
                .color(if sb_on { BG_DARK } else { ACCENT_PURPLE }),
        )
        .fill(if sb_on {
            ACCENT_PURPLE
        } else {
            Color32::from_rgb(28, 20, 44)
        })
        .stroke(Stroke::new(1.0_f32, ACCENT_PURPLE))
        .corner_radius(CornerRadius::same(4))
        .min_size(Vec2::new(76.0, 19.0));
        if ui
            .add_enabled(allow_input, sb_btn)
            .on_hover_text("Toggle Free-Build Quantum Sandbox Lab [S]")
            .clicked()
        {
            action.toggle_sandbox = true;
        }
    });

    action
}
