//! All 8 foreground modal overlays for QC Bench (`egui::Order::Foreground` strictly above `Middle` backdrop).

use crate::glossary::{filter_glossary, GlossaryCategory, GlossaryState};
use crate::levels::{hardware_doc, HARDWARE_DOCS};
use crate::model::*;
use crate::qasm::looks_like_qasm;
use crate::quantum::phase_color_and_glyph;
use crate::render_bench::draw_star_trio;
use crate::sim::{ChipSim, SfxEvent};
use crate::version::PLAY_PAGE_URL;
use crate::video::{open_lab_video, save_or_open_certificate_html, VideoCatalog};
use egui::{Color32, Context, CornerRadius, Order, Pos2, RichText, Stroke, Vec2};

#[cfg(not(target_arch = "wasm32"))]
use crate::updater::{UpdateManager, UpdateState};

pub fn draw_modal_overlay(
    ctx: &Context,
    overlay: &mut Overlay,
    sim: &mut ChipSim,
    glossary: &mut GlossaryState,
    videos: &VideoCatalog,
    emblem_tex: &egui::TextureHandle,
    #[cfg(not(target_arch = "wasm32"))] updater: &UpdateManager,
) -> Option<usize> {
    if *overlay == Overlay::None {
        return None;
    }

    let mut jump_to_level: Option<usize> = None;

    // Semi-transparent modal backdrop strictly on `Order::Middle`
    let screen = ctx.screen_rect();
    let backdrop_resp = egui::Area::new(egui::Id::new("qc_modal_backdrop"))
        .order(Order::Middle)
        .fixed_pos(screen.min)
        .show(ctx, |ui| {
            let (r, resp) = ui.allocate_exact_size(screen.size(), egui::Sense::click());
            ui.painter()
                .rect_filled(r, CornerRadius::ZERO, Color32::from_rgba_unmultiplied(5, 8, 14, 196));
            resp
        })
        .inner;

    let mut close_modal = false;

    match overlay.clone() {
        Overlay::None => {}

        // 1. Campaign Experiment Briefing + Progressive 2-Tier Hints + Video Guide
        Overlay::Level(idx) => {
            let lvl = sim.levels[idx].clone();
            let vid_id = videos.id_for_level(idx).map(|s| s.to_string());
            let target_w = 760.0_f32;
            let w = target_w.min(screen.width() - 32.0);
            let body_max_h = (screen.height() - 180.0).clamp(260.0, 540.0);
            egui::Window::new("EXPERIMENT BRIEFING")
                .order(Order::Foreground)
                .collapsible(false)
                .resizable(false)
                .title_bar(false)
                .min_width(w)
                .max_width(w)
                .anchor(egui::Align2::CENTER_CENTER, Vec2::ZERO)
                .frame(modal_frame(if idx == 0 { ACCENT_AMBER } else { ACCENT_CYAN }))
                .show(ctx, |ui| {
                    let mut style = (*ui.ctx().style()).clone();
                    style.spacing.scroll = egui::style::ScrollStyle::solid();
                    ui.set_style(style);

                    ui.horizontal(|ui| {
                        ui.image((emblem_tex.id(), Vec2::splat(36.0)));
                        ui.vertical(|ui| {
                            ui.label(RichText::new(lvl.subtitle).strong().size(11.0).color(ACCENT_AMBER));
                            ui.label(RichText::new(lvl.title).strong().size(19.0).color(TEXT_WHITE));
                        });
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::TOP), |ui| {
                            if close_x_btn(ui) {
                                close_modal = true;
                            }
                        });
                    });
                    ui.add_space(8.0);

                    egui::ScrollArea::vertical()
                        .id_salt(("lvl_brief_scroll", idx))
                        .max_height(body_max_h)
                        .auto_shrink([false, true])
                        .show(ui, |ui| {
                            ui.label(RichText::new(lvl.briefing).size(13.5).color(TEXT_WHITE));
                            ui.add_space(10.0);

                            // On Lab 0, show the 4 Plain-English Quantum Symbol & Screen Decoder Cards!
                            if idx == 0 {
                                primer_card(
                                    ui,
                                    "1. WHAT DO THE BRACKETS  |0>,  |1>,  AND  |psi>  MEAN?",
                                    ACCENT_CYAN,
                                    &[
                                        ("The '|...>' Symbol:", "Called a 'ket' (invented by physicist Paul Dirac). Think of it as a simple name-tag telling you 'this is the state of a quantum bit'!"),
                                        ("|0> and |1>:", "Just like a light switch: |0> ('ket zero') means completely OFF, and |1> ('ket one') means completely ON."),
                                        ("|00>, |01>, |11>:", "With 2 or more rails, we list every rail top-to-bottom inside one tag: |10> simply means 'top qubit is 1, bottom qubit is 0'."),
                                        ("|psi> ('ket sigh'):", "Quantum shorthand for 'whatever state our qubit is in right now'—just like 'x' in algebra!"),
                                    ],
                                );
                                primer_card(
                                    ui,
                                    "2. SUPERPOSITION  |+>  &  WHY 'sqrt(2)' SHOWS UP",
                                    ACCENT_GREEN,
                                    &[
                                        ("|+> = (|0> + |1>)/sqrt(2):", "Means an equal 50/50 blend of |0> and |1> at the exact same time!"),
                                        ("Why divide by sqrt(2)?", "Quantum states are WAVES, and the chance of measuring 0 or 1 equals the wave height SQUARED. Since (1/sqrt(2))^2 = 1/2, both |0> and |1> get a 50% chance!"),
                                        ("|+> vs |-> (Wave Sign):", "Waves can point up (+) or down (-). Both |+> and |-> give 50/50 odds if measured right away, but opposite signs make waves cancel or add at the next gate!"),
                                    ],
                                );
                                primer_card(
                                    ui,
                                    "3. READING THE 3D GLOBE (BLOCH SPHERE) & COLORS",
                                    ACCENT_PURPLE,
                                    &[
                                        ("The 3D Globe (Bottom Center):", "Shows your qubit like a 3D compass needle! Pointing UP (North Pole) = |0>. Pointing DOWN (South Pole) = |1>. Pointing SIDEWAYS (Equator) = 50/50 Superposition!"),
                                        ("Bar Colors (Wave Timing / Phase):", "Cyan = +1 (0 deg), Green = +i (90 deg), Red = -1 (180 deg), Gold = -i (270 deg)."),
                                        ("Fidelity (Match Score):", "A simple 0% to 100% score in the bottom-right chart showing how closely your qubit matches the lab's goal!"),
                                    ],
                                );
                                primer_card(
                                    ui,
                                    "4. HOW TO PLAY THIS BENCH (READ LEFT -> RIGHT LIKE MUSIC)",
                                    ACCENT_AMBER,
                                    &[
                                        ("Place / Erase Gates:", "Click a gate on the right sidebar, then click an open box on the gold rail q[0]. Right-click any gate you placed to remove it."),
                                        ("Run vs Slow-Motion Step:", "Press SPACE (RUN PULSE) to watch your pulse sweep left-to-right, or press '.' (STEP) to advance one column at a time!"),
                                    ],
                                );
                            }

                            egui::Frame::NONE
                                .fill(Color32::from_rgb(14, 30, 42))
                                .stroke(Stroke::new(1.0_f32, ACCENT_GREEN))
                                .corner_radius(CornerRadius::same(6))
                                .inner_margin(egui::Margin::symmetric(12, 8))
                                .show(ui, |ui| {
                                    ui.set_width(ui.available_width());
                                    ui.label(
                                        RichText::new(format!("OBJECTIVE: {}", lvl.goal_text))
                                            .strong()
                                            .size(12.5)
                                            .color(ACCENT_GREEN),
                                    );
                                    ui.label(
                                        RichText::new(format!(
                                            "3-Star Optimal Par: <= {} gate(s)  |  Circuit Depth <= {}",
                                            lvl.par_gates, lvl.par_depth
                                        ))
                                        .monospace()
                                        .size(11.0)
                                        .color(ACCENT_AMBER),
                                    );
                                });

                            // Opt-in 2-Tier Progressive Hints
                            if sim.hint_tier >= 1 {
                                ui.add_space(8.0);
                                egui::Frame::NONE
                                    .fill(Color32::from_rgb(26, 20, 42))
                                    .stroke(Stroke::new(1.0_f32, ACCENT_PURPLE))
                                    .corner_radius(CornerRadius::same(6))
                                    .inner_margin(egui::Margin::symmetric(12, 8))
                                    .show(ui, |ui| {
                                        ui.set_width(ui.available_width());
                                        ui.label(
                                            RichText::new("TIER 1 — CONCEPT NUDGE")
                                                .strong()
                                                .size(10.5)
                                                .color(ACCENT_PURPLE),
                                        );
                                        ui.label(RichText::new(lvl.hint_nudge).size(12.5).color(TEXT_WHITE));
                                    });
                            }
                            if sim.hint_tier >= 2 {
                                ui.add_space(6.0);
                                egui::Frame::NONE
                                    .fill(Color32::from_rgb(36, 28, 14))
                                    .stroke(Stroke::new(1.0_f32, ACCENT_AMBER))
                                    .corner_radius(CornerRadius::same(6))
                                    .inner_margin(egui::Margin::symmetric(12, 8))
                                    .show(ui, |ui| {
                                        ui.set_width(ui.available_width());
                                        ui.label(
                                            RichText::new("TIER 2 — EXACT STEP-BY-STEP GUIDE")
                                                .strong()
                                                .size(10.5)
                                                .color(ACCENT_AMBER),
                                        );
                                        ui.label(RichText::new(lvl.hint_tactical).size(12.5).color(TEXT_WHITE));
                                    });
                            }
                        });

                    ui.add_space(8.0);
                    ui.horizontal_wrapped(|ui| {
                        if sim.hint_tier == 0 {
                            let h_btn = action_btn("HINT [I]", ACCENT_PURPLE, false, 96.0);
                            if ui.add(h_btn).clicked() {
                                sim.hint_tier = 1;
                                sim.pending_sfx.push(SfxEvent::Select);
                            }
                        } else if sim.hint_tier == 1 {
                            let h2_btn = action_btn("STEP-BY-STEP", ACCENT_AMBER, false, 122.0);
                            if ui.add(h2_btn).clicked() {
                                sim.hint_tier = 2;
                                sim.pending_sfx.push(SfxEvent::Select);
                            }
                        }

                        let why_btn = action_btn("WHY? [W]", ACCENT_GREEN, false, 92.0);
                        if ui
                            .add(why_btn)
                            .on_hover_text("Why this lab's concepts & technology matter in quantum computing [W]")
                            .clicked()
                        {
                            *overlay = Overlay::Why(idx);
                            sim.pending_sfx.push(SfxEvent::Select);
                        }

                        if let Some(yt) = &vid_id {
                            let v_btn = action_btn("> VIDEO GUIDE [V]", ACCENT_RED, false, 146.0);
                            if ui.add(v_btn).clicked() {
                                open_lab_video(lvl.title, yt);
                                sim.pending_sfx.push(SfxEvent::Select);
                            }
                        }

                        if idx > 0 {
                            let p0_btn = action_btn("LAB 0 PRIMER", ACCENT_AMBER, false, 108.0);
                            if ui
                                .add(p0_btn)
                                .on_hover_text("Jump to Lab 0 Plain-English Symbols & Basics Primer")
                                .clicked()
                            {
                                jump_to_level = Some(0);
                                close_modal = true;
                            }
                        }

                        let clone_btn = action_btn("SANDBOX", TEXT_MUTED, false, 88.0);
                        if ui
                            .add(clone_btn)
                            .on_hover_text("Open a copy of this lab inside Free-Build Sandbox Mode")
                            .clicked()
                        {
                            sim.clone_current_level_to_sandbox();
                            close_modal = true;
                        }

                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            let go_btn = action_btn("START LAB [ENTER]", ACCENT_CYAN, true, 148.0);
                            if ui.add(go_btn).clicked() {
                                close_modal = true;
                            }
                        });
                    });
                });
        }

        // 1b. Why It Matters — Wider Quantum Computing Significance [W]
        Overlay::Why(idx) => {
            let lvl = sim.levels[idx].clone();
            let vid_id = videos.id_for_level(idx).map(|s| s.to_string());
            let target_w = 720.0_f32;
            let w = target_w.min(screen.width() - 32.0);
            let body_max_h = (screen.height() - 190.0).clamp(240.0, 480.0);
            egui::Window::new("WHY IT MATTERS")
                .order(Order::Foreground)
                .collapsible(false)
                .resizable(false)
                .title_bar(false)
                .min_width(w)
                .max_width(w)
                .anchor(egui::Align2::CENTER_CENTER, Vec2::ZERO)
                .frame(modal_frame(ACCENT_GREEN))
                .show(ctx, |ui| {
                    let mut style = (*ui.ctx().style()).clone();
                    style.spacing.scroll = egui::style::ScrollStyle::solid();
                    ui.set_style(style);

                    ui.horizontal(|ui| {
                        ui.image((emblem_tex.id(), Vec2::splat(36.0)));
                        ui.vertical(|ui| {
                            ui.label(
                                RichText::new("WHY IT MATTERS IN QUANTUM COMPUTING")
                                    .strong()
                                    .size(11.0)
                                    .color(ACCENT_GREEN),
                            );
                            ui.label(RichText::new(lvl.title).strong().size(18.5).color(TEXT_WHITE));
                            ui.label(RichText::new(lvl.subtitle).size(11.5).color(TEXT_MUTED));
                        });
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::TOP), |ui| {
                            if close_x_btn(ui) {
                                close_modal = true;
                            }
                        });
                    });
                    ui.add_space(10.0);

                    egui::ScrollArea::vertical()
                        .id_salt(("lvl_why_scroll", idx))
                        .max_height(body_max_h)
                        .auto_shrink([false, true])
                        .show(ui, |ui| {
                            egui::Frame::NONE
                                .fill(Color32::from_rgb(13, 28, 34))
                                .stroke(Stroke::new(1.0_f32, ACCENT_GREEN))
                                .corner_radius(CornerRadius::same(6))
                                .inner_margin(egui::Margin::symmetric(14, 12))
                                .show(ui, |ui| {
                                    ui.set_width(ui.available_width());
                                    for (p_idx, para) in lvl.why_it_matters.split("\n\n").enumerate() {
                                        if p_idx > 0 {
                                            ui.add_space(10.0);
                                        }
                                        if let Some((heading, body)) = para.split_once(": ") {
                                            if heading.len() <= 36
                                                && heading
                                                    .chars()
                                                    .all(|c| c.is_ascii_uppercase() || c.is_ascii_digit() || c == ' ' || c == '&' || c == '/' || c == '-')
                                            {
                                                ui.label(
                                                    RichText::new(heading)
                                                        .strong()
                                                        .size(11.0)
                                                        .color(ACCENT_AMBER),
                                                );
                                                ui.add_space(2.0);
                                                ui.label(RichText::new(body).size(13.5).color(TEXT_WHITE));
                                                continue;
                                            }
                                        }
                                        ui.label(RichText::new(para).size(13.5).color(TEXT_WHITE));
                                    }
                                });
                        });

                    ui.add_space(10.0);
                    ui.horizontal_wrapped(|ui| {
                        let br_btn = action_btn("BRIEFING [H]", ACCENT_CYAN, false, 114.0);
                        if ui.add(br_btn).clicked() {
                            *overlay = Overlay::Level(idx);
                            sim.pending_sfx.push(SfxEvent::Select);
                        }

                        let gl_btn = action_btn("GLOSSARY [T]", ACCENT_AMBER, false, 118.0);
                        if ui.add(gl_btn).clicked() {
                            *overlay = Overlay::Glossary;
                            sim.pending_sfx.push(SfxEvent::Select);
                        }

                        if let Some(yt) = &vid_id {
                            let v_btn = action_btn("> VIDEO GUIDE [V]", ACCENT_RED, false, 146.0);
                            if ui.add(v_btn).clicked() {
                                open_lab_video(lvl.title, yt);
                                sim.pending_sfx.push(SfxEvent::Select);
                            }
                        }

                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            let back_btn = action_btn("BACK TO LAB [ESC]", ACCENT_GREEN, true, 148.0);
                            if ui.add(back_btn).clicked() {
                                close_modal = true;
                            }
                        });
                    });
                });
        }

        // 2. Quantum Gate / Unitary Matrix / QPU Hardware Spec Card
        Overlay::Comp(key) => {
            let w = 580.0_f32.min(screen.width() - 32.0);
            egui::Window::new("HARDWARE SPEC")
                .order(Order::Foreground)
                .collapsible(false)
                .resizable(false)
                .title_bar(false)
                .min_width(w)
                .max_width(w)
                .anchor(egui::Align2::CENTER_CENTER, Vec2::ZERO)
                .frame(modal_frame(ACCENT_CYAN))
                .show(ctx, |ui| {
                    if let Some(doc) = hardware_doc(key) {
                        ui.horizontal(|ui| {
                            ui.label(RichText::new(doc.title).strong().size(18.0).color(doc.color));
                            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                if close_x_btn(ui) {
                                    close_modal = true;
                                }
                            });
                        });
                        ui.add_space(8.0);
                        egui::Frame::NONE
                            .fill(Color32::from_rgb(10, 15, 24))
                            .stroke(Stroke::new(1.0_f32, doc.color))
                            .corner_radius(CornerRadius::same(6))
                            .inner_margin(egui::Margin::symmetric(12, 8))
                            .show(ui, |ui| {
                                ui.set_width(ui.available_width());
                                ui.label(
                                    RichText::new("MATH SHORTCUT (OPTIONAL)")
                                        .strong()
                                        .size(10.0)
                                        .color(TEXT_MUTED),
                                );
                                ui.label(
                                    RichText::new(doc.matrix_ascii)
                                        .monospace()
                                        .size(12.5)
                                        .color(doc.color),
                                );
                            });
                        ui.add_space(10.0);
                        ui.label(RichText::new("HOW IT WORKS IN PLAIN ENGLISH").strong().size(10.5).color(ACCENT_CYAN));
                        ui.label(RichText::new(doc.physics).size(13.0).color(TEXT_WHITE));
                        ui.add_space(8.0);
                        ui.label(RichText::new("WHAT IT DOES ON THIS BENCH").strong().size(10.5).color(ACCENT_GREEN));
                        ui.label(RichText::new(doc.rule).size(13.0).color(TEXT_WHITE));
                        ui.add_space(8.0);
                        ui.label(RichText::new("HELPFUL TIP").strong().size(10.5).color(ACCENT_AMBER));
                        ui.label(RichText::new(doc.tip).size(12.5).color(ACCENT_AMBER));
                    } else {
                        ui.label("Specification not found.");
                    }
                    ui.add_space(12.0);
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if ui.add(action_btn("CLOSE [ESC]", ACCENT_CYAN, true, 120.0)).clicked() {
                            close_modal = true;
                        }
                    });
                });
        }

        // 3. UI Help & Controls Manual [F1]
        Overlay::UiHelp => {
            let w = 740.0_f32.min(screen.width() - 32.0);
            let help_scroll_h = (screen.height() - 210.0).clamp(260.0, 500.0);
            egui::Window::new("UI HELP")
                .order(Order::Foreground)
                .collapsible(false)
                .resizable(false)
                .title_bar(false)
                .min_width(w)
                .max_width(w)
                .anchor(egui::Align2::CENTER_CENTER, Vec2::ZERO)
                .frame(modal_frame(ACCENT_CYAN))
                .show(ctx, |ui| {
                    ui.horizontal(|ui| {
                        ui.label(
                            RichText::new("QC BENCH — INTERFACE & CONTROLS MANUAL [F1]")
                                .strong()
                                .size(17.5)
                                .color(ACCENT_CYAN),
                        );
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            if close_x_btn(ui) {
                                close_modal = true;
                            }
                        });
                    });
                    ui.add_space(8.0);
                    egui::ScrollArea::vertical()
                        .id_salt("ui_help_scroll")
                        .max_height(help_scroll_h)
                        .auto_shrink([false, true])
                        .show(ui, |ui| {
                        help_section(
                            ui,
                            "PLACING, DRAG-PAINTING & ERASING GATES",
                            &[
                                "1-Qubit Gates (H, X, Y, Z, S, T, Ry, Dial Rx/Ry/Rz, ECH, DRG, ISO, MCM): Left-Click or Click-and-Drag across cells to paint rapidly (1-step Undo per stroke)!",
                                "Continuous Angle Dials (Dial Rx/Ry/Rz): Tune any custom angle (-180..+180 deg) via the sidebar slider or preset pills; Rz(deg) & Z execute in 0ns as Virtual-Z software shifts!",
                                "2-Qubit Gates (CNOT, CZ, CS, CT, SWAP, c->X, c->Z, c->S): 1st Left-Click sets Control/Anchor rail; 2nd Left-Click on another rail completes the bridge in that same column!",
                                "3-Qubit Gates (Toffoli CCX, Fredkin CSWAP): Click 3 distinct rails in sequence (ESC or R-Click cancels).",
                                "Erase / Remove: Right-Click or Right-Drag across cells, or toggle ERASE TOOL [X] to drag-erase on touch/trackpad.",
                                "Inspect Matrix & QPU Physics: Click '?' on any sidebar card or Shift+Click any chip tile.",
                            ],
                        );
                        help_section(
                            ui,
                            "SIMULATION, +10ns STEP DEBUGGER & TELEMETRY",
                            &[
                                "[SPACE] — Fire microwave control pulse wavefront across all superconducting rails.",
                                "[.] (Period / STEP) — Advance exactly +10ns (1 gate column) while paused to watch Bloch vectors & phase evolve gate-by-gate!",
                                "[P] — Pause / Resume active pulse train; click 0.5x / 1x / 2x pill to change speed.",
                                "[L] — Toggle Live State Preview while editing.",
                                "[C] — Toggle Colorblind / High-Contrast Phase Glyphs (+1, +i, -1, -i, +w).",
                            ],
                        );
                        help_section(
                            ui,
                            "OPENQASM 3.0 IMPORTER, CHALLENGE BUILDER & SHORTCUTS",
                            &[
                                "[K] — Live Statevector, 1,024-Shot Sampler & OpenQASM 2.0/3.0 Exporter + Importer (paste Qiskit/OpenQASM code directly onto the bench!).",
                                "[S] — Toggle Free-Build Sandbox Lab (custom qubits/columns, #bp= share links, and Educator #challenge= Builder with student verification codes).",
                                "[T] — Open Searchable Quantum Computing Terminology & QPU Glossary.",
                                "[G] — Open 33-Lab Quantum Lab Report & Printable Completion Certificate.",
                                "[H] / [W] / [I] / [V] — Open Level Briefing / Why It Matters / Progressive Hints / Lab Video Guide.",
                                "[Cmd/Ctrl+Z] / [Cmd/Ctrl+Shift+Z] — 64-step Undo / Redo.",
                            ],
                        );
                    });
                    ui.add_space(10.0);
                    ui.horizontal(|ui| {
                        if ui.add(action_btn("OPEN GLOSSARY [T]", ACCENT_AMBER, false, 155.0)).clicked() {
                            *overlay = Overlay::Glossary;
                            sim.pending_sfx.push(SfxEvent::Select);
                        }
                        if ui
                            .add(action_btn("LAB 0 SYMBOLS PRIMER [0]", ACCENT_GREEN, false, 185.0))
                            .clicked()
                        {
                            jump_to_level = Some(0);
                            *overlay = Overlay::Level(0);
                            sim.pending_sfx.push(SfxEvent::Select);
                        }
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            if ui.add(action_btn("GOT IT [ESC]", ACCENT_CYAN, true, 130.0)).clicked() {
                                close_modal = true;
                            }
                        });
                    });
                });
        }

        // 4. Searchable Quantum Computing Glossary [T]
        Overlay::Glossary => {
            let w = 840.0_f32.min(screen.width() - 32.0);
            let gl_scroll_h = (screen.height() - 235.0).clamp(320.0, 560.0);
            let entries = filter_glossary(glossary);
            let q_lower = glossary.query.trim().to_lowercase();
            let show_hw = matches!(
                glossary.active_category(),
                GlossaryCategory::All | GlossaryCategory::Gates | GlossaryCategory::Hardware
            );
            let matched_hw: Vec<&HardwareDoc> = if show_hw {
                HARDWARE_DOCS
                    .iter()
                    .filter(|d| {
                        if q_lower.is_empty() {
                            true
                        } else {
                            d.key.to_lowercase().contains(&q_lower)
                                || d.title.to_lowercase().contains(&q_lower)
                                || d.physics.to_lowercase().contains(&q_lower)
                                || d.rule.to_lowercase().contains(&q_lower)
                        }
                    })
                    .collect()
            } else {
                Vec::new()
            };
            let total_matches = entries.len() + matched_hw.len();

            egui::Window::new("GLOSSARY")
                .order(Order::Foreground)
                .collapsible(false)
                .resizable(false)
                .title_bar(false)
                .min_width(w)
                .max_width(w)
                .anchor(egui::Align2::CENTER_CENTER, Vec2::ZERO)
                .frame(modal_frame(ACCENT_AMBER))
                .show(ctx, |ui| {
                    let mut style = (*ui.ctx().style()).clone();
                    style.spacing.scroll = egui::style::ScrollStyle::solid();
                    ui.set_style(style);

                    ui.horizontal(|ui| {
                        ui.label(
                            RichText::new("QUANTUM COMPUTING TERMINOLOGY & QPU ENCYCLOPEDIA [T]")
                                .strong()
                                .size(18.0)
                                .color(ACCENT_AMBER),
                        );
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            if close_x_btn(ui) {
                                close_modal = true;
                            }
                            ui.label(
                                RichText::new(format!("{total_matches} entries"))
                                    .monospace()
                                    .size(11.5)
                                    .color(TEXT_MUTED),
                            );
                        });
                    });
                    ui.add_space(6.0);
                    ui.horizontal(|ui| {
                        ui.label(RichText::new("SEARCH:").strong().size(11.5).color(TEXT_MUTED));
                        let clear_reserve = if glossary.query.is_empty() { 8.0 } else { 72.0 };
                        let search_w = (ui.available_width() - clear_reserve).max(200.0);
                        ui.add(
                            egui::TextEdit::singleline(&mut glossary.query)
                                .hint_text("Filter terms, gates & hardware (e.g. Bloch, QFT, Grover, Transmon, QEC, Virtual-Z)...")
                                .desired_width(search_w),
                        );
                        if !glossary.query.is_empty() && ui.button("Clear").clicked() {
                            glossary.query.clear();
                        }
                    });
                    ui.add_space(6.0);
                    ui.horizontal_wrapped(|ui| {
                        for cat in GlossaryCategory::ALL_TABS {
                            let sel = glossary.active_category() == cat;
                            let b = egui::Button::new(
                                RichText::new(cat.label())
                                    .strong()
                                    .size(11.0)
                                    .color(if sel { BG_DARK } else { cat.color() }),
                            )
                            .fill(if sel { cat.color() } else { PANEL_BG })
                            .stroke(Stroke::new(1.0_f32, cat.color()))
                            .corner_radius(CornerRadius::same(5))
                            .min_size(Vec2::new(86.0, 24.0));
                            if ui.add(b).clicked() {
                                glossary.category = Some(cat);
                                sim.pending_sfx.push(SfxEvent::Select);
                            }
                        }
                    });
                    ui.add_space(8.0);

                    egui::ScrollArea::vertical()
                        .id_salt("glossary_entries_scroll")
                        .min_scrolled_height(gl_scroll_h)
                        .max_height(gl_scroll_h)
                        .auto_shrink([false, false])
                        .show(ui, |ui| {
                            ui.set_min_height(gl_scroll_h - 12.0);
                            if total_matches == 0 {
                                ui.add_space(24.0);
                                ui.vertical_centered(|ui| {
                                    ui.label(
                                        RichText::new("No matching quantum terms or QPU components found.")
                                            .size(13.5)
                                            .color(TEXT_MUTED),
                                    );
                                });
                            }
                            for entry in entries {
                                egui::Frame::NONE
                                    .fill(Color32::from_rgb(16, 22, 34))
                                    .stroke(Stroke::new(1.0_f32, GRID_LINE))
                                    .corner_radius(CornerRadius::same(6))
                                    .inner_margin(egui::Margin::symmetric(12, 9))
                                    .show(ui, |ui| {
                                        ui.set_width(ui.available_width());
                                        ui.horizontal(|ui| {
                                            ui.label(
                                                RichText::new(format!("[{}]", entry.abbr))
                                                    .monospace()
                                                    .strong()
                                                    .size(12.5)
                                                    .color(entry.category.color()),
                                            );
                                            ui.label(
                                                RichText::new(entry.term)
                                                    .strong()
                                                    .size(14.0)
                                                    .color(TEXT_WHITE),
                                            );
                                        });
                                        ui.add_space(2.0);
                                        ui.label(RichText::new(entry.summary).size(12.5).color(TEXT_WHITE));
                                        ui.add_space(2.0);
                                        ui.label(
                                            RichText::new(format!("On Bench: {}", entry.bench_context))
                                                .size(11.5)
                                                .color(ACCENT_CYAN),
                                        );
                                    });
                                ui.add_space(6.0);
                            }

                            if !matched_hw.is_empty() {
                                ui.add_space(6.0);
                                ui.label(
                                    RichText::new("GATE & QPU HARDWARE SPECIFICATIONS")
                                        .strong()
                                        .size(11.5)
                                        .color(ACCENT_AMBER),
                                );
                                ui.add_space(4.0);
                                for doc in matched_hw {
                                    egui::Frame::NONE
                                        .fill(Color32::from_rgb(14, 20, 31))
                                        .stroke(Stroke::new(1.0_f32, doc.color))
                                        .corner_radius(CornerRadius::same(6))
                                        .inner_margin(egui::Margin::symmetric(12, 9))
                                        .show(ui, |ui| {
                                            ui.set_width(ui.available_width());
                                            ui.horizontal(|ui| {
                                                ui.label(
                                                    RichText::new(format!("[{}]", doc.key))
                                                        .monospace()
                                                        .strong()
                                                        .size(12.0)
                                                        .color(doc.color),
                                                );
                                                ui.label(
                                                    RichText::new(doc.title)
                                                        .strong()
                                                        .size(13.5)
                                                        .color(TEXT_WHITE),
                                                );
                                            });
                                            ui.label(RichText::new(doc.physics).size(12.0).color(TEXT_WHITE));
                                            ui.label(
                                                RichText::new(format!("Rule: {}", doc.rule))
                                                    .size(11.5)
                                                    .color(ACCENT_GREEN),
                                            );
                                        });
                                    ui.add_space(6.0);
                                }
                            }
                        });
                    ui.add_space(10.0);
                    ui.horizontal(|ui| {
                        if ui
                            .add(action_btn("? UI HELP [F1]", ACCENT_CYAN, false, 135.0))
                            .clicked()
                        {
                            *overlay = Overlay::UiHelp;
                            sim.pending_sfx.push(SfxEvent::Select);
                        }
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            if ui.add(action_btn("CLOSE [ESC]", ACCENT_AMBER, true, 130.0)).clicked() {
                                close_modal = true;
                            }
                        });
                    });
                });
        }

        // 5. Live Statevector, 1024-Shot Sampler & OpenQASM 3.0 Inspector [K]
        Overlay::Inspector => {
            let w = 780.0_f32.min(screen.width() - 32.0);
            egui::Window::new("QUANTUM INSPECTOR")
                .order(Order::Foreground)
                .collapsible(false)
                .resizable(false)
                .title_bar(false)
                .min_width(w)
                .max_width(w)
                .anchor(egui::Align2::CENTER_CENTER, Vec2::ZERO)
                .frame(modal_frame(ACCENT_TEAL))
                .show(ctx, |ui| {
                    ui.horizontal(|ui| {
                        ui.label(
                            RichText::new("LIVE STATEVECTOR, 1024-SHOT SAMPLER & OPENQASM 3.0 [K]")
                                .strong()
                                .size(16.5)
                                .color(ACCENT_TEAL),
                        );
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            if close_x_btn(ui) {
                                close_modal = true;
                            }
                        });
                    });
                    ui.add_space(8.0);

                    let reg = sim.displayed_register().clone();
                    let ket = reg.format_ket_string(8);
                    egui::Frame::NONE
                        .fill(Color32::from_rgb(12, 20, 30))
                        .stroke(Stroke::new(1.0_f32, ACCENT_CYAN))
                        .corner_radius(CornerRadius::same(6))
                        .inner_margin(egui::Margin::symmetric(10, 8))
                        .show(ui, |ui| {
                            ui.set_width(ui.available_width());
                            ui.label(RichText::new("DIRAC KET STATE |psi>").strong().size(10.0).color(TEXT_MUTED));
                            ui.label(RichText::new(&ket).monospace().size(13.0).color(ACCENT_CYAN));
                        });
                    ui.add_space(8.0);

                    // Top non-zero basis amplitudes + 1024-shot empirical counts
                    let probs = reg.basis_probabilities();
                    let amps = reg.representative_amplitudes();
                    if sim.sampled_shots.len() != probs.len() {
                        sim.sampled_shots = reg.sample_shots(1024, sim.sample_seed);
                    }
                    ui.horizontal(|ui| {
                        ui.label(
                            RichText::new("BASIS AMPLITUDES & 1,024-SHOT QPU READOUT")
                                .strong()
                                .size(11.0)
                                .color(TEXT_WHITE),
                        );
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            if ui
                                .add(action_btn("RESAMPLE 1024 SHOTS", ACCENT_PURPLE, false, 155.0))
                                .clicked()
                            {
                                sim.resample_1024_shots();
                            }
                        });
                    });
                    ui.add_space(4.0);

                    egui::ScrollArea::vertical()
                        .id_salt("insp_amps_scroll")
                        .max_height(160.0)
                        .auto_shrink([false, true])
                        .show(ui, |ui| {
                            for i in 0..probs.len() {
                                if probs[i] < 0.002 && sim.sampled_shots.get(i).copied().unwrap_or(0) == 0 {
                                    continue;
                                }
                                let c = amps[i];
                                let (pcol, glyph) = phase_color_and_glyph(c.arg());
                                let shots = sim.sampled_shots.get(i).copied().unwrap_or(0);
                                ui.horizontal(|ui| {
                                    ui.label(
                                        RichText::new(format!(
                                            "|{:0width$b}>  ({:+.3} {:+.3}i)  P={:>5.1}%  Phase={:<3}  Shots={:>4}/1024",
                                            i,
                                            c.re,
                                            c.im,
                                            probs[i] * 100.0,
                                            glyph,
                                            shots,
                                            width = reg.num_qubits
                                        ))
                                        .monospace()
                                        .size(11.5)
                                        .color(pcol),
                                    );
                                });
                            }
                        });

                    ui.add_space(8.0);
                    if !sim.qasm_editor_dirty {
                        sim.qasm_import_buf = sim.export_current_qasm();
                    }
                    ui.horizontal_wrapped(|ui| {
                        ui.label(
                            RichText::new("OPENQASM 2.0 / 3.0 (EDIT OR PASTE QISKIT CODE TO IMPORT)")
                                .strong()
                                .size(11.0)
                                .color(ACCENT_AMBER),
                        );
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            if ui
                                .add(action_btn("COPY OPENQASM 3.0", ACCENT_AMBER, true, 148.0))
                                .clicked()
                            {
                                let cur = sim.qasm_import_buf.clone();
                                ctx.copy_text(cur);
                                sim.qasm_import_msg =
                                    Some(("Copied OpenQASM code to clipboard!".into(), ACCENT_GREEN));
                                sim.status_msg = "Copied OpenQASM 3.0 circuit to clipboard!".into();
                                sim.status_color = ACCENT_GREEN;
                                sim.pending_sfx.push(SfxEvent::Select);
                            }
                            if ui
                                .add(action_btn("IMPORT TO SANDBOX", ACCENT_GREEN, true, 152.0))
                                .on_hover_text("Parse OpenQASM 2.0 / 3.0 code below and load onto the Sandbox QPU bench!")
                                .clicked()
                            {
                                let code = sim.qasm_import_buf.clone();
                                match sim.import_openqasm_into_sandbox(&code) {
                                    Ok(()) => {
                                        sim.qasm_import_msg = None;
                                        close_modal = true;
                                    }
                                    Err(err) => {
                                        sim.qasm_import_msg = Some((err, ACCENT_RED));
                                        sim.pending_sfx.push(SfxEvent::Fail);
                                    }
                                }
                            }
                            if sim.qasm_editor_dirty
                                && ui
                                    .add(action_btn("RESET", TEXT_MUTED, false, 68.0))
                                    .on_hover_text("Restore live OpenQASM from current QPU bench")
                                    .clicked()
                            {
                                sim.qasm_editor_dirty = false;
                                sim.qasm_import_msg = None;
                                sim.qasm_import_buf = sim.export_current_qasm();
                                sim.pending_sfx.push(SfxEvent::Select);
                            }
                        });
                    });
                    ui.add_space(4.0);
                    egui::ScrollArea::vertical()
                        .id_salt("qasm_scroll")
                        .max_height(175.0)
                        .auto_shrink([false, true])
                        .show(ui, |ui| {
                            let resp = ui.add(
                                egui::TextEdit::multiline(&mut sim.qasm_import_buf)
                                    .code_editor()
                                    .desired_rows(7)
                                    .desired_width(f32::INFINITY),
                            );
                            if resp.changed() {
                                sim.qasm_editor_dirty = true;
                                sim.qasm_import_msg = None;
                            }
                        });

                    if let Some((msg, col)) = &sim.qasm_import_msg {
                        ui.add_space(3.0);
                        ui.label(RichText::new(msg).size(11.5).color(*col));
                    }

                    ui.add_space(8.0);
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if ui.add(action_btn("CLOSE [ESC]", ACCENT_TEAL, true, 120.0)).clicked() {
                            close_modal = true;
                        }
                    });
                });
        }

        // 6. Sandbox Starter Labs, #bp= / OpenQASM Import & Dedicated Educator Challenge Builder
        Overlay::SandboxShare => {
            let w = 780.0_f32.min(screen.width() - 32.0);
            let sb_scroll_h = (screen.height() - 220.0).clamp(280.0, 520.0);
            egui::Window::new("SANDBOX SHARE")
                .order(Order::Foreground)
                .collapsible(false)
                .resizable(false)
                .title_bar(false)
                .min_width(w)
                .max_width(w)
                .anchor(egui::Align2::CENTER_CENTER, Vec2::ZERO)
                .frame(modal_frame(ACCENT_PURPLE))
                .show(ctx, |ui| {
                    let mut style = (*ui.ctx().style()).clone();
                    style.spacing.scroll = egui::style::ScrollStyle::solid();
                    ui.set_style(style);

                    ui.horizontal(|ui| {
                        ui.label(
                            RichText::new("SANDBOX LABS, #bp= / QASM IMPORT & EDUCATOR CHALLENGE BUILDER")
                                .strong()
                                .size(15.5)
                                .color(ACCENT_PURPLE),
                        );
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            if close_x_btn(ui) {
                                close_modal = true;
                            }
                        });
                    });
                    ui.add_space(6.0);

                    // Top Mode Switcher: SHARE & IMPORT vs EDUCATOR CHALLENGE BUILDER
                    ui.horizontal(|ui| {
                        let half = (ui.available_width() - 8.0) * 0.5;
                        for (tab, title, col) in [
                            (
                                SandboxShareTab::ShareImport,
                                "STARTER LABS, #bp= & OPENQASM IMPORT",
                                ACCENT_PURPLE,
                            ),
                            (
                                SandboxShareTab::ChallengeBuilder,
                                "EDUCATOR #challenge= ASSIGNMENT BUILDER",
                                ACCENT_AMBER,
                            ),
                        ] {
                            let sel = sim.share_tab == tab;
                            let b = egui::Button::new(
                                RichText::new(title)
                                    .strong()
                                    .size(11.0)
                                    .color(if sel { BG_DARK } else { col }),
                            )
                            .fill(if sel { col } else { PANEL_BG })
                            .stroke(Stroke::new(1.2_f32, col))
                            .corner_radius(CornerRadius::same(6))
                            .min_size(Vec2::new(half, 28.0));
                            if ui.add(b).clicked() {
                                sim.share_tab = tab;
                                if tab == SandboxShareTab::ChallengeBuilder {
                                    if sim.builder_inventory.is_empty() {
                                        sim.sync_builder_from_sandbox();
                                    }
                                } else {
                                    sim.refresh_sandbox_json();
                                }
                                sim.pending_sfx.push(SfxEvent::Select);
                            }
                        }
                    });
                    ui.add_space(8.0);

                    match sim.share_tab {
                        SandboxShareTab::ShareImport => {
                            ui.label(
                                RichText::new("STARTER QUANTUM LABS")
                                    .strong()
                                    .size(10.5)
                                    .color(ACCENT_CYAN),
                            );
                            ui.horizontal_wrapped(|ui| {
                                for tpl in ChipSim::starter_sandbox_templates() {
                                    let b = egui::Button::new(
                                        RichText::new(&tpl.name).strong().size(11.0).color(TEXT_WHITE),
                                    )
                                    .fill(PANEL_BG)
                                    .stroke(Stroke::new(1.0_f32, ACCENT_CYAN))
                                    .corner_radius(CornerRadius::same(5));
                                    if ui.add(b).clicked() {
                                        let _ = sim.load_sandbox_blueprint(tpl, false);
                                        sim.enter_sandbox();
                                        sim.refresh_sandbox_json();
                                        sim.pending_sfx.push(SfxEvent::Place);
                                    }
                                }
                            });

                            ui.add_space(8.0);
                            ui.horizontal_wrapped(|ui| {
                                ui.label(RichText::new("LAB NAME:").strong().size(11.0).color(TEXT_MUTED));
                                if ui
                                    .add(
                                        egui::TextEdit::singleline(&mut sim.sandbox_bp.name)
                                            .desired_width(230.0),
                                    )
                                    .changed()
                                {
                                    sim.refresh_sandbox_json();
                                }

                                if ui
                                    .add(action_btn("COPY #bp= SHARE URL", ACCENT_PURPLE, true, 165.0))
                                    .clicked()
                                {
                                    sim.write_board_to_sandbox_bp();
                                    if let Ok(frag) = sim.sandbox_bp.to_share_fragment(false) {
                                        let url = format!("{PLAY_PAGE_URL}{frag}");
                                        ctx.copy_text(url);
                                        sim.sandbox_json_msg = Some((
                                            "Copied playable #bp= Sandbox URL to clipboard!".into(),
                                            ACCENT_GREEN,
                                        ));
                                        sim.pending_sfx.push(SfxEvent::Select);
                                    }
                                }

                                if ui
                                    .add(action_btn("CHALLENGE BUILDER ->", ACCENT_AMBER, false, 168.0))
                                    .on_hover_text(
                                        "Open Educator Challenge Builder to customize goal prompt, gate budgets & student verification codes!",
                                    )
                                    .clicked()
                                {
                                    sim.sync_builder_from_sandbox();
                                    sim.share_tab = SandboxShareTab::ChallengeBuilder;
                                    sim.pending_sfx.push(SfxEvent::Select);
                                }
                            });

                            ui.add_space(6.0);
                            ui.label(
                                RichText::new(
                                    "PASTE #bp= URL, #challenge= URL, BLUEPRINT JSON, OR OPENQASM 2.0 / 3.0 CODE:",
                                )
                                .strong()
                                .size(10.5)
                                .color(TEXT_MUTED),
                            );
                            egui::ScrollArea::vertical()
                                .id_salt("sb_json_scroll")
                                .max_height(210.0)
                                .auto_shrink([false, true])
                                .show(ui, |ui| {
                                    ui.add(
                                        egui::TextEdit::multiline(&mut sim.sandbox_json_buf)
                                            .code_editor()
                                            .desired_rows(8)
                                            .desired_width(f32::INFINITY),
                                    );
                                });

                            if let Some((msg, col)) = &sim.sandbox_json_msg {
                                ui.label(RichText::new(msg).size(11.5).color(*col));
                            }

                            ui.add_space(8.0);
                            ui.horizontal(|ui| {
                                if ui
                                    .add(action_btn("LOAD URL / JSON / QASM", ACCENT_GREEN, true, 182.0))
                                    .clicked()
                                {
                                    let raw = sim.sandbox_json_buf.clone();
                                    if looks_like_qasm(&raw) {
                                        match sim.import_openqasm_into_sandbox(&raw) {
                                            Ok(()) => {
                                                close_modal = true;
                                            }
                                            Err(e) => {
                                                sim.sandbox_json_msg = Some((e, ACCENT_RED));
                                                sim.pending_sfx.push(SfxEvent::Fail);
                                            }
                                        }
                                    } else {
                                        match SandboxBlueprint::from_share_str(&raw) {
                                            Ok((bp, is_chal)) => {
                                                if sim.load_sandbox_blueprint(bp, is_chal).is_ok() {
                                                    if !is_chal {
                                                        sim.enter_sandbox();
                                                    }
                                                    close_modal = true;
                                                    sim.pending_sfx.push(SfxEvent::Place);
                                                }
                                            }
                                            Err(e) => {
                                                sim.sandbox_json_msg = Some((e, ACCENT_RED));
                                                sim.pending_sfx.push(SfxEvent::Fail);
                                            }
                                        }
                                    }
                                }

                                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                    if ui
                                        .add(action_btn("CLOSE [ESC]", ACCENT_PURPLE, false, 120.0))
                                        .clicked()
                                    {
                                        close_modal = true;
                                    }
                                });
                            });
                        }

                        SandboxShareTab::ChallengeBuilder => {
                            let preview_chal = sim.build_challenge_blueprint();
                            let chal_id = ChipSim::challenge_fingerprint(&preview_chal);
                            let fixed_count = sim.ops.iter().filter(|o| o.fixed).count();
                            let unlocked_count = sim.ops.iter().filter(|o| !o.fixed).count();
                            let haz_count = sim.hazards.len();

                            egui::ScrollArea::vertical()
                                .id_salt("educator_builder_scroll")
                                .max_height(sb_scroll_h)
                                .auto_shrink([false, true])
                                .show(ui, |ui| {
                                    // Section 1: Title, Assignment ID & Student Goal Prompt
                                    egui::Frame::NONE
                                        .fill(Color32::from_rgb(18, 24, 38))
                                        .stroke(Stroke::new(1.0_f32, ACCENT_AMBER))
                                        .corner_radius(CornerRadius::same(7))
                                        .inner_margin(egui::Margin::symmetric(12, 9))
                                        .show(ui, |ui| {
                                            ui.set_width(ui.available_width());
                                            ui.horizontal(|ui| {
                                                ui.label(
                                                    RichText::new("1. ASSIGNMENT TITLE & GOAL PROMPT")
                                                        .strong()
                                                        .size(11.0)
                                                        .color(ACCENT_AMBER),
                                                );
                                                ui.with_layout(
                                                    egui::Layout::right_to_left(egui::Align::Center),
                                                    |ui| {
                                                        ui.label(
                                                            RichText::new(format!("ASSIGNMENT ID: {chal_id}"))
                                                                .monospace()
                                                                .strong()
                                                                .size(11.5)
                                                                .color(ACCENT_CYAN),
                                                        );
                                                    },
                                                );
                                            });
                                            ui.add_space(4.0);
                                            ui.horizontal(|ui| {
                                                ui.label(
                                                    RichText::new("TITLE:")
                                                        .strong()
                                                        .size(10.5)
                                                        .color(TEXT_MUTED),
                                                );
                                                ui.add(
                                                    egui::TextEdit::singleline(&mut sim.sandbox_bp.name)
                                                        .desired_width(280.0),
                                                );
                                                if ui.small_button("AUTO-FILL PROMPT").clicked() {
                                                    sim.autofill_builder_goal();
                                                    sim.pending_sfx.push(SfxEvent::Select);
                                                }
                                            });
                                            ui.add_space(4.0);
                                            ui.add(
                                                egui::TextEdit::multiline(&mut sim.builder_goal)
                                                    .hint_text(
                                                        "Write plain-English instructions for your students (e.g. 'Entangle q[0] and q[1] into |Phi+> while shielding T2* drift')...",
                                                    )
                                                    .desired_rows(2)
                                                    .desired_width(f32::INFINITY),
                                            );
                                        });
                                    ui.add_space(7.0);

                                    // Section 2: Verification Target Mode
                                    egui::Frame::NONE
                                        .fill(Color32::from_rgb(16, 24, 36))
                                        .stroke(Stroke::new(1.0_f32, ACCENT_CYAN))
                                        .corner_radius(CornerRadius::same(7))
                                        .inner_margin(egui::Margin::symmetric(12, 9))
                                        .show(ui, |ui| {
                                            ui.set_width(ui.available_width());
                                            ui.label(
                                                RichText::new(
                                                    "2. GRADING CONDITION (CAPTURED FROM YOUR SANDBOX SOLUTION)",
                                                )
                                                .strong()
                                                .size(11.0)
                                                .color(ACCENT_CYAN),
                                            );
                                            ui.add_space(4.0);
                                            ui.horizontal_wrapped(|ui| {
                                                for (kind, lbl) in [
                                                    (ChallengeTargetKind::FullState, "FULL STATE |psi>"),
                                                    (ChallengeTargetKind::SingleQubit, "SINGLE RAIL q[k]"),
                                                    (ChallengeTargetKind::BasisProb, "MEASUREMENT ODDS"),
                                                    (
                                                        ChallengeTargetKind::ChannelTransfer,
                                                        "|psi> STATE TRANSFER",
                                                    ),
                                                ] {
                                                    let sel = sim.builder_target_kind == kind;
                                                    let b = egui::Button::new(
                                                        RichText::new(lbl)
                                                            .strong()
                                                            .size(10.5)
                                                            .color(if sel { BG_DARK } else { ACCENT_CYAN }),
                                                    )
                                                    .fill(if sel { ACCENT_CYAN } else { PANEL_BG })
                                                    .stroke(Stroke::new(1.0_f32, ACCENT_CYAN))
                                                    .corner_radius(CornerRadius::same(5));
                                                    if ui.add(b).clicked() {
                                                        sim.builder_target_kind = kind;
                                                        sim.autofill_builder_goal();
                                                        sim.pending_sfx.push(SfxEvent::Select);
                                                    }
                                                }
                                            });

                                            if matches!(
                                                sim.builder_target_kind,
                                                ChallengeTargetKind::SingleQubit
                                                    | ChallengeTargetKind::ChannelTransfer
                                            ) {
                                                ui.add_space(4.0);
                                                ui.horizontal_wrapped(|ui| {
                                                    if sim.builder_target_kind
                                                        == ChallengeTargetKind::ChannelTransfer
                                                    {
                                                        ui.label(
                                                            RichText::new("SOURCE |psi> RAIL:")
                                                                .size(10.5)
                                                                .color(TEXT_MUTED),
                                                        );
                                                        for q in 0..sim.num_qubits {
                                                            let sel = sim.builder_src_qubit == q;
                                                            if ui
                                                                .selectable_label(sel, format!("q[{q}]"))
                                                                .clicked()
                                                            {
                                                                sim.builder_src_qubit = q;
                                                                sim.autofill_builder_goal();
                                                            }
                                                        }
                                                        ui.separator();
                                                    }
                                                    ui.label(
                                                        RichText::new("TARGET RAIL:")
                                                            .size(10.5)
                                                            .color(TEXT_MUTED),
                                                    );
                                                    for q in 0..sim.num_qubits {
                                                        let sel = sim.builder_target_qubit == q;
                                                        if ui
                                                            .selectable_label(sel, format!("q[{q}]"))
                                                            .clicked()
                                                        {
                                                            sim.builder_target_qubit = q;
                                                            sim.autofill_builder_goal();
                                                        }
                                                    }
                                                });
                                            }
                                            ui.add_space(3.0);
                                            ui.label(
                                                RichText::new(format!(
                                                    "Locked on Student Chip: {fixed_count} [FIXED] gate(s), {haz_count} hazard(s), {}  |  Tip: Use 'Lock/Unlock Gate' in QPU CRYO tab to pre-wire starter gates!",
                                                    if sim.restricted_topology {
                                                        "Restricted Couplers"
                                                    } else {
                                                        "All-to-All"
                                                    }
                                                ))
                                                .size(11.0)
                                                .color(TEXT_MUTED),
                                            );
                                        });
                                    ui.add_space(7.0);

                                    // Section 3: Per-Gate Student Inventory Budgets & 3-Star Par
                                    egui::Frame::NONE
                                        .fill(Color32::from_rgb(18, 22, 36))
                                        .stroke(Stroke::new(1.0_f32, ACCENT_PURPLE))
                                        .corner_radius(CornerRadius::same(7))
                                        .inner_margin(egui::Margin::symmetric(12, 9))
                                        .show(ui, |ui| {
                                            ui.set_width(ui.available_width());
                                            ui.horizontal_wrapped(|ui| {
                                                ui.label(
                                                    RichText::new("3. STUDENT GATE INVENTORY & 3-STAR PAR")
                                                        .strong()
                                                        .size(11.0)
                                                        .color(ACCENT_PURPLE),
                                                );
                                                if ui
                                                    .small_button(format!(
                                                        "SYNC FROM SOLUTION ({unlocked_count} gates)"
                                                    ))
                                                    .clicked()
                                                {
                                                    sim.sync_builder_from_sandbox();
                                                    sim.pending_sfx.push(SfxEvent::Select);
                                                }
                                                ui.separator();
                                                ui.label(
                                                    RichText::new("3-STAR PAR:")
                                                        .strong()
                                                        .size(10.5)
                                                        .color(ACCENT_AMBER),
                                                );
                                                if ui.small_button("-").clicked() && sim.builder_par > 1 {
                                                    sim.builder_par -= 1;
                                                }
                                                ui.label(
                                                    RichText::new(format!("{}", sim.builder_par))
                                                        .monospace()
                                                        .strong()
                                                        .size(12.0)
                                                        .color(ACCENT_AMBER),
                                                );
                                                if ui.small_button("+").clicked() && sim.builder_par < 64 {
                                                    sim.builder_par += 1;
                                                }
                                            });
                                            ui.add_space(5.0);

                                            let active_keys: Vec<Placeable> = sim
                                                .builder_inventory
                                                .iter()
                                                .filter(|&(_, &c)| c > 0)
                                                .map(|(&k, _)| k)
                                                .collect();
                                            if active_keys.is_empty() {
                                                ui.label(
                                                    RichText::new(
                                                        "Inventory is empty — click 'SYNC FROM SOLUTION' or tap gates below to grant student inventory!",
                                                    )
                                                    .size(11.5)
                                                    .color(ACCENT_RED),
                                                );
                                            } else {
                                                ui.horizontal_wrapped(|ui| {
                                                    for g in active_keys {
                                                        let cnt = sim
                                                            .builder_inventory
                                                            .get(&g)
                                                            .copied()
                                                            .unwrap_or(0);
                                                        egui::Frame::NONE
                                                            .fill(PANEL_BG)
                                                            .stroke(Stroke::new(1.0_f32, g.color()))
                                                            .corner_radius(CornerRadius::same(5))
                                                            .inner_margin(egui::Margin::symmetric(6, 3))
                                                            .show(ui, |ui| {
                                                                ui.horizontal(|ui| {
                                                                    ui.spacing_mut().item_spacing.x = 4.0;
                                                                    ui.label(
                                                                        RichText::new(format!(
                                                                            "{} x{cnt}",
                                                                            g.badge()
                                                                        ))
                                                                        .monospace()
                                                                        .strong()
                                                                        .size(11.0)
                                                                        .color(g.color()),
                                                                    );
                                                                    if ui.small_button("-").clicked() {
                                                                        if cnt <= 1 {
                                                                            sim.builder_inventory.remove(&g);
                                                                        } else {
                                                                            sim.builder_inventory
                                                                                .insert(g, cnt - 1);
                                                                        }
                                                                    }
                                                                    if ui.small_button("+").clicked() {
                                                                        sim.builder_inventory
                                                                            .insert(g, (cnt + 1).min(32));
                                                                    }
                                                                });
                                                            });
                                                    }
                                                });
                                            }

                                            ui.add_space(4.0);
                                            ui.horizontal_wrapped(|ui| {
                                                ui.spacing_mut().item_spacing = Vec2::new(3.5, 3.0);
                                                ui.label(
                                                    RichText::new("ADD GATE:")
                                                        .strong()
                                                        .size(10.0)
                                                        .color(TEXT_MUTED),
                                                );
                                                for g in Placeable::ALL {
                                                    let b = egui::Button::new(
                                                        RichText::new(format!("+{}", g.badge()))
                                                            .monospace()
                                                            .size(9.5)
                                                            .color(g.color()),
                                                    )
                                                    .fill(Color32::from_rgb(16, 22, 34))
                                                    .stroke(Stroke::new(1.0_f32, GRID_LINE))
                                                    .corner_radius(CornerRadius::same(4));
                                                    if ui.add(b).on_hover_text(g.name()).clicked() {
                                                        let e = sim.builder_inventory.entry(g).or_insert(0);
                                                        *e = (*e + 1).min(32);
                                                        sim.pending_sfx.push(SfxEvent::Select);
                                                    }
                                                }
                                            });
                                        });
                                    ui.add_space(7.0);

                                    // Section 4: Verify Student Completion Receipt
                                    egui::Frame::NONE
                                        .fill(Color32::from_rgb(14, 26, 28))
                                        .stroke(Stroke::new(1.0_f32, ACCENT_GREEN))
                                        .corner_radius(CornerRadius::same(7))
                                        .inner_margin(egui::Margin::symmetric(12, 8))
                                        .show(ui, |ui| {
                                            ui.set_width(ui.available_width());
                                            ui.label(
                                                RichText::new(format!(
                                                    "4. VERIFY STUDENT COMPLETION RECEIPT (FOR ASSIGNMENT ID {chal_id})"
                                                ))
                                                .strong()
                                                .size(11.0)
                                                .color(ACCENT_GREEN),
                                            );
                                            ui.add_space(3.0);
                                            ui.horizontal(|ui| {
                                                let vw = (ui.available_width() - 96.0).max(160.0);
                                                ui.add(
                                                    egui::TextEdit::singleline(&mut sim.verify_student_input)
                                                        .hint_text(
                                                            "Paste student receipt or 'Ada Lovelace | QCC-XXXX-3S-XXXXXX'...",
                                                        )
                                                        .desired_width(vw),
                                                );
                                                if ui
                                                    .add(action_btn("VERIFY", ACCENT_GREEN, false, 84.0))
                                                    .clicked()
                                                {
                                                    sim.verify_student_challenge_receipt(&preview_chal);
                                                }
                                            });
                                            if let Some((vmsg, vcol)) = &sim.verify_student_result {
                                                ui.add_space(3.0);
                                                ui.label(RichText::new(vmsg).strong().size(11.5).color(*vcol));
                                            }
                                        });
                                });

                            if let Some((msg, col)) = &sim.sandbox_json_msg {
                                ui.add_space(4.0);
                                ui.label(RichText::new(msg).size(11.5).color(*col));
                            }

                            ui.add_space(8.0);
                            ui.horizontal_wrapped(|ui| {
                                if ui
                                    .add(action_btn(
                                        "COPY #challenge= STUDENT LINK",
                                        ACCENT_AMBER,
                                        true,
                                        218.0,
                                    ))
                                    .clicked()
                                {
                                    let chal = sim.build_challenge_blueprint();
                                    if chal.challenge_inventory.as_ref().is_none_or(|m| m.is_empty()) {
                                        sim.sandbox_json_msg = Some((
                                            "Add at least 1 gate to the Student Gate Inventory before exporting!"
                                                .into(),
                                            ACCENT_RED,
                                        ));
                                        sim.pending_sfx.push(SfxEvent::Fail);
                                    } else if let Ok(frag) = chal.to_share_fragment(true) {
                                        let url = format!("{PLAY_PAGE_URL}{frag}");
                                        ctx.copy_text(url.clone());
                                        sim.sandbox_json_buf = url;
                                        sim.sandbox_json_msg = Some((
                                            format!(
                                                "Copied #challenge= link [Assignment ID: {}] to clipboard!",
                                                ChipSim::challenge_fingerprint(&chal)
                                            ),
                                            ACCENT_GREEN,
                                        ));
                                        sim.pending_sfx.push(SfxEvent::Success);
                                    }
                                }

                                if ui
                                    .add(action_btn("TEST AS STUDENT", ACCENT_CYAN, false, 146.0))
                                    .on_hover_text(
                                        "Try solving your custom challenge right now as a student (your Sandbox solution remains saved!)",
                                    )
                                    .clicked()
                                {
                                    let chal = sim.build_challenge_blueprint();
                                    if chal.challenge_inventory.as_ref().is_none_or(|m| m.is_empty()) {
                                        sim.sandbox_json_msg = Some((
                                            "Add at least 1 gate to the Student Gate Inventory before testing!"
                                                .into(),
                                            ACCENT_RED,
                                        ));
                                        sim.pending_sfx.push(SfxEvent::Fail);
                                    } else if sim.load_sandbox_blueprint(chal, true).is_ok() {
                                        close_modal = true;
                                        sim.pending_sfx.push(SfxEvent::Place);
                                    }
                                }

                                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                    if ui
                                        .add(action_btn("CLOSE [ESC]", ACCENT_PURPLE, false, 118.0))
                                        .clicked()
                                    {
                                        close_modal = true;
                                    }
                                });
                            });
                        }
                    }
                });
        }

        // 6B. Student Challenge Briefing & Tamper-Evident Completion Receipt [H]
        Overlay::ChallengeInfo => {
            let w = 660.0_f32.min(screen.width() - 32.0);
            let solved = sim.sim_state == SimState::Success;
            let border = if solved { ACCENT_GREEN } else { ACCENT_AMBER };
            let chal_id = sim
                .active_challenge_bp
                .as_ref()
                .map(ChipSim::challenge_fingerprint)
                .unwrap_or_else(|| "----".to_string());

            egui::Window::new("CHALLENGE BRIEFING")
                .order(Order::Foreground)
                .collapsible(false)
                .resizable(false)
                .title_bar(false)
                .min_width(w)
                .max_width(w)
                .anchor(egui::Align2::CENTER_CENTER, Vec2::ZERO)
                .frame(modal_frame(border))
                .show(ctx, |ui| {
                    ui.horizontal(|ui| {
                        ui.image((emblem_tex.id(), Vec2::splat(34.0)));
                        ui.vertical(|ui| {
                            ui.label(
                                RichText::new(format!("EDUCATOR QUANTUM CHALLENGE  |  ID: {chal_id}"))
                                    .monospace()
                                    .strong()
                                    .size(11.0)
                                    .color(ACCENT_AMBER),
                            );
                            ui.label(
                                RichText::new(&sim.challenge_title)
                                    .strong()
                                    .size(18.0)
                                    .color(TEXT_WHITE),
                            );
                        });
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::TOP), |ui| {
                            if close_x_btn(ui) {
                                close_modal = true;
                            }
                        });
                    });
                    ui.add_space(10.0);

                    egui::Frame::NONE
                        .fill(Color32::from_rgb(14, 28, 40))
                        .stroke(Stroke::new(1.0_f32, ACCENT_CYAN))
                        .corner_radius(CornerRadius::same(7))
                        .inner_margin(egui::Margin::symmetric(12, 10))
                        .show(ui, |ui| {
                            ui.set_width(ui.available_width());
                            ui.label(
                                RichText::new("INSTRUCTOR GOAL PROMPT")
                                    .strong()
                                    .size(10.5)
                                    .color(ACCENT_CYAN),
                            );
                            ui.add_space(3.0);
                            ui.label(RichText::new(&sim.challenge_goal).size(13.5).color(TEXT_WHITE));
                            ui.add_space(4.0);
                            ui.label(
                                RichText::new(format!(
                                    "3-Star Optimal Gate Par: <= {} gate(s)  |  Target: {}",
                                    sim.challenge_par,
                                    sim.active_target().short_badge()
                                ))
                                .monospace()
                                .size(11.0)
                                .color(ACCENT_AMBER),
                            );
                        });

                    ui.add_space(10.0);
                    if solved {
                        let stars = sim.compute_current_stars();
                        egui::Frame::NONE
                            .fill(Color32::from_rgb(16, 36, 28))
                            .stroke(Stroke::new(1.5_f32, ACCENT_GREEN))
                            .corner_radius(CornerRadius::same(8))
                            .inner_margin(egui::Margin::symmetric(14, 10))
                            .show(ui, |ui| {
                                ui.set_width(ui.available_width());
                                ui.horizontal(|ui| {
                                    let (s_rect, _) =
                                        ui.allocate_exact_size(Vec2::new(52.0, 18.0), egui::Sense::hover());
                                    draw_star_trio(
                                        ui.painter(),
                                        Pos2::new(s_rect.left() + 2.0, s_rect.center().y),
                                        6.0,
                                        stars,
                                    );
                                    ui.label(
                                        RichText::new(format!(
                                            "CHALLENGE SOLVED! ({stars}/3 STARS, {} GATE(S) USED)",
                                            sim.user_placed_count()
                                        ))
                                        .strong()
                                        .size(13.5)
                                        .color(ACCENT_GREEN),
                                    );
                                });
                                ui.add_space(6.0);
                                ui.horizontal(|ui| {
                                    ui.label(
                                        RichText::new("STUDENT NAME:")
                                            .strong()
                                            .size(11.0)
                                            .color(TEXT_MUTED),
                                    );
                                    ui.add(
                                        egui::TextEdit::singleline(&mut sim.cert_student_name)
                                            .hint_text("Enter your name before copying verification code...")
                                            .desired_width(270.0),
                                    );
                                });
                                if let Some(code) = sim.active_challenge_verification_code() {
                                    ui.add_space(6.0);
                                    ui.horizontal_wrapped(|ui| {
                                        ui.label(
                                            RichText::new(format!("VERIFICATION CODE:  {code}"))
                                                .monospace()
                                                .strong()
                                                .size(13.0)
                                                .color(ACCENT_AMBER),
                                        );
                                        if ui
                                            .add(action_btn(
                                                "COPY VERIFICATION RECEIPT",
                                                ACCENT_GREEN,
                                                true,
                                                206.0,
                                            ))
                                            .clicked()
                                        {
                                            if let Some(receipt) = sim.active_challenge_receipt() {
                                                ctx.copy_text(receipt);
                                                sim.status_msg = format!(
                                                    "Copied Student Verification Receipt ({code}) to clipboard!"
                                                );
                                                sim.status_color = ACCENT_GREEN;
                                                sim.pending_sfx.push(SfxEvent::ThreeStar);
                                            }
                                        }
                                    });
                                }
                            });
                    } else {
                        ui.label(
                            RichText::new(
                                "Place gates from your assigned right-hand inventory and press RUN PULSE [SPACE] to earn your verification code!",
                            )
                            .size(12.5)
                            .color(TEXT_MUTED),
                        );
                    }

                    ui.add_space(12.0);
                    ui.horizontal_wrapped(|ui| {
                        if ui
                            .add(action_btn("RESET CHALLENGE [R]", ACCENT_RED, false, 155.0))
                            .clicked()
                        {
                            sim.reset_challenge();
                            close_modal = true;
                            sim.pending_sfx.push(SfxEvent::Select);
                        }
                        if ui
                            .add(action_btn("BACK TO SANDBOX [S]", ACCENT_PURPLE, false, 158.0))
                            .on_hover_text("Exit challenge mode and return to Free-Build Sandbox")
                            .clicked()
                        {
                            sim.enter_sandbox();
                            close_modal = true;
                            sim.pending_sfx.push(SfxEvent::Select);
                        }
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            if ui
                                .add(action_btn("CONTINUE [ENTER]", border, true, 146.0))
                                .clicked()
                            {
                                close_modal = true;
                            }
                        });
                    });
                });
        }

        // 7. 25-Lab Quantum Lab Report & Completion Certificate [G]
        Overlay::LabReport => {
            let w = 740.0_f32.min(screen.width() - 32.0);
            let rep_scroll_h = (screen.height() - 270.0).clamp(260.0, 440.0);
            egui::Window::new("LAB REPORT")
                .order(Order::Foreground)
                .collapsible(false)
                .resizable(false)
                .title_bar(false)
                .min_width(w)
                .max_width(w)
                .anchor(egui::Align2::CENTER_CENTER, Vec2::ZERO)
                .frame(modal_frame(ACCENT_AMBER))
                .show(ctx, |ui| {
                    ui.horizontal(|ui| {
                        ui.label(
                            RichText::new(format!(
                                "QUANTUM COMPUTING LAB REPORT — {} / {} COMPLETED  |  {} / {} STARS",
                                sim.completed_levels.len(),
                                sim.levels.len(),
                                sim.total_stars(),
                                sim.levels.len() * 3
                            ))
                            .strong()
                            .size(15.5)
                            .color(ACCENT_AMBER),
                        );
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            if close_x_btn(ui) {
                                close_modal = true;
                            }
                        });
                    });
                    ui.add_space(6.0);

                    ui.horizontal(|ui| {
                        ui.label(RichText::new("RESEARCHER NAME:").strong().size(11.0).color(TEXT_MUTED));
                        ui.add(
                            egui::TextEdit::singleline(&mut sim.cert_student_name)
                                .hint_text("Optional name for Lab Report & Certificate...")
                                .desired_width(260.0),
                        );
                    });

                    if sim.completed_levels.len() == sim.levels.len() {
                        ui.add_space(6.0);
                        egui::Frame::NONE
                            .fill(Color32::from_rgb(20, 36, 28))
                            .stroke(Stroke::new(1.5_f32, ACCENT_GREEN))
                            .corner_radius(CornerRadius::same(8))
                            .inner_margin(egui::Margin::symmetric(14, 10))
                            .show(ui, |ui| {
                                ui.set_width(ui.available_width());
                                ui.horizontal(|ui| {
                                    ui.vertical(|ui| {
                                        ui.label(
                                            RichText::new(format!(
                                                "CERTIFIED QUANTUM COMPUTING ARCHITECT — ALL {} LABS VERIFIED!",
                                                sim.levels.len()
                                            ))
                                            .strong()
                                            .size(13.0)
                                            .color(ACCENT_GREEN),
                                        );
                                        ui.label(
                                            RichText::new(format!(
                                                "Verification Hash: {}  |  Stars: {}/{}",
                                                sim.certificate_verification_code(),
                                                sim.total_stars(),
                                                sim.levels.len() * 3
                                            ))
                                            .monospace()
                                            .size(11.5)
                                            .color(ACCENT_AMBER),
                                        );
                                    });
                                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                        if ui
                                            .add(action_btn("SAVE / PRINT CERTIFICATE", ACCENT_AMBER, true, 190.0))
                                            .clicked()
                                        {
                                            let html = sim.generate_completion_certificate_html();
                                            let msg = save_or_open_certificate_html(
                                                "QC-Bench-Certificate.html",
                                                &html,
                                            );
                                            sim.status_msg = msg;
                                            sim.status_color = ACCENT_GREEN;
                                            sim.pending_sfx.push(SfxEvent::ThreeStar);
                                        }
                                    });
                                });
                            });
                    }

                    ui.add_space(8.0);
                    egui::ScrollArea::vertical()
                        .id_salt("lab_report_scroll")
                        .min_scrolled_height(rep_scroll_h)
                        .max_height(rep_scroll_h)
                        .auto_shrink([false, false])
                        .show(ui, |ui| {
                            for idx in 0..sim.levels.len() {
                                let stars = sim.level_stars.get(&idx).copied().unwrap_or(0);
                                let done = sim.completed_levels.contains(&idx);
                                ui.horizontal(|ui| {
                                    let (s_rect, _) =
                                        ui.allocate_exact_size(Vec2::new(48.0, 18.0), egui::Sense::hover());
                                    draw_star_trio(
                                        ui.painter(),
                                        Pos2::new(s_rect.left() + 2.0, s_rect.center().y),
                                        5.5,
                                        stars,
                                    );
                                    ui.label(
                                        RichText::new(sim.levels[idx].title)
                                            .size(12.5)
                                            .color(if done { TEXT_WHITE } else { TEXT_MUTED }),
                                    );
                                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                        if ui.small_button("OPEN").clicked() {
                                            jump_to_level = Some(idx);
                                            close_modal = true;
                                        }
                                        if let Some(yt) = videos.id_for_level(idx) {
                                            let v_btn = egui::Button::new(
                                                RichText::new("> VIDEO").size(10.5).color(ACCENT_RED),
                                            )
                                            .fill(Color32::from_rgb(40, 18, 26))
                                            .stroke(Stroke::new(1.0_f32, ACCENT_RED))
                                            .corner_radius(CornerRadius::same(4));
                                            if ui.add(v_btn).clicked() {
                                                open_lab_video(sim.levels[idx].title, yt);
                                                sim.pending_sfx.push(SfxEvent::Select);
                                            }
                                        }
                                        ui.label(
                                            RichText::new(format!("Par {}", sim.levels[idx].par_gates))
                                                .monospace()
                                                .size(11.0)
                                                .color(TEXT_MUTED),
                                        );
                                    });
                                });
                                ui.separator();
                            }
                        });

                    ui.add_space(8.0);
                    ui.horizontal(|ui| {
                        if ui
                            .add(action_btn("COPY MARKDOWN REPORT", ACCENT_GREEN, true, 180.0))
                            .clicked()
                        {
                            ctx.copy_text(sim.generate_lab_report_markdown());
                            sim.status_msg = format!(
                                "Copied {}-Lab Markdown Lab Report to clipboard!",
                                sim.levels.len()
                            );
                            sim.status_color = ACCENT_GREEN;
                            sim.pending_sfx.push(SfxEvent::Select);
                        }

                        if !sim.confirm_reset_progress {
                            if ui
                                .add(action_btn("RESET PROGRESS", ACCENT_RED, false, 130.0))
                                .clicked()
                            {
                                sim.confirm_reset_progress = true;
                            }
                        } else if ui
                            .add(action_btn("CONFIRM RESET ALL?", ACCENT_RED, true, 155.0))
                            .clicked()
                        {
                            sim.completed_levels.clear();
                            sim.level_stars.clear();
                            sim.confirm_reset_progress = false;
                            sim.pending_sfx.push(SfxEvent::Remove);
                        }

                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            if ui.add(action_btn("CLOSE [ESC]", ACCENT_AMBER, false, 120.0)).clicked() {
                                close_modal = true;
                            }
                        });
                    });
                });
        }

        // 8. Native Desktop Self-Update Modal
        #[cfg(not(target_arch = "wasm32"))]
        Overlay::Update => {
            let snap = updater.snapshot();
            let w = 650.0_f32.min(screen.width() - 32.0);
            let notes_max_h = (screen.height() - 280.0).clamp(180.0, 320.0);
            egui::Window::new("SOFTWARE UPDATE")
                .order(Order::Foreground)
                .collapsible(false)
                .resizable(false)
                .title_bar(false)
                .min_width(w)
                .max_width(w)
                .anchor(egui::Align2::CENTER_CENTER, Vec2::ZERO)
                .frame(modal_frame(ACCENT_AMBER))
                .show(ctx, |ui| {
                    let mut style = (*ui.ctx().style()).clone();
                    style.spacing.scroll = egui::style::ScrollStyle::solid();
                    ui.set_style(style);

                    ui.horizontal(|ui| {
                        ui.label(
                            RichText::new("QC BENCH — DESKTOP SOFTWARE UPDATE")
                                .strong()
                                .size(16.5)
                                .color(ACCENT_AMBER),
                        );
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            if !snap.state.is_busy() && close_x_btn(ui) {
                                close_modal = true;
                            }
                        });
                    });
                    ui.add_space(8.0);
                    ui.label(RichText::new(&snap.status_text).size(13.0).color(TEXT_WHITE));

                    if snap.state == UpdateState::Downloading || snap.state == UpdateState::Verifying {
                        ui.add_space(6.0);
                        ui.add(egui::ProgressBar::new(snap.progress).show_percentage());
                    }

                    if let Some(info) = &snap.release_info {
                        ui.add_space(8.0);
                        ui.label(
                            RichText::new(format!("RELEASE NOTES — v{}", info.version))
                                .strong()
                                .size(11.0)
                                .color(ACCENT_CYAN),
                        );
                        ui.add_space(4.0);
                        egui::Frame::NONE
                            .fill(Color32::from_rgb(11, 16, 26))
                            .stroke(Stroke::new(1.0_f32, GRID_LINE))
                            .corner_radius(CornerRadius::same(7))
                            .inner_margin(egui::Margin::symmetric(12, 10))
                            .show(ui, |ui| {
                                ui.set_width(ui.available_width());
                                egui::ScrollArea::vertical()
                                    .id_salt("update_notes_scroll")
                                    .max_height(notes_max_h)
                                    .auto_shrink([false, true])
                                    .show(ui, |ui| {
                                        render_markdown_notes(ui, &info.notes);
                                    });
                            });
                    }

                    ui.add_space(10.0);
                    ui.horizontal(|ui| {
                        if snap.state == UpdateState::Available && snap.can_self_install {
                            if ui
                                .add(action_btn("INSTALL & RELAUNCH", ACCENT_GREEN, true, 165.0))
                                .clicked()
                            {
                                updater.start_install();
                            }
                        }
                        if snap.state == UpdateState::Downloading {
                            if ui.add(action_btn("CANCEL", ACCENT_RED, false, 100.0)).clicked() {
                                updater.cancel_download();
                            }
                        }
                        if ui
                            .add(action_btn("GITHUB RELEASES", ACCENT_CYAN, false, 145.0))
                            .clicked()
                        {
                            updater.open_release_page();
                        }
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            if !snap.state.is_busy()
                                && ui.add(action_btn("CLOSE", TEXT_MUTED, false, 95.0)).clicked()
                            {
                                close_modal = true;
                            }
                        });
                    });
                });
        }
    }

    if backdrop_resp.clicked() {
        let busy = {
            #[cfg(not(target_arch = "wasm32"))]
            {
                *overlay == Overlay::Update && updater.snapshot().state.is_busy()
            }
            #[cfg(target_arch = "wasm32")]
            {
                false
            }
        };
        if !busy {
            close_modal = true;
        }
    }

    if close_modal {
        *overlay = Overlay::None;
        sim.confirm_reset_progress = false;
        sim.pending_sfx.push(SfxEvent::Select);
    }

    jump_to_level
}

fn modal_frame(border_col: Color32) -> egui::Frame {
    egui::Frame::NONE
        .fill(Color32::from_rgb(15, 21, 33))
        .stroke(Stroke::new(2.0_f32, border_col))
        .corner_radius(CornerRadius::same(10))
        .inner_margin(egui::Margin::same(18))
}

fn close_x_btn(ui: &mut egui::Ui) -> bool {
    ui.add(
        egui::Button::new(RichText::new("X").strong().size(12.0).color(TEXT_MUTED))
            .fill(Color32::from_rgb(24, 32, 46))
            .stroke(Stroke::new(1.0_f32, GRID_LINE))
            .corner_radius(CornerRadius::same(5))
            .min_size(Vec2::splat(26.0)),
    )
    .clicked()
}

fn action_btn(label: &str, color: Color32, filled: bool, min_w: f32) -> egui::Button<'static> {
    let fg = if filled { BG_DARK } else { color };
    let bg = if filled {
        color
    } else {
        Color32::from_rgb(20, 28, 42)
    };
    egui::Button::new(RichText::new(label.to_string()).strong().size(11.5).color(fg))
        .fill(bg)
        .stroke(Stroke::new(1.2_f32, color))
        .corner_radius(CornerRadius::same(6))
        .min_size(Vec2::new(min_w, 30.0))
}

fn help_section(ui: &mut egui::Ui, heading: &str, bullets: &[&str]) {
    ui.label(RichText::new(heading).strong().size(12.0).color(ACCENT_AMBER));
    ui.add_space(3.0);
    for &b in bullets {
        ui.label(RichText::new(format!("  * {b}")).size(12.0).color(TEXT_WHITE));
    }
    ui.add_space(8.0);
}

fn primer_card(ui: &mut egui::Ui, heading: &str, accent: Color32, rows: &[(&str, &str)]) {
    egui::Frame::NONE
        .fill(Color32::from_rgb(13, 19, 30))
        .stroke(Stroke::new(1.0_f32, accent))
        .corner_radius(CornerRadius::same(7))
        .inner_margin(egui::Margin::symmetric(12, 9))
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.label(RichText::new(heading).strong().size(11.5).color(accent));
            ui.add_space(4.0);
            for &(term, plain) in rows {
                ui.horizontal_wrapped(|ui| {
                    ui.label(
                        RichText::new(term)
                            .monospace()
                            .strong()
                            .size(12.0)
                            .color(ACCENT_AMBER),
                    );
                    ui.label(RichText::new(plain).size(12.2).color(TEXT_WHITE));
                });
                ui.add_space(2.5);
            }
        });
    ui.add_space(7.0);
}

/// Replaces unsupported default-font Unicode glyphs with crisp ASCII equivalents.
fn sanitize_release_glyphs(s: &str) -> String {
    s.replace('→', "->")
        .replace('←', "<-")
        .replace('↔', "<->")
        .replace('↶', "Undo")
        .replace('↷', "Redo")
        .replace('✓', "OK")
        .replace('★', "*")
        .replace('†', "+")
        .replace('⟨', "<")
        .replace('⟩', ">")
        .replace('↑', "^")
        .replace('↓', "v")
}

/// Converts simple inline LaTeX math `$H_2$`, `$T_2^*$`, `$\Phi^+$` into clean ASCII code text.
fn clean_inline_math(math: &str) -> String {
    let mut out = String::with_capacity(math.len());
    let s = math
        .replace("\\psi", "psi")
        .replace("\\Psi", "Psi")
        .replace("\\phi", "phi")
        .replace("\\Phi", "Phi")
        .replace("\\theta", "theta")
        .replace("\\approx", "~")
        .replace("\\times", "x")
        .replace("\\sqrt", "sqrt");
    let chars: Vec<char> = s.chars().collect();
    let mut i = 0;
    while i < chars.len() {
        match chars[i] {
            '_' => {
                // Drop subscript underscore before digits/braces (`H_2` -> `H2`, `T_{1}` -> `T1`)
                if i + 1 < chars.len() && (chars[i + 1].is_ascii_alphanumeric() || chars[i + 1] == '{') {
                    i += 1;
                    continue;
                }
                out.push('_');
            }
            '^' => {
                // Keep `*` or `+` superscripts directly (`T_2^*` -> `T2*`), keep `^` for numeric powers
                if i + 1 < chars.len() && matches!(chars[i + 1], '*' | '+') {
                    i += 1;
                    continue;
                }
                out.push('^');
            }
            '{' | '}' | '\\' => {}
            c => out.push(c),
        }
        i += 1;
    }
    out
}

fn append_inline_markdown(
    job: &mut egui::text::LayoutJob,
    text: &str,
    base_size: f32,
    base_col: Color32,
    bold: bool,
    italic: bool,
) {
    let text_fmt = egui::TextFormat {
        font_id: egui::FontId::proportional(if bold { base_size + 0.4 } else { base_size }),
        color: if bold { TEXT_WHITE } else { base_col },
        italics: italic,
        ..Default::default()
    };
    let code_fmt = egui::TextFormat {
        font_id: egui::FontId::monospace((base_size - 0.7).max(10.0)),
        color: ACCENT_AMBER,
        background: Color32::from_rgb(24, 34, 48),
        ..Default::default()
    };
    let math_fmt = egui::TextFormat {
        font_id: egui::FontId::monospace((base_size - 0.5).max(10.0)),
        color: ACCENT_TEAL,
        ..Default::default()
    };
    let link_fmt = egui::TextFormat {
        font_id: egui::FontId::proportional(base_size),
        color: ACCENT_CYAN,
        underline: Stroke::new(1.0_f32, ACCENT_CYAN),
        ..Default::default()
    };

    let bytes = text.as_bytes();
    let mut i = 0;
    let mut plain_start = 0;
    let flush_plain = |job: &mut egui::text::LayoutJob, start: usize, end: usize| {
        if end > start {
            job.append(&text[start..end], 0.0, text_fmt.clone());
        }
    };

    while i < bytes.len() {
        // Bold: `**...**` (recursively parses nested `` `code` ``, `$math$`, and `[link](url)`!)
        if !bold && bytes[i..].starts_with(b"**") {
            if let Some(rel_end) = text[i + 2..].find("**") {
                if rel_end > 0 {
                    flush_plain(job, plain_start, i);
                    append_inline_markdown(
                        job,
                        &text[i + 2..i + 2 + rel_end],
                        base_size,
                        TEXT_WHITE,
                        true,
                        italic,
                    );
                    i += 2 + rel_end + 2;
                    plain_start = i;
                    continue;
                }
            }
        }
        // Inline code: `` `...` ``
        if bytes[i] == b'`' {
            if let Some(rel_end) = text[i + 1..].find('`') {
                flush_plain(job, plain_start, i);
                job.append(&text[i + 1..i + 1 + rel_end], 0.0, code_fmt.clone());
                i += 1 + rel_end + 1;
                plain_start = i;
                continue;
            }
        }
        // Inline LaTeX math: `$...$` (non-empty, no leading/trailing space)
        if bytes[i] == b'$' && !bytes[i..].starts_with(b"$$") {
            if let Some(rel_end) = text[i + 1..].find('$') {
                let inner = &text[i + 1..i + 1 + rel_end];
                if !inner.is_empty() && !inner.starts_with(' ') && !inner.ends_with(' ') {
                    flush_plain(job, plain_start, i);
                    job.append(&clean_inline_math(inner), 0.0, math_fmt.clone());
                    i += 1 + rel_end + 1;
                    plain_start = i;
                    continue;
                }
            }
        }
        // Markdown link: `[label](url)`
        if bytes[i] == b'[' {
            if let Some(close_br) = text[i + 1..].find("](") {
                let after_mid = i + 1 + close_br + 2;
                if let Some(close_par) = text[after_mid..].find(')') {
                    flush_plain(job, plain_start, i);
                    let label = &text[i + 1..i + 1 + close_br];
                    job.append(label, 0.0, link_fmt.clone());
                    i = after_mid + close_par + 1;
                    plain_start = i;
                    continue;
                }
            }
        }
        // Bare URL: `https://...`
        if text[i..].starts_with("https://") || text[i..].starts_with("http://") {
            let end = text[i..]
                .find(|c: char| c.is_whitespace() || c == ')' || c == ']')
                .map(|r| i + r)
                .unwrap_or(text.len());
            flush_plain(job, plain_start, i);
            job.append(&text[i..end], 0.0, link_fmt.clone());
            i = end;
            plain_start = i;
            continue;
        }
        // Italic: `*text*` (single `*`, not `**`)
        if !italic && bytes[i] == b'*' && !bytes[i..].starts_with(b"**") {
            if let Some(rel_end) = text[i + 1..].find('*') {
                if rel_end > 0 && !text[i + 1..i + 1 + rel_end].starts_with(' ') {
                    flush_plain(job, plain_start, i);
                    append_inline_markdown(
                        job,
                        &text[i + 1..i + 1 + rel_end],
                        base_size,
                        Color32::from_rgb(184, 200, 224),
                        bold,
                        true,
                    );
                    i += 1 + rel_end + 1;
                    plain_start = i;
                    continue;
                }
            }
        }
        let ch_len = text[i..].chars().next().map(|c| c.len_utf8()).unwrap_or(1);
        i += ch_len;
    }
    flush_plain(job, plain_start, text.len());
}

#[cfg_attr(target_arch = "wasm32", allow(dead_code))]
fn render_markdown_notes(ui: &mut egui::Ui, markdown: &str) {
    let clean = sanitize_release_glyphs(markdown);
    let mut first_block = true;
    let mut in_code_fence = false;
    let mut code_buf = String::new();

    for raw_line in clean.lines() {
        let trimmed_start = raw_line.trim_start();
        if trimmed_start.starts_with("```") {
            if in_code_fence {
                if !code_buf.trim().is_empty() {
                    egui::Frame::NONE
                        .fill(Color32::from_rgb(16, 22, 34))
                        .stroke(Stroke::new(1.0_f32, GRID_LINE))
                        .corner_radius(CornerRadius::same(5))
                        .inner_margin(egui::Margin::symmetric(10, 6))
                        .show(ui, |ui| {
                            ui.set_width(ui.available_width());
                            ui.add(
                                egui::Label::new(
                                    RichText::new(code_buf.trim_end())
                                        .monospace()
                                        .size(11.5)
                                        .color(ACCENT_AMBER),
                                )
                                .wrap(),
                            );
                        });
                    ui.add_space(4.0);
                }
                code_buf.clear();
                in_code_fence = false;
            } else {
                in_code_fence = true;
                code_buf.clear();
            }
            continue;
        }
        if in_code_fence {
            code_buf.push_str(raw_line);
            code_buf.push('\n');
            continue;
        }

        let leading_spaces = raw_line.len().saturating_sub(trimmed_start.len());
        let line = trimmed_start.trim_end();
        if line.is_empty() {
            ui.add_space(4.0);
            continue;
        }

        if let Some(h) = line.strip_prefix("### ") {
            if !first_block {
                ui.add_space(6.0);
            }
            let mut job = egui::text::LayoutJob::default();
            append_inline_markdown(&mut job, h.trim(), 13.2, ACCENT_CYAN, false, false);
            // Boost plain heading spans to ACCENT_CYAN strong look
            for sec in &mut job.sections {
                if sec.format.color == TEXT_WHITE || sec.format.color == ACCENT_CYAN {
                    sec.format.color = ACCENT_CYAN;
                }
            }
            ui.add(egui::Label::new(job).wrap());
            ui.add_space(2.5);
        } else if let Some(h) = line.strip_prefix("## ") {
            if !first_block {
                ui.add_space(7.0);
            }
            let mut job = egui::text::LayoutJob::default();
            append_inline_markdown(&mut job, h.trim(), 14.5, ACCENT_AMBER, true, false);
            ui.add(egui::Label::new(job).wrap());
            ui.add_space(3.0);
        } else if let Some(h) = line.strip_prefix("# ") {
            if !first_block {
                ui.add_space(8.0);
            }
            let mut job = egui::text::LayoutJob::default();
            append_inline_markdown(&mut job, h.trim(), 15.5, ACCENT_CYAN, true, false);
            ui.add(egui::Label::new(job).wrap());
            ui.add_space(3.5);
        } else if let Some(item) = line.strip_prefix("- ").or_else(|| line.strip_prefix("* ")) {
            ui.horizontal_top(|ui| {
                if leading_spaces >= 2 {
                    ui.add_space(12.0);
                }
                ui.spacing_mut().item_spacing.x = 7.0;
                let (dot_r, _) = ui.allocate_exact_size(Vec2::new(8.0, 16.0), egui::Sense::hover());
                let dot_col = if leading_spaces >= 2 { ACCENT_PURPLE } else { ACCENT_CYAN };
                ui.painter().circle_filled(
                    Pos2::new(dot_r.center().x, dot_r.top() + 8.5),
                    if leading_spaces >= 2 { 2.1 } else { 2.7 },
                    dot_col,
                );
                let mut job = egui::text::LayoutJob::default();
                append_inline_markdown(
                    &mut job,
                    item.trim(),
                    12.3,
                    Color32::from_rgb(186, 200, 222),
                    false,
                    false,
                );
                ui.add(egui::Label::new(job).wrap());
            });
            ui.add_space(2.5);
        } else if let Some((num_part, rest)) = line
            .split_once(". ")
            .filter(|(n, _)| !n.is_empty() && n.bytes().all(|b| b.is_ascii_digit()))
        {
            ui.horizontal_top(|ui| {
                if leading_spaces >= 2 {
                    ui.add_space(12.0);
                }
                ui.spacing_mut().item_spacing.x = 6.0;
                ui.label(
                    RichText::new(format!("{num_part}."))
                        .monospace()
                        .strong()
                        .size(11.5)
                        .color(ACCENT_AMBER),
                );
                let mut job = egui::text::LayoutJob::default();
                append_inline_markdown(
                    &mut job,
                    rest.trim(),
                    12.3,
                    Color32::from_rgb(186, 200, 222),
                    false,
                    false,
                );
                ui.add(egui::Label::new(job).wrap());
            });
            ui.add_space(2.5);
        } else if line == "---" || line == "***" {
            ui.add_space(2.0);
            ui.separator();
            ui.add_space(2.0);
        } else {
            let mut job = egui::text::LayoutJob::default();
            append_inline_markdown(
                &mut job,
                line,
                12.4,
                Color32::from_rgb(186, 200, 222),
                false,
                false,
            );
            ui.add(egui::Label::new(job).wrap());
            ui.add_space(2.5);
        }
        first_block = false;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn release_notes_inline_markdown_strips_raw_syntax_and_formats_nested_spans() {
        let sample = sanitize_release_glyphs(
            "**Level 25 — Molecule Energy Tuner (`VQE`):** Tune ($H_2$) & $T_2^*$ via [Playlist](https://youtube.com/playlist?list=123) → 100%.",
        );
        let mut job = egui::text::LayoutJob::default();
        append_inline_markdown(&mut job, &sample, 12.3, TEXT_MUTED, false, false);
        assert!(
            !job.text.contains("**")
                && !job.text.contains('`')
                && !job.text.contains("$H_2$")
                && !job.text.contains("]("),
            "Unexpected raw markdown in rendered text: {}",
            job.text
        );
        assert!(job.text.contains("Level 25 — Molecule Energy Tuner (VQE):"));
        assert!(job.text.contains("(H2)"));
        assert!(job.text.contains("T2*"));
        assert!(job.text.contains("Playlist"));
        assert!(job.text.contains("-> 100%."));
    }
}
