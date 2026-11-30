//! Main `eframe::App` shell: sidebar palette, fixed 60 Hz accumulator, shortcuts, and persistence.

use crate::audio::SoundEngine;
use crate::glossary::GlossaryState;
use crate::model::*;
use crate::render_bench::draw_qpu_bench;
use crate::render_scopes::draw_telemetry_deck;
use crate::sim::{ChipSim, SfxEvent};
use crate::ui_modals::draw_modal_overlay;
#[cfg(target_arch = "wasm32")]
use crate::version::{APP_VERSION, DOWNLOAD_PAGE_URL};
use crate::video::{is_web_video_open, open_lab_video, VideoCatalog};
use egui::{Color32, CornerRadius, Key, RichText, Stroke, Vec2};
use serde::{Deserialize, Serialize};

#[cfg(not(target_arch = "wasm32"))]
use crate::updater::{UpdateManager, UpdateState};

const STORAGE_KEY: &str = "qc_bench_state_v2";
const STEP_DT: f64 = 1.0 / 60.0;

fn default_true() -> bool {
    true
}

#[derive(Debug, Serialize, Deserialize)]
struct PersistedState {
    #[serde(default)]
    completed_levels: Vec<usize>,
    #[serde(default)]
    level_stars: std::collections::BTreeMap<usize, u8>,
    #[serde(default)]
    muted: bool,
    #[serde(default)]
    sandbox_bp: Option<SandboxBlueprint>,
    #[serde(default = "default_true")]
    align_preview: bool,
    #[serde(default)]
    colorblind_mode: bool,
    #[serde(default)]
    cert_student_name: String,
}

impl Default for PersistedState {
    fn default() -> Self {
        Self {
            completed_levels: Vec::new(),
            level_stars: std::collections::BTreeMap::new(),
            muted: false,
            sandbox_bp: None,
            align_preview: true,
            colorblind_mode: false,
            cert_student_name: String::new(),
        }
    }
}

#[cfg(not(target_arch = "wasm32"))]
struct ShotCaptureState {
    out_dir: std::path::PathBuf,
    scene_idx: usize,
    filename: &'static str,
    settle_frames: u32,
    requested: bool,
}

#[cfg(not(target_arch = "wasm32"))]
fn parse_screenshot_dir_arg() -> Option<std::path::PathBuf> {
    let mut args = std::env::args().skip(1);
    while let Some(arg) = args.next() {
        if arg == "--capture-screenshots" {
            return args.next().map(std::path::PathBuf::from);
        }
    }
    None
}

#[cfg(not(target_arch = "wasm32"))]
fn write_rgba_png(path: &std::path::Path, w: u32, h: u32, rgba: &[u8]) -> std::io::Result<()> {
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent)?;
    }
    let file = std::fs::File::create(path)?;
    let writer = std::io::BufWriter::new(file);
    let mut enc = png::Encoder::new(writer, w, h);
    enc.set_color(png::ColorType::Rgba);
    enc.set_depth(png::BitDepth::Eight);
    let mut png_writer = enc.write_header().map_err(std::io::Error::other)?;
    png_writer.write_image_data(rgba).map_err(std::io::Error::other)
}

pub struct QcBenchApp {
    sim: ChipSim,
    sfx: SoundEngine,
    videos: VideoCatalog,
    glossary: GlossaryState,
    emblem_tex: egui::TextureHandle,
    overlay: Overlay,
    accum_dt: f64,
    #[cfg(target_arch = "wasm32")]
    last_hash: String,
    #[cfg(not(target_arch = "wasm32"))]
    updater: UpdateManager,
    #[cfg(not(target_arch = "wasm32"))]
    shot_capture: Option<ShotCaptureState>,
}

impl QcBenchApp {
    pub fn new(cc: &eframe::CreationContext<'_>) -> Self {
        let mut visuals = egui::Visuals::dark();
        visuals.panel_fill = BG_DARK;
        visuals.window_fill = Color32::from_rgb(15, 21, 33);
        visuals.extreme_bg_color = Color32::from_rgb(10, 14, 22);
        cc.egui_ctx.set_visuals(visuals);

        #[cfg(not(target_arch = "wasm32"))]
        let shot_dir = parse_screenshot_dir_arg();

        let saved: PersistedState = {
            #[cfg(not(target_arch = "wasm32"))]
            {
                if shot_dir.is_some() {
                    PersistedState {
                        muted: true,
                        ..Default::default()
                    }
                } else {
                    cc.storage
                        .and_then(|s| eframe::get_value(s, STORAGE_KEY))
                        .unwrap_or_default()
                }
            }
            #[cfg(target_arch = "wasm32")]
            {
                cc.storage
                    .and_then(|s| eframe::get_value(s, STORAGE_KEY))
                    .unwrap_or_default()
            }
        };

        let mut sim = ChipSim::new();
        for idx in saved.completed_levels {
            if idx < sim.levels.len() {
                sim.completed_levels.insert(idx);
                sim.level_stars.entry(idx).or_insert(1);
            }
        }
        for (idx, stars) in saved.level_stars {
            if idx < sim.levels.len() && stars > 0 {
                sim.completed_levels.insert(idx);
                sim.level_stars.insert(idx, stars.min(3));
            }
        }
        if let Some(bp) = saved.sandbox_bp {
            sim.sandbox_bp = bp;
        }
        sim.align_preview = saved.align_preview;
        sim.colorblind_mode = saved.colorblind_mode;
        sim.cert_student_name = saved.cert_student_name;
        sim.seen_briefings.insert(0);

        #[allow(unused_mut)]
        let mut initial_overlay = Overlay::Level(0);

        #[cfg(target_arch = "wasm32")]
        let last_hash = {
            let h = web_sys::window()
                .and_then(|w| w.location().hash().ok())
                .unwrap_or_default();
            if h.contains("#bp=") || h.contains("#challenge=") {
                if let Ok((bp, is_chal)) = SandboxBlueprint::from_share_str(&h) {
                    if sim.load_sandbox_blueprint(bp, is_chal).is_ok() {
                        if is_chal {
                            initial_overlay = Overlay::ChallengeInfo;
                        } else {
                            sim.enter_sandbox();
                            initial_overlay = Overlay::None;
                        }
                    }
                }
            }
            h
        };

        let sfx = SoundEngine::new(saved.muted);

        #[cfg(not(target_arch = "wasm32"))]
        let updater = {
            let u = UpdateManager::new();
            if shot_dir.is_none() {
                u.check_for_updates(true);
            }
            u
        };

        #[cfg(not(target_arch = "wasm32"))]
        let shot_capture = if let Some(out_dir) = shot_dir {
            if let Some((fname, ov)) = sim.setup_showcase_scene(0) {
                initial_overlay = ov;
                Some(ShotCaptureState {
                    out_dir,
                    scene_idx: 0,
                    filename: fname,
                    settle_frames: 0,
                    requested: false,
                })
            } else {
                None
            }
        } else {
            None
        };

        let (ew, eh, ergba) = crate::emblem::render_app_emblem_rgba();
        let emblem_tex = cc.egui_ctx.load_texture(
            "qc_bench_emblem",
            egui::ColorImage::from_rgba_unmultiplied([ew, eh], &ergba),
            egui::TextureOptions::LINEAR,
        );

        Self {
            sim,
            sfx,
            videos: VideoCatalog::new(),
            glossary: GlossaryState::default(),
            emblem_tex,
            overlay: initial_overlay,
            accum_dt: 0.0,
            #[cfg(target_arch = "wasm32")]
            last_hash,
            #[cfg(not(target_arch = "wasm32"))]
            updater,
            #[cfg(not(target_arch = "wasm32"))]
            shot_capture,
        }
    }

    fn switch_level(&mut self, idx: usize, force_briefing: Option<bool>) {
        let target = idx % self.sim.levels.len();
        self.sim.exit_sandbox(target);
        let show = force_briefing.unwrap_or(!self.sim.seen_briefings.contains(&target));
        if show {
            self.overlay = Overlay::Level(target);
            self.sim.seen_briefings.insert(target);
        } else {
            self.overlay = Overlay::None;
        }
    }

    fn toggle_sandbox(&mut self) {
        self.sfx.play(SfxEvent::Select);
        if self.sim.sandbox_mode {
            let cur = self.sim.level_idx;
            self.switch_level(cur, Some(false));
        } else {
            self.sim.enter_sandbox();
            self.overlay = Overlay::None;
        }
    }

    fn flush_sfx(&mut self) {
        for ev in self.sim.pending_sfx.drain(..) {
            self.sfx.play(ev);
        }
    }

    fn handle_keyboard(&mut self, ctx: &egui::Context) {
        if is_web_video_open() {
            return;
        }
        let text_focused = ctx.wants_keyboard_input();

        if self.overlay != Overlay::None {
            if ctx.input(|i| i.key_pressed(Key::Escape)) {
                let can_close = match self.overlay {
                    #[cfg(not(target_arch = "wasm32"))]
                    Overlay::Update => !self.updater.snapshot().state.is_busy(),
                    _ => true,
                };
                if can_close {
                    self.overlay = Overlay::None;
                    self.sim.confirm_reset_progress = false;
                    self.sfx.play(SfxEvent::Select);
                }
                return;
            }
            if !text_focused {
                if self.overlay == Overlay::UiHelp {
                    if ctx.input(|i| i.key_pressed(Key::F1) || i.key_pressed(Key::Enter)) {
                        self.overlay = Overlay::None;
                        self.sfx.play(SfxEvent::Select);
                        return;
                    }
                    if ctx.input(|i| !i.modifiers.command && !i.modifiers.ctrl && i.key_pressed(Key::T)) {
                        self.overlay = Overlay::Glossary;
                        self.sfx.play(SfxEvent::Select);
                        return;
                    }
                } else if matches!(
                    self.overlay,
                    Overlay::Level(_) | Overlay::Why(_) | Overlay::Comp(_) | Overlay::ChallengeInfo
                ) {
                    if let Overlay::Level(idx) = self.overlay {
                        if ctx.input(|i| !i.modifiers.command && !i.modifiers.ctrl && i.key_pressed(Key::W)) {
                            self.overlay = Overlay::Why(idx);
                            self.sfx.play(SfxEvent::Select);
                            return;
                        }
                        if ctx.input(|i| i.key_pressed(Key::V)) {
                            if let Some(vid) = self.videos.id_for_level(idx) {
                                open_lab_video(self.sim.levels[idx].title, vid);
                                self.sfx.play(SfxEvent::Select);
                                return;
                            }
                        }
                    } else if let Overlay::Why(idx) = self.overlay {
                        if ctx.input(|i| !i.modifiers.command && !i.modifiers.ctrl && i.key_pressed(Key::H)) {
                            self.overlay = Overlay::Level(idx);
                            self.sfx.play(SfxEvent::Select);
                            return;
                        }
                        if ctx.input(|i| !i.modifiers.command && !i.modifiers.ctrl && i.key_pressed(Key::T)) {
                            self.overlay = Overlay::Glossary;
                            self.sfx.play(SfxEvent::Select);
                            return;
                        }
                        if ctx.input(|i| i.key_pressed(Key::V)) {
                            if let Some(vid) = self.videos.id_for_level(idx) {
                                open_lab_video(self.sim.levels[idx].title, vid);
                                self.sfx.play(SfxEvent::Select);
                                return;
                            }
                        }
                        if ctx.input(|i| {
                            i.key_pressed(Key::Enter)
                                || i.key_pressed(Key::Space)
                                || (!i.modifiers.command && !i.modifiers.ctrl && i.key_pressed(Key::W))
                        }) {
                            self.overlay = Overlay::None;
                            self.sfx.play(SfxEvent::Select);
                        }
                        return;
                    }
                    if ctx.input(|i| {
                        i.key_pressed(Key::Enter) || i.key_pressed(Key::Space) || i.key_pressed(Key::H)
                    }) {
                        self.overlay = Overlay::None;
                        self.sfx.play(SfxEvent::Select);
                    }
                }
            }
            return;
        }

        if text_focused {
            return;
        }

        if ctx.input(|i| i.key_pressed(Key::Escape)) && self.sim.pending_col.is_some() {
            self.sim.cancel_pending();
            self.sfx.play(SfxEvent::Select);
            return;
        }

        let (
            fire,
            reset,
            pause,
            step_dot,
            ui_help_f1,
            glossary_t,
            help_h,
            why_w,
            hint_i,
            video_v,
            preview_l,
            report_g,
            erase_x,
            a11y_c,
            undo_k,
            redo_k,
            enter_next,
            insp_k,
            update_u,
            mute_m,
            sandbox_s,
            prev_l,
            next_l,
            num_jump,
        ) = ctx.input(|i| {
            let mut jump = None;
            if i.key_pressed(Key::Num0) {
                jump = Some(0); // Lab 0 Primer
            }
            let num_keys = [
                Key::Num1,
                Key::Num2,
                Key::Num3,
                Key::Num4,
                Key::Num5,
                Key::Num6,
                Key::Num7,
                Key::Num8,
                Key::Num9,
            ];
            for (idx, k) in num_keys.iter().enumerate() {
                if i.key_pressed(*k) {
                    jump = Some(idx + 1); // Levels 1..9
                }
            }
            let cmd = i.modifiers.command || i.modifiers.ctrl;
            let undo = cmd && !i.modifiers.shift && i.key_pressed(Key::Z);
            let redo =
                (cmd && i.modifiers.shift && i.key_pressed(Key::Z)) || (cmd && i.key_pressed(Key::Y));
            (
                i.key_pressed(Key::Space),
                !cmd && i.key_pressed(Key::R),
                i.key_pressed(Key::P),
                i.key_pressed(Key::Period),
                i.key_pressed(Key::F1) || (i.modifiers.shift && i.key_pressed(Key::Slash)),
                !cmd && i.key_pressed(Key::T),
                i.key_pressed(Key::H),
                !cmd && i.key_pressed(Key::W),
                i.key_pressed(Key::I),
                !cmd && i.key_pressed(Key::V),
                i.key_pressed(Key::L),
                !cmd && i.key_pressed(Key::G),
                !cmd && i.key_pressed(Key::X),
                !cmd && i.key_pressed(Key::C),
                undo,
                redo,
                i.key_pressed(Key::Enter),
                i.key_pressed(Key::K),
                i.key_pressed(Key::U),
                i.key_pressed(Key::M),
                !cmd && i.key_pressed(Key::S),
                i.key_pressed(Key::OpenBracket) || i.key_pressed(Key::ArrowLeft),
                i.key_pressed(Key::CloseBracket) || i.key_pressed(Key::ArrowRight),
                jump,
            )
        });

        if undo_k {
            self.sim.undo();
        } else if redo_k {
            self.sim.redo();
        } else if ui_help_f1 {
            self.overlay = Overlay::UiHelp;
            self.sfx.play(SfxEvent::Select);
        } else if glossary_t {
            self.overlay = Overlay::Glossary;
            self.sfx.play(SfxEvent::Select);
        } else if step_dot {
            self.sim.step_one_column();
            self.sfx.play(SfxEvent::Select);
        } else if report_g {
            self.sim.confirm_reset_progress = false;
            self.overlay = Overlay::LabReport;
            self.sfx.play(SfxEvent::Select);
        } else if video_v && !self.sim.sandbox_mode {
            if let Some(vid) = self.videos.id_for_level(self.sim.level_idx) {
                open_lab_video(self.sim.levels[self.sim.level_idx].title, vid);
                self.sfx.play(SfxEvent::Select);
            }
        } else if erase_x {
            self.sim.erase_mode = !self.sim.erase_mode;
            self.sfx.play(SfxEvent::Select);
        } else if a11y_c {
            self.sim.colorblind_mode = !self.sim.colorblind_mode;
            self.sfx.play(SfxEvent::Select);
        } else if preview_l {
            self.sim.align_preview = !self.sim.align_preview;
            self.sfx.play(SfxEvent::Select);
        } else if why_w && !self.sim.sandbox_mode && !self.sim.challenge_mode {
            self.overlay = Overlay::Why(self.sim.level_idx);
            self.sfx.play(SfxEvent::Select);
        } else if hint_i && !self.sim.sandbox_mode && !self.sim.challenge_mode {
            self.sim.hint_tier = self.sim.hint_tier.max(1);
            self.overlay = Overlay::Level(self.sim.level_idx);
            self.sfx.play(SfxEvent::Select);
        } else if enter_next && self.sim.level_complete && !self.sim.sandbox_mode && !self.sim.challenge_mode {
            self.sfx.play(SfxEvent::Select);
            let next = (self.sim.level_idx + 1) % self.sim.levels.len();
            self.switch_level(next, None);
        } else if fire {
            self.sim.fire_pulse();
        } else if reset {
            self.sfx.play(SfxEvent::Select);
            if self.sim.sandbox_mode {
                self.sim.reset_pulse_state();
            } else if self.sim.challenge_mode {
                self.sim.reset_challenge();
            } else {
                let cur = self.sim.level_idx;
                self.switch_level(cur, Some(false));
            }
        } else if pause && self.sim.sim_active {
            self.sim.paused = !self.sim.paused;
            self.sfx.play(SfxEvent::Select);
        } else if sandbox_s {
            self.toggle_sandbox();
        } else if help_h {
            if self.sim.sandbox_mode {
                self.sim.refresh_sandbox_json();
                self.overlay = Overlay::SandboxShare;
            } else if self.sim.challenge_mode {
                self.overlay = Overlay::ChallengeInfo;
            } else {
                self.overlay = Overlay::Level(self.sim.level_idx);
            }
            self.sfx.play(SfxEvent::Select);
        } else if insp_k {
            self.overlay = Overlay::Inspector;
            self.sfx.play(SfxEvent::Select);
        } else if mute_m {
            self.sfx.toggle_mute();
        } else if prev_l {
            self.sfx.play(SfxEvent::Select);
            let n = self.sim.levels.len();
            let prev = (self.sim.level_idx + n - 1) % n;
            self.switch_level(prev, None);
        } else if next_l {
            self.sfx.play(SfxEvent::Select);
            let next = (self.sim.level_idx + 1) % self.sim.levels.len();
            self.switch_level(next, None);
        } else if let Some(idx) = num_jump {
            if idx < self.sim.levels.len() {
                self.sfx.play(SfxEvent::Select);
                self.switch_level(idx, None);
            }
        }

        #[cfg(not(target_arch = "wasm32"))]
        if update_u {
            self.sfx.play(SfxEvent::Select);
            let st = self.updater.snapshot().state;
            if matches!(st, UpdateState::Idle | UpdateState::UpToDate | UpdateState::Error) {
                self.updater.check_for_updates(false);
            }
            self.overlay = Overlay::Update;
        }
        #[cfg(target_arch = "wasm32")]
        let _ = update_u;
    }
}

const SANDBOX_1Q: &[SandboxTool] = &[
    SandboxTool::Gate(Placeable::H),
    SandboxTool::Gate(Placeable::X),
    SandboxTool::Gate(Placeable::Y),
    SandboxTool::Gate(Placeable::Z),
    SandboxTool::Gate(Placeable::S),
    SandboxTool::Gate(Placeable::Sdg),
    SandboxTool::Gate(Placeable::T),
    SandboxTool::Gate(Placeable::Tdg),
    SandboxTool::Gate(Placeable::Ry45),
    SandboxTool::Gate(Placeable::RyM45),
    SandboxTool::Gate(Placeable::RxDial),
    SandboxTool::Gate(Placeable::RyDial),
    SandboxTool::Gate(Placeable::RzDial),
];

const SANDBOX_MULTIQ: &[SandboxTool] = &[
    SandboxTool::Gate(Placeable::Cnot),
    SandboxTool::Gate(Placeable::Cz),
    SandboxTool::Gate(Placeable::Cp90),
    SandboxTool::Gate(Placeable::CpM90),
    SandboxTool::Gate(Placeable::Cp45),
    SandboxTool::Gate(Placeable::CpM45),
    SandboxTool::Gate(Placeable::Swap),
    SandboxTool::Gate(Placeable::Ccx),
    SandboxTool::Gate(Placeable::Cswap),
    SandboxTool::Gate(Placeable::Mcm),
    SandboxTool::Gate(Placeable::CxFeed),
    SandboxTool::Gate(Placeable::CzFeed),
    SandboxTool::Gate(Placeable::CsFeed),
];

const SANDBOX_HW: &[SandboxTool] = &[
    SandboxTool::CycleInit,
    SandboxTool::ToggleCoupler,
    SandboxTool::ToggleLock,
    SandboxTool::Gate(Placeable::Echo),
    SandboxTool::Gate(Placeable::Drag),
    SandboxTool::Gate(Placeable::Isol),
    SandboxTool::Hazard(CellHazard::Dephase),
    SandboxTool::Hazard(CellHazard::T1Decay),
    SandboxTool::Hazard(CellHazard::Anharm),
    SandboxTool::Hazard(CellHazard::ZzCrosstalk),
    SandboxTool::Hazard(CellHazard::PhaseBomb),
    SandboxTool::Hazard(CellHazard::OfflineSlot),
];

fn sandbox_tool_info(t: SandboxTool) -> (&'static str, &'static str, Color32, Option<&'static str>) {
    match t {
        SandboxTool::Gate(g) => (g.name(), g.desc(), g.color(), Some(g.doc_key())),
        SandboxTool::Hazard(h) => (h.label(), "Click or drag to paint QPU chip hazard", h.color(), Some(h.doc_key())),
        SandboxTool::CycleInit => (
            "Cycle Rail Input",
            "Click rail to cycle |0>, |1>, |+>, |->, |+i>, |psi>",
            ACCENT_CYAN,
            None,
        ),
        SandboxTool::ToggleCoupler => (
            "Toggle Coupler",
            "Click rail q to toggle physical coupler (q, q+1)",
            ACCENT_TEAL,
            None,
        ),
        SandboxTool::ToggleLock => (
            "Lock/Unlock Gate",
            "Lock gate [FIXED] on chip for #challenge= links",
            ACCENT_AMBER,
            None,
        ),
    }
}

impl eframe::App for QcBenchApp {
    fn save(&mut self, storage: &mut dyn eframe::Storage) {
        #[cfg(not(target_arch = "wasm32"))]
        if self.shot_capture.is_some() {
            return;
        }
        let mut completed: Vec<usize> = self.sim.completed_levels.iter().copied().collect();
        completed.sort_unstable();
        let state = PersistedState {
            completed_levels: completed,
            level_stars: self.sim.level_stars.clone(),
            muted: self.sfx.muted,
            sandbox_bp: Some(self.sim.sandbox_bp.clone()),
            align_preview: self.sim.align_preview,
            colorblind_mode: self.sim.colorblind_mode,
            cert_student_name: self.sim.cert_student_name.clone(),
        };
        eframe::set_value(storage, STORAGE_KEY, &state);
    }

    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        let dt = ctx.input(|i| i.unstable_dt as f64).min(0.1);
        let eff_scale = if self.sim.sim_active && !self.sim.paused {
            self.sim.sim_speed as f64
        } else {
            1.0
        };
        self.accum_dt += dt * eff_scale;
        let mut steps = 0;
        while self.accum_dt >= STEP_DT && steps < 6 {
            self.sim.step_frame();
            self.accum_dt -= STEP_DT;
            steps += 1;
        }
        if self.sim.sim_active || !self.sim.particles.is_empty() || !self.sim.shockwaves.is_empty() {
            ctx.request_repaint();
        }

        self.videos.poll_updates();
        self.handle_keyboard(ctx);

        #[cfg(target_arch = "wasm32")]
        if let Some(h) = web_sys::window().and_then(|w| w.location().hash().ok()) {
            if h != self.last_hash {
                self.last_hash = h.clone();
                if h.contains("#bp=") || h.contains("#challenge=") {
                    if let Ok((bp, is_chal)) = SandboxBlueprint::from_share_str(&h) {
                        if self.sim.load_sandbox_blueprint(bp, is_chal).is_ok() {
                            if is_chal {
                                self.overlay = Overlay::ChallengeInfo;
                            } else {
                                self.sim.enter_sandbox();
                                self.overlay = Overlay::None;
                            }
                            self.sfx.play(SfxEvent::Place);
                        }
                    }
                }
            }
        }

        #[cfg(not(target_arch = "wasm32"))]
        {
            if let Some(cap) = &mut self.shot_capture {
                let captured_img = ctx.input(|i| {
                    i.events.iter().find_map(|ev| match ev {
                        egui::Event::Screenshot { image, .. } => Some(std::sync::Arc::clone(image)),
                        _ => None,
                    })
                });
                if let Some(img) = captured_img {
                    let out_path = cap.out_dir.join(cap.filename);
                    let [w, h] = img.size;
                    let _ = write_rgba_png(&out_path, w as u32, h as u32, img.as_raw());
                    let next_idx = cap.scene_idx + 1;
                    if let Some((next_file, next_ov)) = self.sim.setup_showcase_scene(next_idx) {
                        cap.scene_idx = next_idx;
                        cap.filename = next_file;
                        cap.settle_frames = 0;
                        cap.requested = false;
                        self.overlay = next_ov;
                    } else {
                        self.shot_capture = None;
                        ctx.send_viewport_cmd(egui::ViewportCommand::Close);
                        return;
                    }
                } else if !cap.requested {
                    cap.settle_frames += 1;
                    if cap.settle_frames >= 6 {
                        cap.requested = true;
                        ctx.send_viewport_cmd(egui::ViewportCommand::Screenshot(
                            egui::UserData::default(),
                        ));
                    }
                }
                ctx.request_repaint();
            } else {
                self.updater.maybe_periodic_check();
                if self.updater.snapshot().ready_to_quit {
                    ctx.send_viewport_cmd(egui::ViewportCommand::Close);
                    return;
                }
            }
        }

        let modal_open = self.overlay != Overlay::None;

        // Right Sidebar: Quantum Gate Palette & Playback Controls
        egui::SidePanel::right("qc_sidebar")
            .exact_width(336.0)
            .resizable(false)
            .frame(
                egui::Frame::NONE
                    .fill(SIDEBAR_BG)
                    .stroke(Stroke::new(1.0_f32, GRID_LINE))
                    .inner_margin(egui::Margin::same(14)),
            )
            .show(ctx, |ui| {
                ui.horizontal(|ui| {
                    if self.sim.sandbox_mode {
                        ui.label(RichText::new("SANDBOX QPU").strong().size(16.0).color(ACCENT_PURPLE));
                    } else if self.sim.challenge_mode {
                        ui.label(RichText::new("CHALLENGE").strong().size(16.0).color(ACCENT_AMBER));
                    } else {
                        ui.label(RichText::new("QPU GATES").strong().size(16.0).color(TEXT_WHITE));
                    }
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        let sfx_on = self.sfx.is_active();
                        let m_btn = egui::Button::new(
                            RichText::new(if sfx_on { "SFX: ON" } else { "SFX: OFF" })
                                .strong()
                                .size(10.5)
                                .color(if sfx_on { ACCENT_CYAN } else { TEXT_MUTED }),
                        )
                        .fill(if sfx_on {
                            Color32::from_rgb(20, 40, 52)
                        } else {
                            Color32::from_rgb(32, 24, 30)
                        })
                        .stroke(Stroke::new(1.0_f32, if sfx_on { ACCENT_CYAN } else { TEXT_MUTED }))
                        .corner_radius(CornerRadius::same(5))
                        .min_size(Vec2::new(66.0, 24.0));
                        if ui.add_enabled(!modal_open, m_btn).clicked() {
                            self.sfx.toggle_mute();
                        }

                        if self.sim.sandbox_mode {
                            let b_btn = egui::Button::new(
                                RichText::new("LABS / SHARE").strong().size(10.5).color(ACCENT_PURPLE),
                            )
                            .fill(Color32::from_rgb(32, 24, 52))
                            .stroke(Stroke::new(1.0_f32, ACCENT_PURPLE))
                            .corner_radius(CornerRadius::same(5))
                            .min_size(Vec2::new(84.0, 24.0));
                            if ui.add_enabled(!modal_open, b_btn).clicked() {
                                self.sim.refresh_sandbox_json();
                                self.overlay = Overlay::SandboxShare;
                                self.sfx.play(SfxEvent::Select);
                            }
                        } else if self.sim.challenge_mode {
                            let solved = self.sim.sim_state == SimState::Success;
                            let c_col = if solved { ACCENT_GREEN } else { ACCENT_AMBER };
                            let c_btn = egui::Button::new(
                                RichText::new(if solved { "RECEIPT" } else { "BRIEFING" })
                                    .strong()
                                    .size(10.5)
                                    .color(c_col),
                            )
                            .fill(Color32::from_rgb(34, 28, 16))
                            .stroke(Stroke::new(1.0_f32, c_col))
                            .corner_radius(CornerRadius::same(5))
                            .min_size(Vec2::new(72.0, 24.0));
                            if ui.add_enabled(!modal_open, c_btn).clicked() {
                                self.overlay = Overlay::ChallengeInfo;
                                self.sfx.play(SfxEvent::Select);
                            }
                        } else {
                            let i_btn = egui::Button::new(
                                RichText::new("BRIEFING").strong().size(10.5).color(ACCENT_CYAN),
                            )
                            .fill(Color32::from_rgb(20, 34, 50))
                            .stroke(Stroke::new(1.0_f32, ACCENT_CYAN))
                            .corner_radius(CornerRadius::same(5))
                            .min_size(Vec2::new(68.0, 24.0));
                            if ui.add_enabled(!modal_open, i_btn).clicked() {
                                self.overlay = Overlay::Level(self.sim.level_idx);
                                self.sfx.play(SfxEvent::Select);
                            }
                        }
                    });
                });

                // Reference Bar: ? UI HELP [F1] + GLOSSARY [T]
                ui.add_space(4.0);
                ui.horizontal(|ui| {
                    let half_w = (ui.available_width() - 6.0) * 0.5;
                    let help_btn = egui::Button::new(
                        RichText::new("? UI HELP  [F1]").strong().size(10.5).color(ACCENT_CYAN),
                    )
                    .fill(Color32::from_rgb(18, 34, 48))
                    .stroke(Stroke::new(1.0_f32, ACCENT_CYAN))
                    .corner_radius(CornerRadius::same(5))
                    .min_size(Vec2::new(half_w, 24.0));
                    if ui.add_enabled(!modal_open, help_btn).clicked() {
                        self.overlay = Overlay::UiHelp;
                        self.sfx.play(SfxEvent::Select);
                    }

                    let gl_btn = egui::Button::new(
                        RichText::new("GLOSSARY  [T]").strong().size(10.5).color(ACCENT_AMBER),
                    )
                    .fill(Color32::from_rgb(36, 28, 18))
                    .stroke(Stroke::new(1.0_f32, ACCENT_AMBER))
                    .corner_radius(CornerRadius::same(5))
                    .min_size(Vec2::new(half_w, 24.0));
                    if ui.add_enabled(!modal_open, gl_btn).clicked() {
                        self.overlay = Overlay::Glossary;
                        self.sfx.play(SfxEvent::Select);
                    }
                });

                // Touch Erase [X] + Colorblind Phase Glyphs [C]
                ui.add_space(4.0);
                ui.horizontal(|ui| {
                    let half_w = (ui.available_width() - 6.0) * 0.5;
                    let er_on = self.sim.erase_mode;
                    let er_btn = egui::Button::new(
                        RichText::new(if er_on { "ERASE: ON [X]" } else { "ERASE TOOL [X]" })
                            .strong()
                            .size(10.5)
                            .color(if er_on { TEXT_WHITE } else { ACCENT_RED }),
                    )
                    .fill(if er_on {
                        ACCENT_RED
                    } else {
                        Color32::from_rgb(38, 20, 26)
                    })
                    .stroke(Stroke::new(1.0_f32, ACCENT_RED))
                    .corner_radius(CornerRadius::same(5))
                    .min_size(Vec2::new(half_w, 24.0));
                    if ui.add_enabled(!modal_open, er_btn).clicked() {
                        self.sim.erase_mode = !self.sim.erase_mode;
                        self.sfx.play(SfxEvent::Select);
                    }

                    let cb_on = self.sim.colorblind_mode;
                    let cb_btn = egui::Button::new(
                        RichText::new(if cb_on { "A11Y: ON [C]" } else { "A11Y PHASE [C]" })
                            .strong()
                            .size(10.5)
                            .color(if cb_on { BG_DARK } else { ACCENT_CYAN }),
                    )
                    .fill(if cb_on {
                        ACCENT_CYAN
                    } else {
                        Color32::from_rgb(18, 30, 42)
                    })
                    .stroke(Stroke::new(1.0_f32, if cb_on { ACCENT_CYAN } else { GRID_LINE }))
                    .corner_radius(CornerRadius::same(5))
                    .min_size(Vec2::new(half_w, 24.0));
                    if ui.add_enabled(!modal_open, cb_btn).clicked() {
                        self.sim.colorblind_mode = !self.sim.colorblind_mode;
                        self.sfx.play(SfxEvent::Select);
                    }
                });
                ui.add_space(5.0);

                #[cfg(not(target_arch = "wasm32"))]
                let bottom_reserve = if self.updater.snapshot().state.should_show_button() {
                    202.0
                } else {
                    166.0
                };
                #[cfg(target_arch = "wasm32")]
                let bottom_reserve = 196.0;

                // Continuous Angle Dial Control Box whenever RxDial / RyDial / RzDial is active!
                let active_dial = if self.sim.sandbox_mode {
                    match self.sim.sandbox_tool {
                        SandboxTool::Gate(g) if g.is_angle_dial() => Some(g),
                        _ => None,
                    }
                } else {
                    self.sim.selected.filter(|g| g.is_angle_dial())
                };
                if let Some(dial_kind) = active_dial {
                    let dial_col = dial_kind.color();
                    egui::Frame::NONE
                        .fill(Color32::from_rgb(18, 26, 40))
                        .stroke(Stroke::new(1.3_f32, dial_col))
                        .corner_radius(CornerRadius::same(6))
                        .inner_margin(egui::Margin::symmetric(9, 6))
                        .show(ui, |ui| {
                            ui.set_width(ui.available_width());
                            let mut deg = (self.sim.dial_angle_tenths as f32) * 0.1;
                            ui.horizontal(|ui| {
                                ui.label(
                                    RichText::new(format!(
                                        "{} ANGLE: {:+.1} deg",
                                        dial_kind.badge(),
                                        deg
                                    ))
                                    .monospace()
                                    .strong()
                                    .size(11.0)
                                    .color(dial_col),
                                );
                                if dial_kind == Placeable::RzDial {
                                    ui.with_layout(
                                        egui::Layout::right_to_left(egui::Align::Center),
                                        |ui| {
                                            ui.label(
                                                RichText::new("0ns Virt-Z")
                                                    .monospace()
                                                    .size(9.5)
                                                    .color(ACCENT_GREEN),
                                            );
                                        },
                                    );
                                }
                            });
                            let sl = egui::Slider::new(&mut deg, -180.0..=180.0)
                                .step_by(0.5)
                                .show_value(false);
                            if ui.add_enabled(!modal_open, sl).changed() {
                                self.sim.dial_angle_tenths =
                                    ((deg * 10.0).round() as i32).clamp(-1800, 1800);
                            }
                            ui.horizontal_wrapped(|ui| {
                                ui.spacing_mut().item_spacing.x = 3.5;
                                for preset in [-90i32, -60, -45, 30, 45, 60, 90] {
                                    let sel = self.sim.dial_angle_tenths == preset * 10;
                                    let pb = egui::Button::new(
                                        RichText::new(format!("{preset:+}"))
                                            .monospace()
                                            .size(9.5)
                                            .color(if sel { BG_DARK } else { TEXT_WHITE }),
                                    )
                                    .fill(if sel { dial_col } else { PANEL_BG })
                                    .stroke(Stroke::new(1.0_f32, if sel { dial_col } else { GRID_LINE }))
                                    .corner_radius(CornerRadius::same(4))
                                    .min_size(Vec2::new(34.0, 18.0));
                                    if ui.add_enabled(!modal_open, pb).clicked() {
                                        self.sim.dial_angle_tenths = preset * 10;
                                        self.sfx.play(SfxEvent::Select);
                                    }
                                }
                            });
                        });
                    ui.add_space(5.0);
                }

                if self.sim.sandbox_mode {
                    ui.horizontal(|ui| {
                        let tab_w = (ui.available_width() - 12.0) / 3.0;
                        for (tab, label) in [
                            (SandboxTab::SingleQ, "1Q GATES"),
                            (SandboxTab::MultiQ, "2Q / 3Q"),
                            (SandboxTab::Hardware, "QPU CRYO"),
                        ] {
                            let active = self.sim.sandbox_tab == tab;
                            let btn = egui::Button::new(
                                RichText::new(label)
                                    .strong()
                                    .size(10.5)
                                    .color(if active { TEXT_WHITE } else { TEXT_MUTED }),
                            )
                            .fill(if active {
                                Color32::from_rgb(46, 34, 74)
                            } else {
                                PANEL_BG
                            })
                            .stroke(Stroke::new(1.0_f32, if active { ACCENT_PURPLE } else { GRID_LINE }))
                            .corner_radius(CornerRadius::same(5))
                            .min_size(Vec2::new(tab_w, 24.0));
                            if ui.add_enabled(!modal_open, btn).clicked() {
                                self.sim.sandbox_tab = tab;
                                self.sim.cancel_pending();
                                self.sfx.play(SfxEvent::Select);
                            }
                        }
                    });
                    ui.add_space(5.0);

                    let cards_max_h = (ui.available_height() - bottom_reserve).max(80.0);
                    let tools = match self.sim.sandbox_tab {
                        SandboxTab::SingleQ => SANDBOX_1Q,
                        SandboxTab::MultiQ => SANDBOX_MULTIQ,
                        SandboxTab::Hardware => SANDBOX_HW,
                    };
                    egui::ScrollArea::vertical()
                        .id_salt(("sb_tools", self.sim.sandbox_tab as u8))
                        .max_height(cards_max_h)
                        .auto_shrink([false, true])
                        .show(ui, |ui| {
                            for (idx, &tool) in tools.iter().enumerate() {
                                let (name, desc, col, doc_k) = sandbox_tool_info(tool);
                                let is_sel = !self.sim.erase_mode && self.sim.sandbox_tool == tool;
                                let bg = if is_sel {
                                    Color32::from_rgb(34, 46, 66)
                                } else {
                                    PANEL_BG
                                };
                                let bd = if is_sel { col } else { GRID_LINE };
                                let mut q_rect = egui::Rect::NOTHING;
                                let f_resp = egui::Frame::NONE
                                    .fill(bg)
                                    .stroke(Stroke::new(if is_sel { 2.0_f32 } else { 1.0_f32 }, bd))
                                    .corner_radius(CornerRadius::same(6))
                                    .inner_margin(egui::Margin::symmetric(10, 6))
                                    .show(ui, |ui| {
                                        ui.set_width(ui.available_width());
                                        ui.horizontal(|ui| {
                                            ui.vertical(|ui| {
                                                ui.label(
                                                    RichText::new(format!("{name}  (inf)"))
                                                        .strong()
                                                        .size(13.0)
                                                        .color(col),
                                                );
                                                ui.label(RichText::new(desc).size(11.0).color(TEXT_MUTED));
                                            });
                                            if let Some(dk) = doc_k {
                                                ui.with_layout(
                                                    egui::Layout::right_to_left(egui::Align::TOP),
                                                    |ui| {
                                                        let qb = egui::Button::new(
                                                            RichText::new("?")
                                                                .strong()
                                                                .size(11.5)
                                                                .color(ACCENT_CYAN),
                                                        )
                                                        .fill(Color32::from_rgb(20, 28, 42))
                                                        .stroke(Stroke::new(1.0_f32, ACCENT_CYAN))
                                                        .corner_radius(CornerRadius::same(12))
                                                        .min_size(Vec2::splat(24.0));
                                                        let qr = ui.add(qb);
                                                        q_rect = qr.rect;
                                                        if qr.clicked() && !modal_open {
                                                            self.overlay = Overlay::Comp(dk);
                                                            self.sfx.play(SfxEvent::Select);
                                                        }
                                                    },
                                                );
                                            }
                                        });
                                    })
                                    .response;

                                let sel_r = if q_rect == egui::Rect::NOTHING {
                                    f_resp.rect
                                } else {
                                    egui::Rect::from_min_max(
                                        f_resp.rect.min,
                                        egui::Pos2::new(
                                            (q_rect.left() - 4.0).max(f_resp.rect.left()),
                                            f_resp.rect.max.y,
                                        ),
                                    )
                                };
                                if ui
                                    .interact(sel_r, ui.id().with(("sb_c", idx)), egui::Sense::click())
                                    .clicked()
                                    && !modal_open
                                {
                                    self.sim.sandbox_tool = tool;
                                    self.sim.erase_mode = false;
                                    self.sim.cancel_pending();
                                    self.sfx.play(SfxEvent::Select);
                                }
                                ui.add_space(5.0);
                            }
                        });
                } else {
                    ui.label(
                        RichText::new("Click/Drag: 1Q  |  2-Click: CNOT/SWAP  |  R-Drag: Erase")
                            .size(11.0)
                            .color(TEXT_MUTED),
                    );
                    ui.add_space(5.0);

                    let cards_max_h = (ui.available_height() - bottom_reserve).max(80.0);
                    egui::ScrollArea::vertical()
                        .id_salt("campaign_cards_scroll")
                        .max_height(cards_max_h)
                        .auto_shrink([false, true])
                        .show(ui, |ui| {
                            for comp in self.sim.active_components() {
                                let count = self.sim.inventory.get(&comp).copied().unwrap_or(0);
                                let is_sel =
                                    !self.sim.erase_mode && self.sim.selected == Some(comp) && count > 0;
                                let bg = if is_sel {
                                    Color32::from_rgb(34, 46, 66)
                                } else {
                                    PANEL_BG
                                };
                                let bd = if is_sel {
                                    comp.color()
                                } else if count > 0 {
                                    GRID_LINE
                                } else {
                                    Color32::from_rgb(28, 34, 44)
                                };
                                let mut q_rect = egui::Rect::NOTHING;
                                let f_resp = egui::Frame::NONE
                                    .fill(bg)
                                    .stroke(Stroke::new(if is_sel { 2.0_f32 } else { 1.0_f32 }, bd))
                                    .corner_radius(CornerRadius::same(6))
                                    .inner_margin(egui::Margin::symmetric(10, 6))
                                    .show(ui, |ui| {
                                        ui.set_width(ui.available_width());
                                        ui.horizontal(|ui| {
                                            ui.vertical(|ui| {
                                                let tcol = if count > 0 { comp.color() } else { TEXT_MUTED };
                                                ui.label(
                                                    RichText::new(format!("{} (x{count})", comp.name()))
                                                        .strong()
                                                        .size(13.5)
                                                        .color(tcol),
                                                );
                                                ui.label(
                                                    RichText::new(comp.desc()).size(11.0).color(TEXT_MUTED),
                                                );
                                            });
                                            ui.with_layout(
                                                egui::Layout::right_to_left(egui::Align::TOP),
                                                |ui| {
                                                    let qb = egui::Button::new(
                                                        RichText::new("?")
                                                            .strong()
                                                            .size(11.5)
                                                            .color(ACCENT_CYAN),
                                                    )
                                                    .fill(Color32::from_rgb(20, 28, 42))
                                                    .stroke(Stroke::new(1.0_f32, ACCENT_CYAN))
                                                    .corner_radius(CornerRadius::same(12))
                                                    .min_size(Vec2::splat(24.0));
                                                    let qr = ui.add(qb);
                                                    q_rect = qr.rect;
                                                    if qr.clicked() && !modal_open {
                                                        self.overlay = Overlay::Comp(comp.doc_key());
                                                        self.sfx.play(SfxEvent::Select);
                                                    }
                                                },
                                            );
                                        });
                                    })
                                    .response;

                                let sel_r = egui::Rect::from_min_max(
                                    f_resp.rect.min,
                                    egui::Pos2::new(
                                        (q_rect.left() - 4.0).max(f_resp.rect.left()),
                                        f_resp.rect.max.y,
                                    ),
                                );
                                if ui
                                    .interact(sel_r, ui.id().with(("c_card", comp)), egui::Sense::click())
                                    .clicked()
                                    && count > 0
                                    && !modal_open
                                {
                                    self.sim.selected = Some(comp);
                                    self.sim.erase_mode = false;
                                    self.sim.cancel_pending();
                                    self.sfx.play(SfxEvent::Select);
                                }
                                ui.add_space(5.0);
                            }
                        });
                }

                // Bottom-anchored playback & navigation controls (strictly wrapped in `allocate_ui_with_layout`)
                ui.with_layout(egui::Layout::bottom_up(egui::Align::Center), |ui| {
                    ui.spacing_mut().item_spacing.y = 8.0;
                    let row_w = ui.available_width();

                    // Row 1 (Bottom): Navigation / Sandbox Share
                    ui.allocate_ui_with_layout(
                        Vec2::new(row_w, 40.0),
                        egui::Layout::left_to_right(egui::Align::Center),
                        |ui| {
                            if self.sim.sandbox_mode {
                                let clr = egui::Button::new(
                                    RichText::new("CLEAR CHIP").strong().size(12.0).color(ACCENT_RED),
                                )
                                .fill(Color32::from_rgb(42, 20, 28))
                                .stroke(Stroke::new(1.0_f32, ACCENT_RED))
                                .corner_radius(CornerRadius::same(6))
                                .min_size(Vec2::new(108.0, 40.0));
                                if ui.add_enabled(!modal_open, clr).clicked() {
                                    self.sim.clear_sandbox();
                                    self.sfx.play(SfxEvent::Remove);
                                }

                                let sh = egui::Button::new(
                                    RichText::new("SHARE / LABS").strong().size(12.5).color(BG_DARK),
                                )
                                .fill(ACCENT_PURPLE)
                                .corner_radius(CornerRadius::same(6))
                                .min_size(Vec2::new(ui.available_width(), 40.0));
                                if ui.add_enabled(!modal_open, sh).clicked() {
                                    self.sim.refresh_sandbox_json();
                                    self.overlay = Overlay::SandboxShare;
                                    self.sfx.play(SfxEvent::Select);
                                }
                            } else if self.sim.challenge_mode {
                                let sb_back = egui::Button::new(
                                    RichText::new("SANDBOX [S]")
                                        .strong()
                                        .size(12.0)
                                        .color(ACCENT_PURPLE),
                                )
                                .fill(PANEL_BG)
                                .stroke(Stroke::new(1.0_f32, ACCENT_PURPLE))
                                .corner_radius(CornerRadius::same(6))
                                .min_size(Vec2::new(108.0, 40.0));
                                if ui.add_enabled(!modal_open, sb_back).clicked() {
                                    self.sim.enter_sandbox();
                                    self.sfx.play(SfxEvent::Select);
                                }

                                let solved = self.sim.sim_state == SimState::Success;
                                let rcpt_btn = egui::Button::new(
                                    RichText::new(if solved {
                                        "VERIFY CODE [H]"
                                    } else {
                                        "CHALLENGE GOAL"
                                    })
                                    .strong()
                                    .size(12.5)
                                    .color(if solved { BG_DARK } else { ACCENT_AMBER }),
                                )
                                .fill(if solved {
                                    ACCENT_GREEN
                                } else {
                                    Color32::from_rgb(38, 30, 16)
                                })
                                .stroke(Stroke::new(
                                    1.0_f32,
                                    if solved { ACCENT_GREEN } else { ACCENT_AMBER },
                                ))
                                .corner_radius(CornerRadius::same(6))
                                .min_size(Vec2::new(ui.available_width(), 40.0));
                                if ui.add_enabled(!modal_open, rcpt_btn).clicked() {
                                    self.overlay = Overlay::ChallengeInfo;
                                    self.sfx.play(SfxEvent::Select);
                                }
                            } else {
                                let can_prev = self.sim.level_idx > 0;
                                let prev_btn = egui::Button::new(
                                    RichText::new("<- PREV")
                                        .strong()
                                        .size(13.0)
                                        .color(if can_prev { TEXT_WHITE } else { TEXT_MUTED }),
                                )
                                .fill(PANEL_BG)
                                .stroke(Stroke::new(1.0_f32, GRID_LINE))
                                .corner_radius(CornerRadius::same(6))
                                .min_size(Vec2::new(92.0, 40.0));
                                if ui.add_enabled(!modal_open && can_prev, prev_btn).clicked() {
                                    self.sfx.play(SfxEvent::Select);
                                    let p = self.sim.level_idx - 1;
                                    self.switch_level(p, None);
                                }

                                let done = self.sim.level_complete;
                                let next_btn = egui::Button::new(
                                    RichText::new(if done {
                                        "NEXT LEVEL ->"
                                    } else {
                                        "SOLVE TO ADVANCE"
                                    })
                                    .strong()
                                    .size(13.0)
                                    .color(if done { BG_DARK } else { TEXT_MUTED }),
                                )
                                .fill(if done {
                                    ACCENT_GREEN
                                } else {
                                    Color32::from_rgb(30, 38, 50)
                                })
                                .corner_radius(CornerRadius::same(6))
                                .min_size(Vec2::new(ui.available_width(), 40.0));
                                if ui.add_enabled(!modal_open && done, next_btn).clicked() {
                                    self.sfx.play(SfxEvent::Select);
                                    let n = (self.sim.level_idx + 1) % self.sim.levels.len();
                                    self.switch_level(n, None);
                                }
                            }
                        },
                    );

                    // Row 2: PAUSE [P] + RESET [R]
                    ui.allocate_ui_with_layout(
                        Vec2::new(row_w, 36.0),
                        egui::Layout::left_to_right(egui::Align::Center),
                        |ui| {
                            let active = self.sim.sim_active;
                            let paused = self.sim.paused;
                            let p_btn = egui::Button::new(
                                RichText::new(if active && paused {
                                    "RESUME [P]"
                                } else {
                                    "PAUSE [P]"
                                })
                                .strong()
                                .size(12.0)
                                .color(if !active {
                                    TEXT_MUTED
                                } else if paused {
                                    BG_DARK
                                } else {
                                    ACCENT_AMBER
                                }),
                            )
                            .fill(if active && paused {
                                ACCENT_AMBER
                            } else {
                                Color32::from_rgb(24, 30, 42)
                            })
                            .stroke(Stroke::new(
                                1.0_f32,
                                if active { ACCENT_AMBER } else { GRID_LINE },
                            ))
                            .corner_radius(CornerRadius::same(6))
                            .min_size(Vec2::new(112.0, 36.0));
                            if ui.add_enabled(!modal_open && active, p_btn).clicked() {
                                self.sim.paused = !self.sim.paused;
                                self.sfx.play(SfxEvent::Select);
                            }

                            let r_lbl = if self.sim.sandbox_mode {
                                "STOP PULSE [R]"
                            } else if self.sim.challenge_mode {
                                "RESET CHAL [R]"
                            } else {
                                "RESET LEVEL [R]"
                            };
                            let r_btn = egui::Button::new(
                                RichText::new(r_lbl).strong().size(12.0).color(TEXT_WHITE),
                            )
                            .fill(PANEL_BG)
                            .stroke(Stroke::new(1.0_f32, GRID_LINE))
                            .corner_radius(CornerRadius::same(6))
                            .min_size(Vec2::new(ui.available_width(), 36.0));
                            if ui.add_enabled(!modal_open, r_btn).clicked() {
                                self.sfx.play(SfxEvent::Select);
                                if self.sim.sandbox_mode {
                                    self.sim.reset_pulse_state();
                                } else if self.sim.challenge_mode {
                                    self.sim.reset_challenge();
                                } else {
                                    let cur = self.sim.level_idx;
                                    self.switch_level(cur, Some(false));
                                }
                            }
                        },
                    );

                    // Row 3: RUN PULSE [SPACE] + STEP [.]
                    ui.allocate_ui_with_layout(
                        Vec2::new(row_w, 40.0),
                        egui::Layout::left_to_right(egui::Align::Center),
                        |ui| {
                            let step_w = 88.0;
                            let fire_w = (row_w - step_w - 6.0).max(120.0);
                            let fire_btn = egui::Button::new(
                                RichText::new("RUN PULSE  [SPACE]")
                                    .strong()
                                    .size(13.0)
                                    .color(BG_DARK),
                            )
                            .fill(ACCENT_AMBER)
                            .corner_radius(CornerRadius::same(6))
                            .min_size(Vec2::new(fire_w, 40.0));
                            if ui.add_enabled(!modal_open, fire_btn).clicked() {
                                self.sim.fire_pulse();
                            }

                            let step_paused = self.sim.sim_active && self.sim.paused;
                            let step_btn = egui::Button::new(
                                RichText::new("STEP [.]")
                                    .strong()
                                    .size(12.0)
                                    .color(if step_paused { BG_DARK } else { ACCENT_CYAN }),
                            )
                            .fill(if step_paused {
                                ACCENT_CYAN
                            } else {
                                Color32::from_rgb(18, 34, 48)
                            })
                            .stroke(Stroke::new(1.0_f32, ACCENT_CYAN))
                            .corner_radius(CornerRadius::same(6))
                            .min_size(Vec2::new(ui.available_width(), 40.0));
                            if ui.add_enabled(!modal_open, step_btn).clicked() {
                                self.sim.step_one_column();
                                self.sfx.play(SfxEvent::Select);
                            }
                        },
                    );

                    // Optional Desktop Update Pill (hidden unless an update is available)
                    #[cfg(not(target_arch = "wasm32"))]
                    if self.updater.snapshot().state.should_show_button() {
                        ui.allocate_ui_with_layout(
                            Vec2::new(row_w, 28.0),
                            egui::Layout::left_to_right(egui::Align::Center),
                            |ui| {
                                let u_btn = egui::Button::new(
                                    RichText::new("UPDATE AVAILABLE — CLICK TO INSTALL [U]")
                                        .strong()
                                        .size(10.5)
                                        .color(BG_DARK),
                                )
                                .fill(ACCENT_AMBER)
                                .corner_radius(CornerRadius::same(5))
                                .min_size(Vec2::new(row_w, 28.0));
                                if ui.add_enabled(!modal_open, u_btn).clicked() {
                                    self.overlay = Overlay::Update;
                                    self.sfx.play(SfxEvent::Select);
                                }
                            },
                        );
                    }

                    // On WebAssembly, subtle link to native desktop downloads
                    #[cfg(target_arch = "wasm32")]
                    ui.allocate_ui_with_layout(
                        Vec2::new(row_w, 22.0),
                        egui::Layout::left_to_right(egui::Align::Center),
                        |ui| {
                            ui.hyperlink_to(
                                RichText::new(format!("QC Bench v{APP_VERSION} — Download Desktop App"))
                                    .size(10.0)
                                    .color(TEXT_MUTED),
                                DOWNLOAD_PAGE_URL,
                            );
                        },
                    );
                });
            });

        // Bottom 3-Pane Telemetry & Bloch Deck
        egui::TopBottomPanel::bottom("qc_telemetry_deck")
            .exact_height(194.0)
            .frame(
                egui::Frame::NONE
                    .fill(SIDEBAR_BG)
                    .stroke(Stroke::new(1.0_f32, GRID_LINE))
                    .inner_margin(egui::Margin::symmetric(14, 8)),
            )
            .show(ctx, |ui| {
                let has_vid = !self.sim.sandbox_mode
                    && self.videos.id_for_level(self.sim.level_idx).is_some();
                let act = draw_telemetry_deck(ui, &mut self.sim, has_vid, !modal_open);
                if let Some(lvl) = act.jump_level {
                    self.sfx.play(SfxEvent::Select);
                    self.switch_level(lvl, None);
                }
                if act.toggle_sandbox {
                    self.toggle_sandbox();
                }
                if act.open_inspector {
                    self.overlay = Overlay::Inspector;
                    self.sfx.play(SfxEvent::Select);
                }
                if act.open_why {
                    self.overlay = Overlay::Why(self.sim.level_idx);
                    self.sfx.play(SfxEvent::Select);
                }
                if act.open_hint {
                    self.sim.hint_tier = self.sim.hint_tier.max(1);
                    self.overlay = Overlay::Level(self.sim.level_idx);
                    self.sfx.play(SfxEvent::Select);
                }
                if act.open_lab_report {
                    self.sim.confirm_reset_progress = false;
                    self.overlay = Overlay::LabReport;
                    self.sfx.play(SfxEvent::Select);
                }
                if act.open_video {
                    if let Some(vid) = self.videos.id_for_level(self.sim.level_idx) {
                        open_lab_video(self.sim.levels[self.sim.level_idx].title, vid);
                        self.sfx.play(SfxEvent::Select);
                    }
                }
                if act.open_challenge_info {
                    self.overlay = Overlay::ChallengeInfo;
                    self.sfx.play(SfxEvent::Select);
                }
            });

        // Central Cryogenic QPU Chip Viewport
        egui::CentralPanel::default()
            .frame(
                egui::Frame::NONE
                    .fill(BG_DARK)
                    .inner_margin(egui::Margin::symmetric(12, 8)),
            )
            .show(ctx, |ui| {
                let bench_act = draw_qpu_bench(ui, &mut self.sim, !modal_open);
                if let Some(doc_key) = bench_act.inspect_doc {
                    self.overlay = Overlay::Comp(doc_key);
                    self.sfx.play(SfxEvent::Select);
                }
            });

        // Foreground Modal Overlay
        if let Some(jump_idx) = draw_modal_overlay(
            ctx,
            &mut self.overlay,
            &mut self.sim,
            &mut self.glossary,
            &self.videos,
            &self.emblem_tex,
            #[cfg(not(target_arch = "wasm32"))]
            &self.updater,
        ) {
            self.switch_level(jump_idx, None);
        }

        self.flush_sfx();
    }
}
