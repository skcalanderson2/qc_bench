//! All 8 foreground modal overlays for QC Bench (`egui::Order::Foreground` strictly above `Middle` backdrop).

use crate::glossary::{filter_glossary, GlossaryCategory, GlossaryState};
use crate::levels::{hardware_doc, HARDWARE_DOCS};
use crate::model::*;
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
                            "PLACING 1-QUBIT, 2-QUBIT & 3-QUBIT GATES",
                            &[
                                "1-Qubit Gates (H, X, Y, Z, S, T, Ry, ECH, DRG, ISO, MCM): Left-Click any open (column, rail) cell.",
                                "2-Qubit Gates (CNOT, CZ, CS, CT, SWAP, c->X, c->Z): 1st Left-Click sets Control/Anchor rail; 2nd Left-Click on another rail completes the bridge in that same column!",
                                "3-Qubit Gates (Toffoli CCX, Fredkin CSWAP): Click 3 distinct rails in sequence (ESC or R-Click cancels).",
                                "Erase / Remove: Right-Click any user gate, or toggle ERASE TOOL [X] for 1-tap tablet/trackpad removal.",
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
                            "INSPECTORS, GLOSSARY, SANDBOX & SHORTCUTS",
                            &[
                                "[K] — Open Live Statevector, 1,024-Shot Sampler & OpenQASM 3.0 Code Exporter.",
                                "[T] — Open Searchable Quantum Computing Terminology & QPU Glossary.",
                                "[S] — Toggle Free-Build Sandbox Lab (custom qubits/columns, #bp= & #challenge= share links).",
                                "[G] — Open 25-Lab Quantum Lab Report & Printable Completion Certificate.",
                                "[H] / [I] / [V] — Open Level Briefing / Progressive Hints / Lab Video Guide.",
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
                    let qasm = sim.export_current_qasm();
                    ui.horizontal(|ui| {
                        ui.label(
                            RichText::new("OPENQASM 3.0 PROGRAM (IBM Quantum / Qiskit Ready)")
                                .strong()
                                .size(11.0)
                                .color(ACCENT_AMBER),
                        );
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            if ui
                                .add(action_btn("COPY OPENQASM 3.0", ACCENT_AMBER, true, 155.0))
                                .clicked()
                            {
                                ctx.copy_text(qasm.clone());
                                sim.status_msg = "Copied OpenQASM 3.0 circuit to clipboard!".into();
                                sim.status_color = ACCENT_GREEN;
                                sim.pending_sfx.push(SfxEvent::Select);
                            }
                        });
                    });
                    ui.add_space(4.0);
                    let mut qasm_view = qasm;
                    egui::ScrollArea::vertical()
                        .id_salt("qasm_scroll")
                        .max_height(175.0)
                        .auto_shrink([false, true])
                        .show(ui, |ui| {
                            ui.add(
                                egui::TextEdit::multiline(&mut qasm_view)
                                    .code_editor()
                                    .desired_rows(7)
                                    .desired_width(f32::INFINITY)
                                    .interactive(false),
                            );
                        });

                    ui.add_space(8.0);
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if ui.add(action_btn("CLOSE [ESC]", ACCENT_TEAL, true, 120.0)).clicked() {
                            close_modal = true;
                        }
                    });
                });
        }

        // 6. Sandbox Starter Labs, #bp= Share URL & #challenge= Educator Assignment Builder
        Overlay::SandboxShare => {
            let w = 740.0_f32.min(screen.width() - 32.0);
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
                    ui.horizontal(|ui| {
                        ui.label(
                            RichText::new("SANDBOX LABS, SHAREABLE #bp= LINKS & EDUCATOR CHALLENGES")
                                .strong()
                                .size(16.0)
                                .color(ACCENT_PURPLE),
                        );
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            if close_x_btn(ui) {
                                close_modal = true;
                            }
                        });
                    });
                    ui.add_space(8.0);

                    ui.label(RichText::new("STARTER QUANTUM LABS").strong().size(10.5).color(ACCENT_CYAN));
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
                    ui.horizontal(|ui| {
                        ui.label(RichText::new("LAB NAME:").strong().size(11.0).color(TEXT_MUTED));
                        if ui
                            .add(egui::TextEdit::singleline(&mut sim.sandbox_bp.name).desired_width(240.0))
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
                                sim.sandbox_json_msg =
                                    Some(("Copied playable #bp= Sandbox URL to clipboard!".into(), ACCENT_GREEN));
                                sim.pending_sfx.push(SfxEvent::Select);
                            }
                        }

                        if ui
                            .add(action_btn("EXPORT #challenge= LINK", ACCENT_AMBER, false, 175.0))
                            .on_hover_text(
                                "Packages your current circuit's statevector as the target goal & inventory for students!",
                            )
                            .clicked()
                        {
                            sim.write_board_to_sandbox_bp();
                            let mut chal = sim.sandbox_bp.clone();
                            let mut inv = std::collections::BTreeMap::new();
                            for op in &chal.ops {
                                *inv.entry(op.kind).or_insert(0) += 1;
                            }
                            let par = chal.ops.len().max(1);
                            let amps = sim.preview_reg.representative_amplitudes();
                            let terms: Vec<(usize, f64, f64)> = amps
                                .iter()
                                .enumerate()
                                .filter(|(_, c)| c.abs() > 1e-4)
                                .map(|(i, c)| (i, c.re, c.im))
                                .collect();
                            chal.ops.clear();
                            chal.challenge_inventory = Some(inv);
                            chal.challenge_par = Some(par);
                            chal.challenge_goal = Some(format!(
                                "Synthesize target state {} (Par: {} gates).",
                                sim.preview_reg.format_ket_string(4),
                                par
                            ));
                            chal.challenge_target = Some(TargetSpec::FullState {
                                label: format!("CHALLENGE ({par} PAR)"),
                                terms,
                                min_fidelity: 0.98,
                            });
                            if let Ok(frag) = chal.to_share_fragment(true) {
                                let url = format!("{PLAY_PAGE_URL}{frag}");
                                ctx.copy_text(url);
                                sim.sandbox_json_msg = Some((
                                    "Copied playable #challenge= student assignment link!".into(),
                                    ACCENT_AMBER,
                                ));
                                sim.pending_sfx.push(SfxEvent::Success);
                            }
                        }
                    });

                    ui.add_space(6.0);
                    ui.label(
                        RichText::new("BLUEPRINT JSON / PASTE #bp= OR #challenge= URL:")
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
                            .add(action_btn("LOAD FROM TEXT / URL", ACCENT_GREEN, true, 165.0))
                            .clicked()
                        {
                            let raw = sim.sandbox_json_buf.clone();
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

                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            if ui.add(action_btn("CLOSE [ESC]", ACCENT_PURPLE, false, 120.0)).clicked() {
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
                                            RichText::new("CERTIFIED QUANTUM COMPUTING ARCHITECT — ALL 25 LABS VERIFIED!")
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
                            sim.status_msg = "Copied 25-Lab Markdown Lab Report to clipboard!".into();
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
            let w = 580.0_f32.min(screen.width() - 32.0);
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
                            RichText::new(format!("Release Notes — v{}", info.version))
                                .strong()
                                .size(11.5)
                                .color(ACCENT_CYAN),
                        );
                        egui::ScrollArea::vertical()
                            .id_salt("update_notes_scroll")
                            .max_height(240.0)
                            .auto_shrink([false, true])
                            .show(ui, |ui| {
                            for line in info.notes.lines() {
                                ui.label(RichText::new(line).size(12.0).color(TEXT_MUTED));
                            }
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
