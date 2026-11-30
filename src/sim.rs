//! 60 Hz Cryogenic QPU Pulse Simulator (`ChipSim`), multi-probe verifier, Undo/Redo, and 33-lab test suite.

use crate::levels::build_levels;
use crate::model::*;
use crate::qasm::{export_openqasm3, import_qasm_to_blueprint};
use crate::quantum::{Complex, QuantumRegister};
use egui::Color32;
use sha2::{Digest, Sha256};
use std::collections::{BTreeMap, BTreeSet};

pub const FRAMES_PER_COL: u32 = 10;
const MAX_UNDO: usize = 64;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DragStrokeMode {
    PlaceGate(Placeable),
    PaintHazard(CellHazard),
    EraseHazard,
    Erase,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum SfxEvent {
    Place = 0,
    Remove = 1,
    Select = 2,
    Fire = 3,
    Gate1Q = 4,
    Entangle = 5,
    Phase = 6,
    Swap = 7,
    Echo = 8,
    Readout = 9,
    Oracle = 10,
    Hazard = 11,
    Success = 12,
    ThreeStar = 13,
    Fail = 14,
}

#[derive(Debug, Clone)]
pub struct Particle {
    pub x: f32,
    pub y: f32,
    pub vx: f32,
    pub vy: f32,
    pub life: f32,
    pub color: Color32,
}

#[derive(Debug, Clone)]
pub struct Shockwave {
    pub col: f32,
    pub q: f32,
    pub radius: f32,
    pub alpha: f32,
    pub color: Color32,
}

#[derive(Debug, Clone)]
struct UndoSnapshot {
    ops: Vec<PlacedOp>,
    inventory: BTreeMap<Placeable, u32>,
    sandbox_bp: SandboxBlueprint,
}

pub struct ChipSim {
    pub levels: Vec<LevelDef>,
    pub level_idx: usize,
    pub completed_levels: BTreeSet<usize>,
    pub level_stars: BTreeMap<usize, u8>,
    pub seen_briefings: BTreeSet<usize>,

    // Active board state
    pub num_qubits: usize,
    pub num_cols: usize,
    pub init_states: Vec<InitState>,
    pub restricted_topology: bool,
    pub couplers: Vec<(usize, usize)>,
    pub ops: Vec<PlacedOp>,
    pub hazards: Vec<(usize, usize, CellHazard)>,
    pub fixed_blocks: Vec<FixedBlock>,
    pub inventory: BTreeMap<Placeable, u32>,
    pub selected: Option<Placeable>,

    // Pending multi-qubit anchor clicks `(col, vec![q0, ...])`
    pub pending_col: Option<usize>,
    pub pending_qubits: Vec<usize>,

    // Playback & Debugger
    pub sim_active: bool,
    pub paused: bool,
    pub sim_speed: f32,
    pub sim_state: SimState,
    pub level_complete: bool,
    pub pulse_frame: u32,
    pub pulse_col_applied: Option<usize>,
    pub live_reg: QuantumRegister,
    pub preview_reg: QuantumRegister,
    pub align_preview: bool,
    pub erase_mode: bool,
    pub colorblind_mode: bool,

    // Telemetry history & diagnostics
    pub dial_angle_tenths: i32,
    pub bloch_trails: Vec<Vec<(f32, f32, f32)>>,
    pub fidelity_trace: Vec<f32>,
    pub coherence_trace: Vec<f32>,
    pub last_fidelity: f64,
    pub last_chsh_s: f64,
    pub sampled_shots: Vec<usize>,
    pub sample_seed: u64,
    pub status_msg: String,
    pub status_color: Color32,
    pub hint_tier: u8,

    // Sandbox & Educator Challenge state
    pub sandbox_mode: bool,
    pub challenge_mode: bool,
    pub challenge_title: String,
    pub challenge_goal: String,
    pub challenge_target: Option<TargetSpec>,
    pub challenge_par: usize,
    pub active_challenge_bp: Option<SandboxBlueprint>,
    pub sandbox_bp: SandboxBlueprint,
    pub sandbox_tab: SandboxTab,
    pub sandbox_tool: SandboxTool,
    pub sandbox_json_buf: String,
    pub sandbox_json_msg: Option<(String, Color32)>,
    pub share_tab: SandboxShareTab,
    pub builder_goal: String,
    pub builder_target_kind: ChallengeTargetKind,
    pub builder_target_qubit: usize,
    pub builder_src_qubit: usize,
    pub builder_par: usize,
    pub builder_inventory: BTreeMap<Placeable, u32>,
    pub verify_student_input: String,
    pub verify_student_result: Option<(String, Color32)>,
    pub qasm_import_buf: String,
    pub qasm_editor_dirty: bool,
    pub qasm_import_msg: Option<(String, Color32)>,
    pub cert_student_name: String,
    pub confirm_reset_progress: bool,

    // Visual & Audio queues
    pub particles: Vec<Particle>,
    pub shockwaves: Vec<Shockwave>,
    pub pending_sfx: Vec<SfxEvent>,

    drag_stroke: Option<DragStrokeMode>,
    drag_last_cell: Option<(usize, usize)>,
    drag_undo_pushed: bool,
    undo_stack: Vec<UndoSnapshot>,
    redo_stack: Vec<UndoSnapshot>,
}

impl ChipSim {
    pub fn new() -> Self {
        let levels = build_levels();
        let dummy_reg = QuantumRegister::from_inits(&[InitState::Zero], 4);
        let mut s = Self {
            levels,
            level_idx: 0,
            completed_levels: BTreeSet::new(),
            level_stars: BTreeMap::new(),
            seen_briefings: BTreeSet::new(),
            num_qubits: 1,
            num_cols: 6,
            init_states: vec![InitState::Zero],
            restricted_topology: false,
            couplers: Vec::new(),
            ops: Vec::new(),
            hazards: Vec::new(),
            fixed_blocks: Vec::new(),
            inventory: BTreeMap::new(),
            selected: None,
            pending_col: None,
            pending_qubits: Vec::new(),
            sim_active: false,
            paused: false,
            sim_speed: 1.0,
            sim_state: SimState::Ready,
            level_complete: false,
            pulse_frame: 0,
            pulse_col_applied: None,
            live_reg: dummy_reg.clone(),
            preview_reg: dummy_reg,
            align_preview: true,
            erase_mode: false,
            colorblind_mode: false,
            dial_angle_tenths: 450,
            bloch_trails: Vec::new(),
            fidelity_trace: Vec::new(),
            coherence_trace: Vec::new(),
            last_fidelity: 0.0,
            last_chsh_s: 2.0,
            sampled_shots: Vec::new(),
            sample_seed: 2026,
            status_msg: String::new(),
            status_color: TEXT_MUTED,
            hint_tier: 0,
            sandbox_mode: false,
            challenge_mode: false,
            challenge_title: String::new(),
            challenge_goal: String::new(),
            challenge_target: None,
            challenge_par: 4,
            active_challenge_bp: None,
            sandbox_bp: SandboxBlueprint::default(),
            sandbox_tab: SandboxTab::SingleQ,
            sandbox_tool: SandboxTool::Gate(Placeable::H),
            sandbox_json_buf: String::new(),
            sandbox_json_msg: None,
            share_tab: SandboxShareTab::ShareImport,
            builder_goal: String::new(),
            builder_target_kind: ChallengeTargetKind::FullState,
            builder_target_qubit: 0,
            builder_src_qubit: 0,
            builder_par: 2,
            builder_inventory: BTreeMap::new(),
            verify_student_input: String::new(),
            verify_student_result: None,
            qasm_import_buf: String::new(),
            qasm_editor_dirty: false,
            qasm_import_msg: None,
            cert_student_name: String::new(),
            confirm_reset_progress: false,
            particles: Vec::new(),
            shockwaves: Vec::new(),
            pending_sfx: Vec::new(),
            drag_stroke: None,
            drag_last_cell: None,
            drag_undo_pushed: false,
            undo_stack: Vec::new(),
            redo_stack: Vec::new(),
        };
        s.load_level(0);
        s
    }

    pub fn current_level(&self) -> &LevelDef {
        &self.levels[self.level_idx]
    }

    pub fn active_target(&self) -> TargetSpec {
        if self.challenge_mode {
            self.challenge_target.clone().unwrap_or(TargetSpec::Sandbox)
        } else if self.sandbox_mode {
            TargetSpec::Sandbox
        } else {
            self.current_level().target.clone()
        }
    }

    pub fn load_level(&mut self, idx: usize) {
        let idx = idx.min(self.levels.len().saturating_sub(1));
        self.level_idx = idx;
        self.sandbox_mode = false;
        self.challenge_mode = false;
        self.level_complete = self.completed_levels.contains(&idx);
        let lvl = self.levels[idx].clone();

        self.num_qubits = lvl.num_qubits;
        self.num_cols = lvl.num_cols;
        self.init_states = lvl.init_states.clone();
        self.restricted_topology = lvl.restricted_topology;
        self.couplers = lvl.couplers.clone();
        self.ops = lvl.fixed_ops.clone();
        self.hazards = lvl.hazards.clone();
        self.fixed_blocks = lvl.fixed_blocks.clone();
        self.inventory = lvl.inventory.clone();
        self.selected = Placeable::ALL
            .iter()
            .copied()
            .find(|p| self.inventory.get(p).copied().unwrap_or(0) > 0);
        self.dial_angle_tenths = match idx {
            29 => 300, // +30.0 deg for Elitzur-Vaidman 6-step Bomb Tester
            30 => 600, // +60.0 deg for QAOA MaxCut mixer
            _ => 450,
        };
        self.pending_col = None;
        self.pending_qubits.clear();
        self.hint_tier = 0;
        self.undo_stack.clear();
        self.redo_stack.clear();
        self.reset_pulse_state();
        self.status_msg = format!("GOAL: {}", lvl.goal_text);
        self.status_color = ACCENT_CYAN;
    }

    pub fn exit_sandbox(&mut self, idx: usize) {
        self.load_level(idx);
    }

    pub fn enter_sandbox(&mut self) {
        self.sandbox_mode = true;
        self.challenge_mode = false;
        self.sync_sandbox_from_bp();
        self.sync_builder_from_sandbox();
        self.undo_stack.clear();
        self.redo_stack.clear();
        self.status_msg = "SANDBOX LAB: Build any quantum circuit, inspect/import OpenQASM 3.0 [K], or share a #bp= link!".into();
        self.status_color = ACCENT_PURPLE;
    }

    pub fn sync_sandbox_from_bp(&mut self) {
        let bp = self.sandbox_bp.clone();
        self.num_qubits = bp.num_qubits.clamp(1, MAX_QUBITS);
        self.num_cols = bp.num_cols.clamp(4, MAX_COLS);
        self.init_states = bp.init_states.clone();
        self.init_states.resize(self.num_qubits, InitState::Zero);
        self.restricted_topology = bp.restricted_topology;
        self.couplers = bp.couplers.clone();
        self.ops = bp.ops.clone();
        self.hazards = bp.hazards.clone();
        self.fixed_blocks = bp.fixed_blocks.clone();
        self.pending_col = None;
        self.pending_qubits.clear();
        self.reset_pulse_state();
    }

    pub fn write_board_to_sandbox_bp(&mut self) {
        if self.sandbox_mode && !self.challenge_mode {
            self.sandbox_bp.num_qubits = self.num_qubits;
            self.sandbox_bp.num_cols = self.num_cols;
            self.sandbox_bp.init_states = self.init_states.clone();
            self.sandbox_bp.restricted_topology = self.restricted_topology;
            self.sandbox_bp.couplers = self.couplers.clone();
            self.sandbox_bp.ops = self.ops.clone();
            self.sandbox_bp.hazards = self.hazards.clone();
            self.sandbox_bp.fixed_blocks = self.fixed_blocks.clone();
        }
    }

    pub fn clear_sandbox(&mut self) {
        self.push_undo();
        self.ops.clear();
        self.hazards.clear();
        self.fixed_blocks.clear();
        self.init_states = vec![InitState::Zero; self.num_qubits];
        self.write_board_to_sandbox_bp();
        self.reset_pulse_state();
        self.status_msg = "Cleared Sandbox QPU bench.".into();
        self.status_color = ACCENT_CYAN;
    }

    pub fn resize_sandbox_grid(&mut self, new_qubits: usize, new_cols: usize) {
        if !self.sandbox_mode || self.challenge_mode {
            return;
        }
        self.push_undo();
        self.num_qubits = new_qubits.clamp(1, MAX_QUBITS);
        self.num_cols = new_cols.clamp(4, MAX_COLS);
        self.init_states.resize(self.num_qubits, InitState::Zero);
        self.ops
            .retain(|o| o.col < self.num_cols && o.active_qubits().iter().all(|&q| q < self.num_qubits));
        self.hazards
            .retain(|&(c, q, _)| c < self.num_cols && q < self.num_qubits);
        self.couplers
            .retain(|&(a, b)| a < self.num_qubits && b < self.num_qubits);
        self.write_board_to_sandbox_bp();
        self.reset_pulse_state();
    }

    pub fn load_sandbox_blueprint(&mut self, bp: SandboxBlueprint, as_challenge: bool) -> Result<(), String> {
        if bp.num_qubits == 0 || bp.num_qubits > MAX_QUBITS || bp.num_cols == 0 || bp.num_cols > MAX_COLS {
            return Err("Invalid QPU dimensions in blueprint.".into());
        }
        if as_challenge {
            self.sandbox_mode = false;
            self.challenge_mode = true;
            self.level_complete = false;
            self.active_challenge_bp = Some(bp.clone());
            self.challenge_title = format!("CHALLENGE: {}", bp.name);
            self.challenge_goal = bp
                .challenge_goal
                .clone()
                .unwrap_or_else(|| "Solve the custom instructor quantum challenge!".into());
            self.challenge_target = bp.challenge_target.clone();
            self.challenge_par = bp.challenge_par.unwrap_or(4);
            self.num_qubits = bp.num_qubits;
            self.num_cols = bp.num_cols;
            self.init_states = bp.init_states.clone();
            self.init_states.resize(self.num_qubits, InitState::Zero);
            self.restricted_topology = bp.restricted_topology;
            self.couplers = bp.couplers.clone();
            self.ops = bp
                .ops
                .iter()
                .copied()
                .map(|mut o| {
                    o.fixed = true;
                    o
                })
                .collect();
            self.hazards = bp.hazards.clone();
            self.fixed_blocks = bp.fixed_blocks.clone();
            self.inventory = bp.challenge_inventory.clone().unwrap_or_default();
            self.selected = Placeable::ALL
                .iter()
                .copied()
                .find(|p| self.inventory.get(p).copied().unwrap_or(0) > 0);
            self.undo_stack.clear();
            self.redo_stack.clear();
            self.reset_pulse_state();
            self.status_msg = format!("CHALLENGE GOAL: {}", self.challenge_goal);
            self.status_color = ACCENT_AMBER;
        } else {
            self.sandbox_bp = bp;
            self.sync_sandbox_from_bp();
            self.sync_builder_from_sandbox();
        }
        Ok(())
    }

    pub fn reset_challenge(&mut self) {
        if let Some(bp) = self.active_challenge_bp.clone() {
            let _ = self.load_sandbox_blueprint(bp, true);
        }
    }

    pub fn import_openqasm_into_sandbox(&mut self, qasm_text: &str) -> Result<(), String> {
        let bp = import_qasm_to_blueprint(qasm_text)?;
        if self.sandbox_mode && !self.challenge_mode {
            self.push_undo();
        }
        let op_count = bp.ops.len();
        let nq = bp.num_qubits;
        self.sandbox_bp = bp;
        self.sandbox_mode = true;
        self.challenge_mode = false;
        self.sync_sandbox_from_bp();
        self.sync_builder_from_sandbox();
        self.refresh_sandbox_json();
        self.status_msg = format!(
            "Imported OpenQASM circuit ({} qubit{}, {} gate{}) into Sandbox! Press SPACE or STEP [.] to trace.",
            nq,
            if nq == 1 { "" } else { "s" },
            op_count,
            if op_count == 1 { "" } else { "s" }
        );
        self.status_color = ACCENT_GREEN;
        self.pending_sfx.push(SfxEvent::Place);
        Ok(())
    }

    pub fn sync_builder_from_sandbox(&mut self) {
        self.write_board_to_sandbox_bp();
        let mut inv = BTreeMap::new();
        let mut unlocked_count = 0usize;
        for op in &self.ops {
            if !op.fixed {
                *inv.entry(op.kind).or_insert(0) += 1;
                unlocked_count += 1;
            }
        }
        self.builder_inventory = inv;
        self.builder_par = unlocked_count.max(1);
        self.builder_target_qubit = self
            .builder_target_qubit
            .min(self.num_qubits.saturating_sub(1));
        self.builder_src_qubit = self
            .builder_src_qubit
            .min(self.num_qubits.saturating_sub(1));
        if self.builder_goal.trim().is_empty() {
            self.autofill_builder_goal();
        }
    }

    pub fn autofill_builder_goal(&mut self) {
        let par = self.builder_par.max(1);
        let g_word = if par == 1 { "gate" } else { "gates" };
        self.builder_goal = match self.builder_target_kind {
            ChallengeTargetKind::FullState => format!(
                "Build a circuit reaching state {} (3-Star Par: {par} {g_word}).",
                self.preview_reg.format_ket_string(4)
            ),
            ChallengeTargetKind::SingleQubit => {
                let q = self.builder_target_qubit.min(self.num_qubits.saturating_sub(1));
                let b = self.preview_reg.qubit_bloch(q);
                format!(
                    "Prepare rail q[{q}] in the target state (P1 = {:.0}%, Par: {par} {g_word}).",
                    b.p1 * 100.0
                )
            }
            ChallengeTargetKind::BasisProb => {
                let probs = self.preview_reg.basis_probabilities();
                let best_idx = probs
                    .iter()
                    .enumerate()
                    .max_by(|a, b| a.1.partial_cmp(b.1).unwrap_or(std::cmp::Ordering::Equal))
                    .map(|(i, _)| i)
                    .unwrap_or(0);
                format!(
                    "Boost answer |{:0width$b}> to at least 95% readout probability (Par: {par} {g_word}).",
                    best_idx,
                    width = self.num_qubits
                )
            }
            ChallengeTargetKind::ChannelTransfer => {
                let sq = self.builder_src_qubit.min(self.num_qubits.saturating_sub(1));
                let dq = self.builder_target_qubit.min(self.num_qubits.saturating_sub(1));
                format!(
                    "Deliver any unknown state |psi> from q[{sq}] cleanly onto q[{dq}] (Par: {par} {g_word})."
                )
            }
        };
    }

    pub fn build_challenge_blueprint(&mut self) -> SandboxBlueprint {
        self.write_board_to_sandbox_bp();
        let mut chal = self.sandbox_bp.clone();
        let par = self.builder_par.max(1);
        let goal = if self.builder_goal.trim().is_empty() {
            format!(
                "Build a circuit reaching state {} (Par: {par} gates).",
                self.preview_reg.format_ket_string(4)
            )
        } else {
            self.builder_goal.trim().to_string()
        };

        let target = match self.builder_target_kind {
            ChallengeTargetKind::FullState => {
                let amps = self.preview_reg.representative_amplitudes();
                let terms: Vec<(usize, f64, f64)> = amps
                    .iter()
                    .enumerate()
                    .filter(|(_, c)| c.abs() > 1e-4)
                    .map(|(i, c)| (i, c.re, c.im))
                    .collect();
                TargetSpec::FullState {
                    label: format!("CHALLENGE ({par} PAR)"),
                    terms,
                    min_fidelity: 0.98,
                }
            }
            ChallengeTargetKind::SingleQubit => {
                let q = self.builder_target_qubit.min(self.num_qubits.saturating_sub(1));
                let b = self.preview_reg.qubit_bloch(q);
                let (nx, ny, nz) = if b.radius > 1e-6 {
                    (b.x / b.radius, b.y / b.radius, b.z / b.radius)
                } else {
                    (0.0, 0.0, 1.0)
                };
                let theta = nz.clamp(-1.0, 1.0).acos();
                let phi = ny.atan2(nx);
                let alpha = ((theta * 0.5).cos(), 0.0);
                let beta = ((theta * 0.5).sin() * phi.cos(), (theta * 0.5).sin() * phi.sin());
                TargetSpec::SingleQubitState {
                    label: format!("q[{q}] TARGET ({par} PAR)"),
                    qubit: q,
                    alpha,
                    beta,
                    min_fidelity: 0.98,
                }
            }
            ChallengeTargetKind::BasisProb => {
                let probs = self.preview_reg.basis_probabilities();
                let best_idx = probs
                    .iter()
                    .enumerate()
                    .max_by(|a, b| a.1.partial_cmp(b.1).unwrap_or(std::cmp::Ordering::Equal))
                    .map(|(i, _)| i)
                    .unwrap_or(0);
                TargetSpec::BasisProbability {
                    label: format!("|{:0width$b}> >=95%", best_idx, width = self.num_qubits),
                    measured_qubits: (0..self.num_qubits).collect(),
                    target_bits: best_idx,
                    min_prob: 0.95,
                }
            }
            ChallengeTargetKind::ChannelTransfer => {
                let sq = self.builder_src_qubit.min(self.num_qubits.saturating_sub(1));
                let dq = self.builder_target_qubit.min(self.num_qubits.saturating_sub(1));
                if sq < chal.init_states.len() {
                    chal.init_states[sq] = InitState::ProbePsi;
                }
                TargetSpec::ChannelTransfer {
                    label: format!("q[{sq}]->q[{dq}] |psi>"),
                    src_qubit: sq,
                    dst_qubit: dq,
                    min_fidelity: 0.98,
                }
            }
        };

        // Keep ONLY locked `[FIXED]` starter/obstacle gates on the board; unlocked gates become student work!
        chal.ops.retain(|o| o.fixed);
        let mut clean_inv = BTreeMap::new();
        for (&k, &cnt) in &self.builder_inventory {
            if cnt > 0 {
                clean_inv.insert(k, cnt);
            }
        }
        chal.challenge_inventory = Some(clean_inv);
        chal.challenge_par = Some(par);
        chal.challenge_goal = Some(goal);
        chal.challenge_target = Some(target);
        chal
    }

    /// Deterministic 4-hex-character Assignment ID uniquely identifying a `#challenge=` specification.
    pub fn challenge_fingerprint(bp: &SandboxBlueprint) -> String {
        let mut hasher = Sha256::new();
        hasher.update(b"QC-BENCH-CHAL-ID-V1:");
        hasher.update(bp.name.trim().as_bytes());
        hasher.update(format!(":{}x{}:", bp.num_qubits, bp.num_cols).as_bytes());
        if let Ok(init_j) = serde_json::to_vec(&bp.init_states) {
            hasher.update(&init_j);
        }
        if let Ok(ops_j) = serde_json::to_vec(&bp.ops) {
            hasher.update(&ops_j);
        }
        if let Ok(haz_j) = serde_json::to_vec(&bp.hazards) {
            hasher.update(&haz_j);
        }
        if let Ok(tgt_j) = serde_json::to_vec(&bp.challenge_target) {
            hasher.update(&tgt_j);
        }
        hasher.update(format!(":{}", bp.challenge_par.unwrap_or(4)).as_bytes());
        let digest = hasher.finalize();
        hex_upper(&digest[..2])
    }

    /// Tamper-evident student completion verification code (`QCC-<ID>-<STARS>S-<6HEX>`).
    pub fn compute_challenge_verification_code(
        bp: &SandboxBlueprint,
        student_name: &str,
        stars: u8,
    ) -> String {
        let chal_id = Self::challenge_fingerprint(bp);
        let norm_name = if student_name.trim().is_empty() {
            "ANONYMOUS"
        } else {
            student_name.trim()
        };
        let norm_lower = norm_name.to_ascii_lowercase();
        let clamped_stars = stars.clamp(1, 3);
        let mut hasher = Sha256::new();
        hasher.update(b"QC-BENCH-CHAL-PROOF-V1:");
        hasher.update(chal_id.as_bytes());
        hasher.update(b":");
        hasher.update(norm_lower.as_bytes());
        hasher.update(format!(":{clamped_stars}").as_bytes());
        let digest = hasher.finalize();
        format!("QCC-{chal_id}-{clamped_stars}S-{}", hex_upper(&digest[..3]))
    }

    pub fn active_challenge_verification_code(&self) -> Option<String> {
        if !self.challenge_mode || self.sim_state != SimState::Success {
            return None;
        }
        let bp = self.active_challenge_bp.as_ref()?;
        let stars = self.compute_current_stars();
        Some(Self::compute_challenge_verification_code(
            bp,
            &self.cert_student_name,
            stars,
        ))
    }

    pub fn active_challenge_receipt(&self) -> Option<String> {
        let bp = self.active_challenge_bp.as_ref()?;
        let code = self.active_challenge_verification_code()?;
        let id = Self::challenge_fingerprint(bp);
        let stars = self.compute_current_stars();
        let student = if self.cert_student_name.trim().is_empty() {
            "Anonymous"
        } else {
            self.cert_student_name.trim()
        };
        Some(format!(
            "QC Bench Verified | {} [ID: {}] | Student: {} | Stars: {}/3 ({} gates, Par {}) | Code: {}",
            bp.name,
            id,
            student,
            stars,
            self.user_placed_count(),
            self.challenge_par,
            code
        ))
    }

    /// Verifies a student-submitted receipt line or `Student Name | QCC-XXXX-XS-XXXXXX` against `bp`.
    pub fn verify_student_challenge_receipt(&mut self, bp: &SandboxBlueprint) {
        let raw = self.verify_student_input.trim();
        if raw.is_empty() {
            self.verify_student_result = Some((
                "Paste a student's verification receipt or 'Student Name | QCC-...' first.".into(),
                ACCENT_AMBER,
            ));
            return;
        }

        // Extract `QCC-...` token and student name from either full receipt or `Name | QCC-...`
        let mut found_code: Option<String> = None;
        let mut found_student: Option<String> = None;

        for part in raw.split('|') {
            let p = part.trim();
            if let Some(st) = p.strip_prefix("Student:") {
                found_student = Some(st.trim().to_string());
            } else if let Some(cd) = p.strip_prefix("Code:") {
                found_code = Some(cd.trim().to_ascii_uppercase());
            } else if p.to_ascii_uppercase().starts_with("QCC-") {
                found_code = Some(p.to_ascii_uppercase());
            } else if found_student.is_none() && !p.starts_with("QC Bench") && !p.starts_with("Stars:") {
                found_student = Some(p.to_string());
            }
        }

        if found_code.is_none() {
            for tok in raw.split_whitespace() {
                if tok.to_ascii_uppercase().starts_with("QCC-") {
                    found_code = Some(tok.trim_matches(|c: char| !c.is_ascii_alphanumeric() && c != '-').to_ascii_uppercase());
                    break;
                }
            }
        }

        let Some(code) = found_code else {
            self.verify_student_result = Some((
                "No 'QCC-XXXX-XS-XXXXXX' verification code found in input.".into(),
                ACCENT_RED,
            ));
            return;
        };

        let expected_id = Self::challenge_fingerprint(bp);
        let segs: Vec<&str> = code.split('-').collect();
        if segs.len() != 4 || segs[0] != "QCC" {
            self.verify_student_result = Some((
                format!("Malformed verification code '{code}'."),
                ACCENT_RED,
            ));
            return;
        }
        if segs[1] != expected_id {
            self.verify_student_result = Some((
                format!(
                    "Assignment ID mismatch: code is for ID '{}', but current builder assignment is ID '{expected_id}'.",
                    segs[1]
                ),
                ACCENT_RED,
            ));
            return;
        }
        let stars: u8 = segs[2]
            .strip_suffix('S')
            .and_then(|n| n.parse().ok())
            .unwrap_or(0);
        if !(1..=3).contains(&stars) {
            self.verify_student_result = Some((
                format!("Invalid star tier '{}' in verification code.", segs[2]),
                ACCENT_RED,
            ));
            return;
        }

        let student_name = found_student.unwrap_or_else(|| "Anonymous".to_string());
        let expected_code = Self::compute_challenge_verification_code(bp, &student_name, stars);
        if code == expected_code {
            self.verify_student_result = Some((
                format!(
                    "AUTHENTICATED: Valid {stars}/3 Star completion by \"{student_name}\" for Challenge ID {expected_id}!"
                ),
                ACCENT_GREEN,
            ));
            self.pending_sfx.push(SfxEvent::Success);
        } else {
            self.verify_student_result = Some((
                format!(
                    "INVALID PROOF: Code '{code}' does not match student \"{student_name}\" on Challenge ID {expected_id}."
                ),
                ACCENT_RED,
            ));
            self.pending_sfx.push(SfxEvent::Fail);
        }
    }

    pub fn refresh_sandbox_json(&mut self) {
        self.write_board_to_sandbox_bp();
        self.sandbox_json_buf = serde_json::to_string_pretty(&self.sandbox_bp).unwrap_or_default();
        self.sandbox_json_msg = None;
    }

    pub fn clone_current_level_to_sandbox(&mut self) {
        let lvl = self.current_level().clone();
        let bp = SandboxBlueprint {
            name: format!("Lab Clone — {}", lvl.title),
            num_qubits: lvl.num_qubits,
            num_cols: lvl.num_cols.max(10),
            init_states: lvl.init_states,
            restricted_topology: lvl.restricted_topology,
            couplers: lvl.couplers,
            ops: self
                .ops
                .iter()
                .copied()
                .map(|mut o| {
                    o.fixed = false;
                    o
                })
                .collect(),
            hazards: lvl.hazards,
            fixed_blocks: lvl.fixed_blocks,
            challenge_goal: None,
            challenge_inventory: None,
            challenge_target: None,
            challenge_par: None,
        };
        self.sandbox_bp = bp;
        self.enter_sandbox();
    }

    pub fn starter_sandbox_templates() -> Vec<SandboxBlueprint> {
        vec![
            SandboxBlueprint::default(),
            SandboxBlueprint {
                name: "3-Qubit GHZ Cat State".into(),
                num_qubits: 3,
                num_cols: 10,
                init_states: vec![InitState::Zero; 3],
                restricted_topology: false,
                couplers: vec![(0, 1), (1, 2)],
                ops: vec![
                    PlacedOp::single(1, Placeable::H, 0, false),
                    PlacedOp::two(2, Placeable::Cnot, 0, 1, false),
                    PlacedOp::two(3, Placeable::Cnot, 1, 2, false),
                ],
                hazards: vec![],
                fixed_blocks: vec![],
                challenge_goal: None,
                challenge_inventory: None,
                challenge_target: None,
                challenge_par: None,
            },
            SandboxBlueprint {
                name: "Quantum Teleportation (MCM)".into(),
                num_qubits: 3,
                num_cols: 10,
                init_states: vec![InitState::ProbePsi, InitState::Zero, InitState::Zero],
                restricted_topology: false,
                couplers: vec![(0, 1), (1, 2)],
                ops: vec![
                    PlacedOp::single(0, Placeable::H, 1, false),
                    PlacedOp::two(1, Placeable::Cnot, 1, 2, false),
                    PlacedOp::two(2, Placeable::Cnot, 0, 1, false),
                    PlacedOp::single(3, Placeable::H, 0, false),
                    PlacedOp::single(4, Placeable::Mcm, 0, false),
                    PlacedOp::single(4, Placeable::Mcm, 1, false),
                    PlacedOp::two(6, Placeable::CxFeed, 1, 2, false),
                    PlacedOp::two(7, Placeable::CzFeed, 0, 2, false),
                ],
                hazards: vec![],
                fixed_blocks: vec![],
                challenge_goal: None,
                challenge_inventory: None,
                challenge_target: None,
                challenge_par: None,
            },
            SandboxBlueprint {
                name: "3-Qubit QFT Rainbow Spiral".into(),
                num_qubits: 3,
                num_cols: 10,
                init_states: vec![InitState::Zero, InitState::Zero, InitState::One],
                restricted_topology: false,
                couplers: vec![(0, 1), (1, 2), (0, 2)],
                ops: vec![
                    PlacedOp::single(1, Placeable::H, 0, false),
                    PlacedOp::two(2, Placeable::Cp90, 1, 0, false),
                    PlacedOp::two(3, Placeable::Cp45, 2, 0, false),
                    PlacedOp::single(4, Placeable::H, 1, false),
                    PlacedOp::two(5, Placeable::Cp90, 2, 1, false),
                    PlacedOp::single(6, Placeable::H, 2, false),
                    PlacedOp::two(7, Placeable::Swap, 0, 2, false),
                ],
                hazards: vec![],
                fixed_blocks: vec![],
                challenge_goal: None,
                challenge_inventory: None,
                challenge_target: None,
                challenge_par: None,
            },
            SandboxBlueprint {
                name: "2-Qubit Grover Search".into(),
                num_qubits: 2,
                num_cols: 9,
                init_states: vec![InitState::Zero, InitState::Zero],
                restricted_topology: false,
                couplers: vec![(0, 1)],
                ops: vec![
                    PlacedOp::single(0, Placeable::H, 0, false),
                    PlacedOp::single(0, Placeable::H, 1, false),
                    PlacedOp::single(2, Placeable::H, 0, false),
                    PlacedOp::single(2, Placeable::H, 1, false),
                    PlacedOp::single(3, Placeable::X, 0, false),
                    PlacedOp::single(3, Placeable::X, 1, false),
                    PlacedOp::two(4, Placeable::Cz, 0, 1, false),
                    PlacedOp::single(5, Placeable::X, 0, false),
                    PlacedOp::single(5, Placeable::X, 1, false),
                    PlacedOp::single(6, Placeable::H, 0, false),
                    PlacedOp::single(6, Placeable::H, 1, false),
                ],
                hazards: vec![],
                fixed_blocks: vec![FixedBlock {
                    col: 1,
                    q_start: 0,
                    q_end: 1,
                    kind: FixedBlockKind::Grover2Q { marked: 0b10 },
                }],
                challenge_goal: None,
                challenge_inventory: None,
                challenge_target: None,
                challenge_par: None,
            },
        ]
    }

    /// Returns components relevant to the current campaign level (preserving `Placeable::ALL` order).
    pub fn active_components(&self) -> Vec<Placeable> {
        let base_inv = if self.challenge_mode {
            self.inventory.clone()
        } else {
            self.current_level().inventory.clone()
        };
        let mut out = Vec::new();
        for &p in &Placeable::ALL {
            if base_inv.contains_key(&p) || self.inventory.get(&p).copied().unwrap_or(0) > 0 {
                out.push(p);
            }
        }
        out
    }

    pub fn is_coupled(&self, qa: usize, qb: usize) -> bool {
        if !self.restricted_topology || qa == qb {
            return true;
        }
        self.couplers
            .iter()
            .any(|&(a, b)| (a == qa && b == qb) || (a == qb && b == qa))
    }

    pub fn cell_hazard(&self, col: usize, q: usize) -> Option<CellHazard> {
        self.hazards
            .iter()
            .find(|&&(c, r, _)| c == col && r == q)
            .map(|&(_, _, h)| h)
    }

    pub fn fixed_block_at(&self, col: usize, q: usize) -> Option<FixedBlock> {
        self.fixed_blocks
            .iter()
            .copied()
            .find(|b| b.col == col && q >= b.q_start && q <= b.q_end)
    }

    pub fn op_at(&self, col: usize, q: usize) -> Option<&PlacedOp> {
        self.ops.iter().find(|o| o.col == col && o.touches_qubit(q))
    }

    pub fn user_placed_count(&self) -> usize {
        self.ops.iter().filter(|o| !o.fixed).count()
    }

    pub fn circuit_depth(&self) -> usize {
        let mut used_cols = BTreeSet::new();
        for o in &self.ops {
            used_cols.insert(o.col);
        }
        for b in &self.fixed_blocks {
            used_cols.insert(b.col);
        }
        used_cols.len()
    }

    /// Computes critical-path superconducting QPU duration in nanoseconds (`0ns` for Virtual-Z)
    /// and the number of zero-duration Virtual-Z (`Z` / `RzDial`) frame updates on the chip.
    pub fn physical_schedule_ns(&self) -> (u32, usize) {
        let mut total_ns = 0u32;
        let mut virt_z_count = 0usize;
        for o in &self.ops {
            if o.kind.pulse_ns() == 0 {
                virt_z_count += 1;
            }
        }
        for c in 0..self.num_cols {
            let mut col_ns = 0u32;
            for o in self.ops.iter().filter(|o| o.col == c) {
                col_ns = col_ns.max(o.kind.pulse_ns());
            }
            if self.fixed_blocks.iter().any(|b| b.col == c) {
                col_ns = col_ns.max(180);
            }
            total_ns += col_ns;
        }
        (total_ns, virt_z_count)
    }

    fn make_single_op(&self, col: usize, kind: Placeable, q: usize, fixed: bool) -> PlacedOp {
        if kind.is_angle_dial() {
            PlacedOp::dial(col, kind, q, self.dial_angle_tenths, fixed)
        } else {
            PlacedOp::single(col, kind, q, fixed)
        }
    }

    fn push_undo(&mut self) {
        self.write_board_to_sandbox_bp();
        if self.undo_stack.len() >= MAX_UNDO {
            self.undo_stack.remove(0);
        }
        self.undo_stack.push(UndoSnapshot {
            ops: self.ops.clone(),
            inventory: self.inventory.clone(),
            sandbox_bp: self.sandbox_bp.clone(),
        });
        self.redo_stack.clear();
    }

    pub fn can_undo(&self) -> bool {
        !self.undo_stack.is_empty()
    }

    pub fn can_redo(&self) -> bool {
        !self.redo_stack.is_empty()
    }

    pub fn undo(&mut self) {
        let Some(snap) = self.undo_stack.pop() else {
            return;
        };
        self.write_board_to_sandbox_bp();
        self.redo_stack.push(UndoSnapshot {
            ops: self.ops.clone(),
            inventory: self.inventory.clone(),
            sandbox_bp: self.sandbox_bp.clone(),
        });
        self.ops = snap.ops;
        self.inventory = snap.inventory;
        if self.sandbox_mode {
            self.sandbox_bp = snap.sandbox_bp;
            self.sync_sandbox_from_bp();
        } else {
            self.reset_pulse_state();
        }
        self.pending_sfx.push(SfxEvent::Select);
    }

    pub fn redo(&mut self) {
        let Some(snap) = self.redo_stack.pop() else {
            return;
        };
        self.write_board_to_sandbox_bp();
        self.undo_stack.push(UndoSnapshot {
            ops: self.ops.clone(),
            inventory: self.inventory.clone(),
            sandbox_bp: self.sandbox_bp.clone(),
        });
        self.ops = snap.ops;
        self.inventory = snap.inventory;
        if self.sandbox_mode {
            self.sandbox_bp = snap.sandbox_bp;
            self.sync_sandbox_from_bp();
        } else {
            self.reset_pulse_state();
        }
        self.pending_sfx.push(SfxEvent::Select);
    }

    pub fn cancel_pending(&mut self) {
        self.pending_col = None;
        self.pending_qubits.clear();
    }

    /// Primary click on `(col, q)` on the QPU chip.
    pub fn click_cell(&mut self, col: usize, q: usize) {
        if col >= self.num_cols || q >= self.num_qubits {
            return;
        }
        if self.erase_mode {
            self.remove_at(col, q);
            return;
        }

        if self.sandbox_mode && !self.challenge_mode {
            match self.sandbox_tool {
                SandboxTool::CycleInit => {
                    self.push_undo();
                    self.init_states[q] = self.init_states[q].cycle_next();
                    self.write_board_to_sandbox_bp();
                    self.reset_pulse_state();
                    self.pending_sfx.push(SfxEvent::Select);
                    return;
                }
                SandboxTool::ToggleCoupler => {
                    if q + 1 < self.num_qubits {
                        self.push_undo();
                        self.restricted_topology = true;
                        if let Some(pos) = self
                            .couplers
                            .iter()
                            .position(|&(a, b)| (a == q && b == q + 1) || (a == q + 1 && b == q))
                        {
                            self.couplers.remove(pos);
                        } else {
                            self.couplers.push((q, q + 1));
                        }
                        self.write_board_to_sandbox_bp();
                        self.reset_pulse_state();
                        self.pending_sfx.push(SfxEvent::Select);
                    }
                    return;
                }
                SandboxTool::ToggleLock => {
                    if let Some(idx) = self.ops.iter().position(|o| o.col == col && o.touches_qubit(q)) {
                        self.push_undo();
                        self.ops[idx].fixed = !self.ops[idx].fixed;
                        let now_locked = self.ops[idx].fixed;
                        let gname = self.ops[idx].kind.name();
                        self.write_board_to_sandbox_bp();
                        self.sync_builder_from_sandbox();
                        self.reset_pulse_state();
                        self.status_msg = if now_locked {
                            format!("Locked {gname} [FIXED] on chip — stays pre-wired in #challenge= links!")
                        } else {
                            format!("Unlocked {gname} — returns to student inventory in #challenge= links.")
                        };
                        self.status_color = if now_locked { ACCENT_AMBER } else { ACCENT_CYAN };
                        self.pending_sfx.push(SfxEvent::Select);
                    } else {
                        self.status_msg = "Click any gate on the Sandbox chip to lock/unlock it for Educator Challenges.".into();
                        self.status_color = TEXT_MUTED;
                    }
                    return;
                }
                SandboxTool::Hazard(haz) => {
                    self.push_undo();
                    if let Some(pos) = self.hazards.iter().position(|&(c, r, _)| c == col && r == q) {
                        self.hazards.remove(pos);
                    } else {
                        self.hazards.push((col, q, haz));
                    }
                    self.write_board_to_sandbox_bp();
                    self.reset_pulse_state();
                    self.pending_sfx.push(SfxEvent::Place);
                    return;
                }
                SandboxTool::Gate(kind) => {
                    self.try_place_gate(col, q, kind, true);
                    return;
                }
            }
        }

        let Some(kind) = self.selected else {
            return;
        };
        self.try_place_gate(col, q, kind, false);
    }

    fn try_place_gate(&mut self, col: usize, q: usize, kind: Placeable, unlimited: bool) {
        if !unlimited && self.inventory.get(&kind).copied().unwrap_or(0) == 0 {
            self.status_msg = format!("No {} remaining in inventory!", kind.name());
            self.status_color = ACCENT_AMBER;
            self.pending_sfx.push(SfxEvent::Fail);
            return;
        }
        let is_classical_ctrl_click =
            matches!(kind, Placeable::CxFeed | Placeable::CzFeed | Placeable::CsFeed)
                && self.pending_qubits.is_empty();
        if (!is_classical_ctrl_click && self.cell_hazard(col, q) == Some(CellHazard::OfflineSlot))
            || self.fixed_block_at(col, q).is_some()
        {
            self.status_msg = "That QPU cell is cryo-clamped or occupied by a locked block!".into();
            self.status_color = ACCENT_RED;
            self.pending_sfx.push(SfxEvent::Fail);
            return;
        }
        if let Some(existing) = self.op_at(col, q) {
            if existing.fixed {
                self.status_msg = "Cannot overwrite a fixed hardware gate!".into();
                self.status_color = ACCENT_RED;
                self.pending_sfx.push(SfxEvent::Fail);
                return;
            }
        }

        let arity = kind.arity();
        if arity == 1 {
            self.cancel_pending();
            let op = self.make_single_op(col, kind, q, false);
            self.commit_op(op, unlimited);
            return;
        }

        // Multi-qubit anchor sequence: snap column to first click so users don't miss the column!
        let target_col = self.pending_col.unwrap_or(col);
        if (!is_classical_ctrl_click && self.cell_hazard(target_col, q) == Some(CellHazard::OfflineSlot))
            || self.fixed_block_at(target_col, q).is_some()
            || self.op_at(target_col, q).is_some_and(|o| o.fixed)
        {
            self.status_msg = "Target rail is clamped or locked in that column!".into();
            self.status_color = ACCENT_RED;
            self.cancel_pending();
            self.pending_sfx.push(SfxEvent::Fail);
            return;
        }

        if self.pending_qubits.contains(&q) {
            // Clicking the same anchor rail cancels the pending selection
            self.cancel_pending();
            self.pending_sfx.push(SfxEvent::Select);
            return;
        }

        self.pending_col = Some(target_col);
        self.pending_qubits.push(q);

        if self.pending_qubits.len() < arity {
            let step = self.pending_qubits.len() + 1;
            self.status_msg = format!(
                "{}: Anchor {} locked on q[{}] — click rail {} to complete (ESC to cancel).",
                kind.name(),
                self.pending_qubits.len(),
                q,
                step
            );
            self.status_color = kind.color();
            self.pending_sfx.push(SfxEvent::Select);
            return;
        }

        let qs = self.pending_qubits.clone();
        self.cancel_pending();

        if arity == 2 {
            if kind.requires_coupler() && !self.is_coupled(qs[0], qs[1]) {
                self.status_msg = format!(
                    "No physical coupler between q[{}] and q[{}]! Route across coupled neighbors with SWAP.",
                    qs[0], qs[1]
                );
                self.status_color = ACCENT_RED;
                self.pending_sfx.push(SfxEvent::Fail);
                return;
            }
            self.commit_op(PlacedOp::two(target_col, kind, qs[0], qs[1], false), unlimited);
        } else {
            self.commit_op(
                PlacedOp::three(target_col, kind, qs[0], qs[1], qs[2], false),
                unlimited,
            );
        }
    }

    pub fn commit_op(&mut self, op: PlacedOp, unlimited: bool) {
        self.push_undo();
        // Refund & remove any non-fixed ops in `op.col` overlapping `op.active_qubits()`
        let mut idx = 0;
        while idx < self.ops.len() {
            let overlap = !self.ops[idx].fixed
                && self.ops[idx].col == op.col
                && self.ops[idx]
                    .active_qubits()
                    .iter()
                    .any(|&rq| op.touches_qubit(rq));
            if overlap {
                let removed = self.ops.remove(idx);
                if !unlimited {
                    *self.inventory.entry(removed.kind).or_insert(0) += 1;
                }
            } else {
                idx += 1;
            }
        }

        if !unlimited {
            if let Some(cnt) = self.inventory.get_mut(&op.kind) {
                *cnt = cnt.saturating_sub(1);
            }
        }
        self.ops.push(op);

        // Auto-expand Sandbox columns when placing on the rightmost column
        if self.sandbox_mode && !self.challenge_mode && op.col + 1 >= self.num_cols && self.num_cols < MAX_COLS {
            self.num_cols += 2;
        }

        // Auto-advance selection if current campaign item hit 0
        if !unlimited && self.inventory.get(&op.kind).copied().unwrap_or(0) == 0 {
            if let Some(next) = self
                .active_components()
                .into_iter()
                .find(|p| self.inventory.get(p).copied().unwrap_or(0) > 0)
            {
                self.selected = Some(next);
            }
        }

        self.write_board_to_sandbox_bp();
        self.reset_pulse_state();
        self.pending_sfx.push(SfxEvent::Place);
    }

    pub fn remove_at(&mut self, col: usize, q: usize) {
        self.cancel_pending();
        if let Some(pos) = self
            .ops
            .iter()
            .position(|o| !o.fixed && o.col == col && o.touches_qubit(q))
        {
            self.push_undo();
            let removed = self.ops.remove(pos);
            if !self.sandbox_mode || self.challenge_mode {
                *self.inventory.entry(removed.kind).or_insert(0) += 1;
                if self.selected.is_none() {
                    self.selected = Some(removed.kind);
                }
            }
            self.write_board_to_sandbox_bp();
            self.reset_pulse_state();
            self.pending_sfx.push(SfxEvent::Remove);
            return;
        }
        if self.sandbox_mode && !self.challenge_mode {
            if let Some(pos) = self.hazards.iter().position(|&(c, r, _)| c == col && r == q) {
                self.push_undo();
                self.hazards.remove(pos);
                self.write_board_to_sandbox_bp();
                self.reset_pulse_state();
                self.pending_sfx.push(SfxEvent::Remove);
                return;
            }
            if self.ops.iter().any(|o| o.fixed && o.col == col && o.touches_qubit(q)) {
                self.status_msg =
                    "Gate is locked [FIXED] — select 'Lock/Unlock Gate' in QPU CRYO tab to unlock it.".into();
                self.status_color = ACCENT_AMBER;
            }
        }
    }

    pub fn active_drag_mode_for_primary(&self, start_col: usize, start_q: usize) -> Option<DragStrokeMode> {
        if self.erase_mode {
            return Some(DragStrokeMode::Erase);
        }
        if self.sandbox_mode && !self.challenge_mode {
            return match self.sandbox_tool {
                SandboxTool::Gate(kind) if kind.arity() == 1 => Some(DragStrokeMode::PlaceGate(kind)),
                SandboxTool::Hazard(haz) => {
                    if self.cell_hazard(start_col, start_q) == Some(haz) {
                        Some(DragStrokeMode::EraseHazard)
                    } else {
                        Some(DragStrokeMode::PaintHazard(haz))
                    }
                }
                _ => None,
            };
        }
        if self.pending_col.is_none() {
            if let Some(kind) = self.selected {
                if kind.arity() == 1 {
                    return Some(DragStrokeMode::PlaceGate(kind));
                }
            }
        }
        None
    }

    pub fn is_dragging_stroke(&self) -> bool {
        self.drag_stroke.is_some()
    }

    pub fn current_drag_stroke(&self) -> Option<DragStrokeMode> {
        self.drag_stroke
    }

    pub fn end_drag_stroke(&mut self) {
        self.drag_stroke = None;
        self.drag_last_cell = None;
        self.drag_undo_pushed = false;
    }

    fn ensure_drag_undo(&mut self) {
        if !self.drag_undo_pushed {
            self.push_undo();
            self.drag_undo_pushed = true;
        }
    }

    /// Applies a click-and-drag brush stroke across `(col, q)` with single-step Undo grouping!
    pub fn apply_drag_cell(&mut self, col: usize, q: usize, mode: DragStrokeMode) {
        if col >= self.num_cols || q >= self.num_qubits {
            return;
        }
        if self.drag_stroke != Some(mode) {
            self.drag_stroke = Some(mode);
            self.drag_last_cell = None;
            self.drag_undo_pushed = false;
        }
        if self.drag_last_cell == Some((col, q)) {
            return;
        }
        self.drag_last_cell = Some((col, q));

        match mode {
            DragStrokeMode::Erase => {
                self.cancel_pending();
                if let Some(pos) = self
                    .ops
                    .iter()
                    .position(|o| !o.fixed && o.col == col && o.touches_qubit(q))
                {
                    self.ensure_drag_undo();
                    let removed = self.ops.remove(pos);
                    if !self.sandbox_mode || self.challenge_mode {
                        *self.inventory.entry(removed.kind).or_insert(0) += 1;
                        if self.selected.is_none() {
                            self.selected = Some(removed.kind);
                        }
                    }
                    self.write_board_to_sandbox_bp();
                    self.reset_pulse_state();
                    self.pending_sfx.push(SfxEvent::Remove);
                    return;
                }
                if self.sandbox_mode && !self.challenge_mode {
                    if let Some(pos) = self.hazards.iter().position(|&(c, r, _)| c == col && r == q) {
                        self.ensure_drag_undo();
                        self.hazards.remove(pos);
                        self.write_board_to_sandbox_bp();
                        self.reset_pulse_state();
                        self.pending_sfx.push(SfxEvent::Remove);
                    }
                }
            }
            DragStrokeMode::PaintHazard(haz) => {
                if !self.sandbox_mode || self.challenge_mode {
                    return;
                }
                if self.cell_hazard(col, q) == Some(haz) {
                    return;
                }
                self.ensure_drag_undo();
                self.hazards.retain(|&(c, r, _)| !(c == col && r == q));
                self.hazards.push((col, q, haz));
                self.write_board_to_sandbox_bp();
                self.reset_pulse_state();
                self.pending_sfx.push(SfxEvent::Place);
            }
            DragStrokeMode::EraseHazard => {
                if !self.sandbox_mode || self.challenge_mode {
                    return;
                }
                if let Some(pos) = self.hazards.iter().position(|&(c, r, _)| c == col && r == q) {
                    self.ensure_drag_undo();
                    self.hazards.remove(pos);
                    self.write_board_to_sandbox_bp();
                    self.reset_pulse_state();
                    self.pending_sfx.push(SfxEvent::Remove);
                }
            }
            DragStrokeMode::PlaceGate(kind) => {
                if kind.arity() != 1 {
                    return;
                }
                let unlimited = self.sandbox_mode && !self.challenge_mode;
                if self.op_at(col, q).is_some_and(|existing| {
                    !existing.fixed
                        && existing.kind == kind
                        && (!kind.is_angle_dial() || existing.angle_tenths == self.dial_angle_tenths)
                }) {
                    return;
                }
                if !unlimited && self.inventory.get(&kind).copied().unwrap_or(0) == 0 {
                    if !self.drag_undo_pushed {
                        self.status_msg = format!("No {} remaining in inventory!", kind.name());
                        self.status_color = ACCENT_AMBER;
                        self.pending_sfx.push(SfxEvent::Fail);
                    }
                    return;
                }
                if self.cell_hazard(col, q) == Some(CellHazard::OfflineSlot)
                    || self.fixed_block_at(col, q).is_some()
                    || self.op_at(col, q).is_some_and(|o| o.fixed)
                {
                    if !self.drag_undo_pushed {
                        self.status_msg = "That QPU cell is clamped or occupied by a locked gate!".into();
                        self.status_color = ACCENT_RED;
                        self.pending_sfx.push(SfxEvent::Fail);
                    }
                    return;
                }

                self.cancel_pending();
                self.ensure_drag_undo();

                let mut idx = 0;
                while idx < self.ops.len() {
                    if !self.ops[idx].fixed && self.ops[idx].col == col && self.ops[idx].touches_qubit(q) {
                        let removed = self.ops.remove(idx);
                        if !unlimited {
                            *self.inventory.entry(removed.kind).or_insert(0) += 1;
                        }
                    } else {
                        idx += 1;
                    }
                }
                if !unlimited {
                    if let Some(cnt) = self.inventory.get_mut(&kind) {
                        *cnt = cnt.saturating_sub(1);
                    }
                }
                let new_op = self.make_single_op(col, kind, q, false);
                self.ops.push(new_op);
                if unlimited && col + 1 >= self.num_cols && self.num_cols < MAX_COLS {
                    self.num_cols += 2;
                }
                if !unlimited && self.inventory.get(&kind).copied().unwrap_or(0) == 0 {
                    if let Some(next) = self
                        .active_components()
                        .into_iter()
                        .find(|p| self.inventory.get(p).copied().unwrap_or(0) > 0)
                    {
                        self.selected = Some(next);
                    }
                }
                self.write_board_to_sandbox_bp();
                self.reset_pulse_state();
                self.pending_sfx.push(SfxEvent::Place);
            }
        }
    }

    pub fn reset_pulse_state(&mut self) {
        self.sim_active = false;
        self.paused = false;
        self.sim_state = SimState::Ready;
        self.pulse_frame = 0;
        self.pulse_col_applied = None;
        self.qasm_editor_dirty = false;
        self.live_reg = QuantumRegister::from_inits(&self.init_states, 4);
        self.recompute_preview();
    }

    /// Executes column `col` onto `reg`, optionally spawning visual FX & audio events.
    fn execute_column_on(&mut self, col: usize, reg: &mut QuantumRegister, fault_case: usize, emit_fx: bool) {
        let blocks: Vec<FixedBlock> = self
            .fixed_blocks
            .iter()
            .copied()
            .filter(|b| b.col == col)
            .collect();
        for blk in &blocks {
            reg.apply_fixed_block(blk, fault_case);
            if emit_fx {
                let mid_q = (blk.q_start + blk.q_end) as f32 * 0.5;
                self.spawn_burst(col as f32, mid_q, ACCENT_PURPLE, 12);
                self.pending_sfx.push(SfxEvent::Oracle);
            }
        }

        let mut col_ops: Vec<PlacedOp> = self.ops.iter().copied().filter(|o| o.col == col).collect();
        col_ops.sort_by_key(|o| o.qubits[0]);
        for op in &col_ops {
            reg.apply_placed_op(op);
            if emit_fx {
                let col_fx = op.kind.color();
                self.spawn_burst(col as f32, op.qubits[0] as f32, col_fx, 8);
                let sfx = match op.kind {
                    Placeable::Cnot | Placeable::Cz | Placeable::Ccx => SfxEvent::Entangle,
                    Placeable::S
                    | Placeable::Sdg
                    | Placeable::T
                    | Placeable::Tdg
                    | Placeable::Z
                    | Placeable::RzDial
                    | Placeable::Cp90
                    | Placeable::CpM90
                    | Placeable::Cp45
                    | Placeable::CpM45 => SfxEvent::Phase,
                    Placeable::Swap | Placeable::Cswap => SfxEvent::Swap,
                    Placeable::Echo | Placeable::Drag | Placeable::Isol => SfxEvent::Echo,
                    Placeable::Mcm | Placeable::CxFeed | Placeable::CzFeed | Placeable::CsFeed => {
                        SfxEvent::Readout
                    }
                    _ => SfxEvent::Gate1Q,
                };
                self.pending_sfx.push(sfx);
            }
        }

        let col_hazards: Vec<(usize, CellHazard)> = self
            .hazards
            .iter()
            .filter(|&&(c, _, _)| c == col)
            .map(|&(_, q, h)| (q, h))
            .collect();
        for (q, haz) in col_hazards {
            let has_gate = col_ops.iter().any(|o| o.touches_qubit(q) && o.kind.pulse_ns() > 0);
            reg.apply_hazard(q, haz, has_gate);
            if emit_fx && haz != CellHazard::OfflineSlot {
                self.spawn_burst(col as f32, q as f32, haz.color(), 6);
                self.pending_sfx.push(SfxEvent::Hazard);
            }
        }

        let idle_loss = if self.sandbox_mode || self.challenge_mode {
            0.0
        } else {
            self.current_level().idle_t1_loss
        };
        if idle_loss > 0.0 && (!col_ops.is_empty() || !blocks.is_empty()) {
            reg.coherence *= (1.0 - idle_loss).max(0.0);
        }
    }

    fn spawn_burst(&mut self, col_f: f32, q_f: f32, color: Color32, count: usize) {
        self.shockwaves.push(Shockwave {
            col: col_f,
            q: q_f,
            radius: 6.0,
            alpha: 0.9,
            color,
        });
        for i in 0..count {
            let ang = (i as f32 / count as f32) * std::f32::consts::TAU;
            self.particles.push(Particle {
                x: col_f,
                y: q_f,
                vx: ang.cos() * 1.4,
                vy: ang.sin() * 1.4,
                life: 1.0,
                color,
            });
        }
    }

    /// Recomputes full end-to-end preview register, per-column Bloch trails, fidelity trace, and shot histogram.
    pub fn recompute_preview(&mut self) {
        let mut reg = QuantumRegister::from_inits(&self.init_states, 4);
        let target = self.active_target();
        let mut f_trace = Vec::with_capacity(self.num_cols + 1);
        let mut c_trace = Vec::with_capacity(self.num_cols + 1);
        let mut trails: Vec<Vec<(f32, f32, f32)>> = (0..self.num_qubits)
            .map(|_| Vec::with_capacity(self.num_cols + 1))
            .collect();

        for (q, tr) in trails.iter_mut().enumerate() {
            let b = reg.qubit_bloch(q);
            tr.push((b.x as f32, b.y as f32, b.z as f32));
        }
        f_trace.push(self.instant_metric_for_reg(&reg, &target) as f32);
        c_trace.push(reg.coherence as f32);

        for c in 0..self.num_cols {
            self.execute_column_on(c, &mut reg, 0, false);
            for (q, tr) in trails.iter_mut().enumerate() {
                let b = reg.qubit_bloch(q);
                tr.push((b.x as f32, b.y as f32, b.z as f32));
            }
            f_trace.push(self.instant_metric_for_reg(&reg, &target) as f32);
            c_trace.push(reg.coherence as f32);
        }

        let (s_val, _) = compute_chsh_s(&reg);
        self.last_chsh_s = s_val;
        self.sampled_shots = reg.sample_shots(1024, self.sample_seed);
        self.preview_reg = reg;
        self.bloch_trails = trails;
        self.fidelity_trace = f_trace;
        self.coherence_trace = c_trace;
    }

    /// Breadcrumb trail slice `(bx, by, bz)` for qubit `q` matching the currently displayed register!
    pub fn displayed_bloch_trail(&self, q: usize) -> &[(f32, f32, f32)] {
        let Some(full) = self.bloch_trails.get(q) else {
            return &[];
        };
        if self.sim_active {
            let upto = match self.pulse_col_applied {
                None => 1,
                Some(c) => (c + 2).min(full.len()),
            };
            &full[..upto]
        } else if self.sim_state == SimState::Success
            || self.sim_state == SimState::Failed
            || self.align_preview
        {
            full.as_slice()
        } else {
            &full[..full.len().min(1)]
        }
    }

    /// Active quantum register to display in scopes & Bloch array.
    pub fn displayed_register(&self) -> &QuantumRegister {
        if self.sim_active || self.sim_state == SimState::Success || self.sim_state == SimState::Failed {
            &self.live_reg
        } else if self.align_preview {
            &self.preview_reg
        } else {
            &self.live_reg
        }
    }

    pub fn resample_1024_shots(&mut self) {
        self.sample_seed = self.sample_seed.wrapping_add(7919);
        let reg = self.displayed_register().clone();
        self.sampled_shots = reg.sample_shots(1024, self.sample_seed);
        self.pending_sfx.push(SfxEvent::Select);
    }

    pub fn export_current_qasm(&self) -> String {
        let title = if self.sandbox_mode {
            &self.sandbox_bp.name
        } else if self.challenge_mode {
            &self.challenge_title
        } else {
            self.current_level().title
        };
        export_openqasm3(
            title,
            self.num_qubits,
            self.num_cols,
            &self.init_states,
            &self.ops,
            &self.fixed_blocks,
        )
    }

    pub fn fire_pulse(&mut self) {
        self.cancel_pending();
        self.sim_active = true;
        self.paused = false;
        self.sim_state = SimState::Running;
        self.pulse_frame = 0;
        self.pulse_col_applied = None;
        self.live_reg = QuantumRegister::from_inits(&self.init_states, 4);
        self.pending_sfx.push(SfxEvent::Fire);
    }

    /// Advances exactly one `+10ns` column while paused (auto-starts paused if Ready!).
    pub fn step_one_column(&mut self) {
        self.cancel_pending();
        if !self.sim_active {
            self.sim_active = true;
            self.paused = true;
            self.sim_state = SimState::Running;
            self.pulse_frame = 0;
            self.pulse_col_applied = None;
            self.live_reg = QuantumRegister::from_inits(&self.init_states, 4);
        }
        self.paused = true;
        let next_col = match self.pulse_col_applied {
            None => 0,
            Some(c) => c + 1,
        };
        if next_col < self.num_cols {
            self.pulse_frame = (next_col as u32) * FRAMES_PER_COL + FRAMES_PER_COL / 2;
            let mut reg = self.live_reg.clone();
            self.execute_column_on(next_col, &mut reg, 0, true);
            self.live_reg = reg;
            self.pulse_col_applied = Some(next_col);
            self.status_msg = format!(
                "STEP T+{:03}ns (Col {}): |psi> = {}",
                (next_col + 1) * 10,
                next_col,
                self.live_reg.format_ket_string(4)
            );
            self.status_color = ACCENT_CYAN;
        } else {
            self.finish_and_verify();
        }
    }

    pub fn step_frame(&mut self) {
        // Animate particles & shockwaves even while paused
        for p in &mut self.particles {
            p.x += p.vx * 0.04;
            p.y += p.vy * 0.04;
            p.life -= 0.045;
        }
        self.particles.retain(|p| p.life > 0.0);
        for sw in &mut self.shockwaves {
            sw.radius += 1.9;
            sw.alpha -= 0.045;
        }
        self.shockwaves.retain(|sw| sw.alpha > 0.0);

        if !self.sim_active || self.paused {
            return;
        }

        let col = (self.pulse_frame / FRAMES_PER_COL) as usize;
        let sub = self.pulse_frame % FRAMES_PER_COL;
        if col < self.num_cols && sub == FRAMES_PER_COL / 2 && self.pulse_col_applied != Some(col) {
            let mut reg = self.live_reg.clone();
            self.execute_column_on(col, &mut reg, 0, true);
            self.live_reg = reg;
            self.pulse_col_applied = Some(col);
        }

        self.pulse_frame += 1;
        if self.pulse_frame >= (self.num_cols as u32) * FRAMES_PER_COL + 4 {
            self.finish_and_verify();
        }
    }

    /// Current pulse wavefront X position in column units `[0.0 .. num_cols]`.
    pub fn wavefront_col_pos(&self) -> Option<f32> {
        if !self.sim_active {
            return None;
        }
        Some((self.pulse_frame as f32) / (FRAMES_PER_COL as f32))
    }

    /// Simulates the empty dud-crate reference run (without `PhaseBomb` sensors) for Level 29.
    fn dud_crate_p1(&self, qubit: usize) -> f64 {
        let mut reg = QuantumRegister::from_inits(&self.init_states, 0);
        for c in 0..self.num_cols {
            for blk in self.fixed_blocks.iter().filter(|b| b.col == c) {
                reg.apply_fixed_block(blk, 0);
            }
            let mut col_ops: Vec<PlacedOp> = self.ops.iter().copied().filter(|o| o.col == c).collect();
            col_ops.sort_by_key(|o| o.qubits[0]);
            for op in &col_ops {
                reg.apply_placed_op(op);
            }
            for &(hc, hq, haz) in &self.hazards {
                if hc == c && haz != CellHazard::PhaseBomb {
                    let has_gate = col_ops.iter().any(|o| o.touches_qubit(hq) && o.kind.pulse_ns() > 0);
                    reg.apply_hazard(hq, haz, has_gate);
                }
            }
        }
        reg.qubit_bloch(qubit).p1
    }

    fn instant_metric_for_reg(&self, reg: &QuantumRegister, target: &TargetSpec) -> f64 {
        match target {
            TargetSpec::FullState { terms, .. } => reg.fidelity_with_full_state(terms),
            TargetSpec::SingleQubitState { qubit, alpha, beta, .. } => reg.fidelity_with_single_qubit(
                *qubit,
                Complex::new(alpha.0, alpha.1),
                Complex::new(beta.0, beta.1),
            ),
            TargetSpec::BasisProbability {
                measured_qubits,
                target_bits,
                ..
            } => reg.subregister_probability(measured_qubits, *target_bits),
            TargetSpec::ChannelTransfer { dst_qubit, .. } => {
                let ref_reg = QuantumRegister::from_inits(&[InitState::ProbePsi], 4);
                let ref_amps = ref_reg.representative_amplitudes();
                reg.fidelity_with_single_qubit(*dst_qubit, ref_amps[0], ref_amps[1])
            }
            TargetSpec::ChshGame { .. } => compute_chsh_s(reg).1,
            TargetSpec::ShorPeriod4Spectrum { counting_qubits, .. } => {
                let mut even_p = 0.0;
                for k in [0usize, 2, 4, 6] {
                    even_p += reg.subregister_probability(counting_qubits, k);
                }
                even_p
            }
            TargetSpec::SwapTest { ancilla_qubit, .. } => {
                reg.subregister_probability(&[*ancilla_qubit], 0)
            }
            TargetSpec::SubregisterBellPair { qa, qb, .. } => reg.fidelity_with_bell_pair(*qa, *qb),
            TargetSpec::ErrorDetect422 { .. } => {
                // Live preview tracks clean decoding back to |+>|1>|0>|0> = (|0100> + |1100>)/sqrt(2)
                reg.fidelity_with_full_state(&[(0b0100, 1.0, 0.0), (0b1100, 1.0, 0.0)])
            }
            TargetSpec::BombTester { qubit, .. } => {
                let dud_p1 = self.dud_crate_p1(*qubit);
                let p0 = (1.0 - reg.qubit_bloch(*qubit).p1).clamp(0.0, 1.0);
                let safe_p0 = (1.0 - reg.bomb_exploded_prob) * p0;
                (dud_p1 * safe_p0).clamp(0.0, 1.0)
            }
            TargetSpec::BasisSubsetProbability {
                measured_qubits,
                target_bitstrings,
                ..
            } => target_bitstrings
                .iter()
                .map(|&bits| reg.subregister_probability(measured_qubits, bits))
                .sum::<f64>()
                .clamp(0.0, 1.0),
            TargetSpec::MagicStateInjection { data_qubit, .. } => {
                let mut ref_reg = QuantumRegister::from_inits(&[InitState::ProbePsi], 4);
                ref_reg.apply_phase(0, std::f64::consts::FRAC_PI_4);
                let ref_amps = ref_reg.representative_amplitudes();
                reg.fidelity_with_single_qubit(*data_qubit, ref_amps[0], ref_amps[1])
            }
            TargetSpec::LogicalGate422 { expected_terms, .. } => {
                reg.fidelity_with_full_state(expected_terms)
            }
            TargetSpec::Sandbox => reg.coherence,
        }
    }

    /// Runs complete mathematical & fault-branch verification of the active bench!
    pub fn evaluate_solution(&mut self) -> (bool, f64, String) {
        let target = self.active_target();
        match target {
            TargetSpec::Sandbox => {
                let ket = self.live_reg.format_ket_string(4);
                (true, self.live_reg.coherence, format!("Sandbox Pulse Complete: {ket}"))
            }
            TargetSpec::FullState {
                terms, min_fidelity, ..
            } => {
                let fid = self.live_reg.fidelity_with_full_state(&terms);
                let ok = fid >= min_fidelity;
                let msg = if ok {
                    format!("SOLVED! Goal match score: {:.1}% (needed {:.0}%+).", fid * 100.0, min_fidelity * 100.0)
                } else if self.live_reg.coherence < 0.90 {
                    format!(
                        "CHIP NOISE ({:.1}% match, {:.0}% signal health) — add ECH / DRG / ISO shields!",
                        fid * 100.0,
                        self.live_reg.coherence * 100.0
                    )
                } else {
                    format!(
                        "Not quite yet: {:.1}% match (need {:.0}%+). Check the bars & globe below, or click HINT [I]!",
                        fid * 100.0,
                        min_fidelity * 100.0
                    )
                };
                (ok, fid, msg)
            }
            TargetSpec::SingleQubitState {
                qubit,
                alpha,
                beta,
                min_fidelity,
                ..
            } => {
                let fid = self.live_reg.fidelity_with_single_qubit(
                    qubit,
                    Complex::new(alpha.0, alpha.1),
                    Complex::new(beta.0, beta.1),
                );
                let ok = fid >= min_fidelity;
                (
                    ok,
                    fid,
                    format!("Rail q[{qubit}] fidelity: {:.1}% (need >= {:.0}%).", fid * 100.0, min_fidelity * 100.0),
                )
            }
            TargetSpec::BasisProbability {
                measured_qubits,
                target_bits,
                min_prob,
                ..
            } => {
                let prob = self.live_reg.subregister_probability(&measured_qubits, target_bits);
                let ok = prob >= min_prob;
                let width = measured_qubits.len();
                let msg = if ok {
                    format!(
                        "SOLVED! Answer |{:0width$b}> came out {:.1}% of the time!",
                        target_bits,
                        prob * 100.0
                    )
                } else {
                    format!(
                        "Answer |{:0width$b}> is only coming out {:.1}% of the time (need {:.0}%+).",
                        target_bits,
                        prob * 100.0,
                        min_prob * 100.0
                    )
                };
                (ok, prob, msg)
            }
            TargetSpec::ChannelTransfer {
                src_qubit,
                dst_qubit,
                min_fidelity,
                ..
            } => {
                let has_qec_fault = self.fixed_blocks.iter().any(|b| {
                    matches!(
                        b.kind,
                        FixedBlockKind::BitFlipFault3Q | FixedBlockKind::PhaseFlipFault3Q
                    )
                });
                let fault_cases = if has_qec_fault { 4 } else { 1 };
                let mut worst_fid = 1.0_f64;
                let mut worst_desc = String::new();

                for probe in 0..4 {
                    let ref_reg = QuantumRegister::from_inits(&[InitState::ProbePsi], probe);
                    let ref_amps = ref_reg.representative_amplitudes();

                    for f_case in 0..fault_cases {
                        let mut test_inits = self.init_states.clone();
                        if src_qubit < test_inits.len() {
                            test_inits[src_qubit] = InitState::ProbePsi;
                        }
                        let mut reg = QuantumRegister::from_inits(&test_inits, probe);
                        for c in 0..self.num_cols {
                            self.execute_column_on(c, &mut reg, f_case, false);
                        }
                        let fid = reg.fidelity_with_single_qubit(dst_qubit, ref_amps[0], ref_amps[1]);
                        if fid < worst_fid {
                            worst_fid = fid;
                            let p_name = ["|0>", "|1>", "|+>", "|+i>"][probe];
                            let f_name = ["No-Fault", "Fault q[0]", "Fault q[1]", "Fault q[2]"][f_case];
                            worst_desc = format!("probe {p_name} ({f_name})");
                        }
                    }
                }
                let ok = worst_fid >= min_fidelity;
                let msg = if ok {
                    if has_qec_fault {
                        format!(
                            "ERROR CORRECTION SOLVED! {:.1}% match across every test state and every possible glitch!",
                            worst_fid * 100.0
                        )
                    } else {
                        format!(
                            "STATE TRANSFER SOLVED! |psi> arrived cleanly on q[{dst_qubit}] ({:.1}% match)!",
                            worst_fid * 100.0
                        )
                    }
                } else {
                    format!(
                        "Test state {worst_desc} only reached {:.1}% match on q[{dst_qubit}] (need {:.0}%+).",
                        worst_fid * 100.0,
                        min_fidelity * 100.0
                    )
                };
                (ok, worst_fid, msg)
            }
            TargetSpec::ChshGame { min_win_prob, .. } => {
                let (s_val, win_p) = compute_chsh_s(&self.live_reg);
                self.last_chsh_s = s_val;
                let ok = win_p >= min_win_prob;
                let msg = if ok {
                    format!(
                        "GAME WON! Quantum score S = {s_val:.3} > 2.00  |  Win Rate {:.1}% (beats the 75% normal limit)!",
                        win_p * 100.0
                    )
                } else {
                    format!(
                        "Win Rate is {:.1}% (score S = {s_val:.3}) — need {:.0}%+! Link (q0,q1) AND tilt q1 by 45 deg (Ry)!",
                        win_p * 100.0,
                        min_win_prob * 100.0
                    )
                };
                (ok, win_p, msg)
            }
            TargetSpec::ShorPeriod4Spectrum {
                counting_qubits,
                min_prob,
                ..
            } => {
                let mut even_p = 0.0;
                for k in [0usize, 2, 4, 6] {
                    even_p += self.live_reg.subregister_probability(&counting_qubits, k);
                }
                let ok = even_p >= min_prob;
                (
                    ok,
                    even_p,
                    format!("Rhythm peaks match: {:.1}%.", even_p * 100.0),
                )
            }
            TargetSpec::SwapTest { ancilla_qubit, .. } => {
                // Run A: Identical states |+>|+> -> require P(ancilla == 0) >= 0.99
                let mut reg_same = QuantumRegister::from_inits(
                    &[InitState::Zero, InitState::Plus, InitState::Plus],
                    0,
                );
                for c in 0..self.num_cols {
                    self.execute_column_on(c, &mut reg_same, 0, false);
                }
                let p0_same = reg_same.subregister_probability(&[ancilla_qubit], 0);

                // Run B: Orthogonal states |0>|1> -> require 0.45 <= P(ancilla == 0) <= 0.55
                let mut reg_orth = QuantumRegister::from_inits(
                    &[InitState::Zero, InitState::Zero, InitState::One],
                    0,
                );
                for c in 0..self.num_cols {
                    self.execute_column_on(c, &mut reg_orth, 0, false);
                }
                let p0_orth = reg_orth.subregister_probability(&[ancilla_qubit], 0);

                // Run C: Also verify states weren't trivially destroyed when identical (|0>|0> stays |0>|0>)
                let mut reg_zz = QuantumRegister::from_inits(
                    &[InitState::Zero, InitState::Zero, InitState::Zero],
                    0,
                );
                for c in 0..self.num_cols {
                    self.execute_column_on(c, &mut reg_zz, 0, false);
                }
                let p0_zz = reg_zz.subregister_probability(&[ancilla_qubit], 0);

                let orth_ok = (0.45..=0.55).contains(&p0_orth);
                let ok = p0_same >= 0.99 && p0_zz >= 0.99 && orth_ok;
                let score = if ok { 1.0 } else { p0_same * (1.0 - (p0_orth - 0.5).abs()) };
                let msg = if ok {
                    format!(
                        "FINGERPRINT CHECK SOLVED! Matching qubits gave 0 {:.0}% of the time; opposites gave 0 {:.1}%!",
                        p0_same * 100.0,
                        p0_orth * 100.0
                    )
                } else {
                    format!(
                        "Not quite yet: matching qubits gave 0 {:.0}% (need 100%), opposites gave 0 {:.0}% (need 50%).",
                        p0_same * 100.0,
                        p0_orth * 100.0
                    )
                };
                (ok, score, msg)
            }
            TargetSpec::SubregisterBellPair {
                qa,
                qb,
                min_fidelity,
                ..
            } => {
                let fid = self.live_reg.fidelity_with_bell_pair(qa, qb);
                let ok = fid >= min_fidelity;
                let msg = if ok {
                    format!(
                        "ENTANGLEMENT SWAPPED! Outer rails q[{qa}] & q[{qb}] locked into |Phi+> ({:.1}% match across all 4 branches)!",
                        fid * 100.0
                    )
                } else {
                    format!(
                        "Outer rails q[{qa}] & q[{qb}] |Phi+> match is {:.1}% (need {:.0}%+) — measure (q1,q2) AND wire both c->X & c->Z to q[{qb}]!",
                        fid * 100.0,
                        min_fidelity * 100.0
                    )
                };
                (ok, fid, msg)
            }
            TargetSpec::ErrorDetect422 { min_fidelity, .. } => {
                // 1) Verify clean no-glitch recovery across 3 distinct 2-qubit logical inputs on (q[0], q[1])
                let probes = [
                    [InitState::Plus, InitState::One, InitState::Zero, InitState::Zero],
                    [InitState::One, InitState::Plus, InitState::Zero, InitState::Zero],
                    [InitState::PlusI, InitState::Minus, InitState::Zero, InitState::Zero],
                ];
                let mut worst_clean = 1.0_f64;
                for p_inits in &probes {
                    let ref_reg = QuantumRegister::from_inits(p_inits, 0);
                    let ref_amps = ref_reg.representative_amplitudes();
                    let ref_terms: Vec<(usize, f64, f64)> = ref_amps
                        .iter()
                        .enumerate()
                        .filter(|(_, c)| c.abs() > 1e-6)
                        .map(|(i, c)| (i, c.re, c.im))
                        .collect();
                    let mut reg = QuantumRegister::from_inits(p_inits, 0);
                    for c in 0..self.num_cols {
                        self.execute_column_on(c, &mut reg, 0, false);
                    }
                    worst_clean = worst_clean.min(reg.fidelity_with_full_state(&ref_terms));
                }

                // 2) Verify every single X fault (fault_case 1..=4 -> X0..X3) triggers X-alarm q[2] == 1
                let mut worst_x_alarm = 1.0_f64;
                let mut worst_fault_lbl = "";
                for (f_case, lbl) in [(1, "X on q[0]"), (2, "X on q[1]"), (3, "X on q[2]"), (4, "X on q[3]")] {
                    let mut reg = QuantumRegister::from_inits(&probes[0], 0);
                    for c in 0..self.num_cols {
                        self.execute_column_on(c, &mut reg, f_case, false);
                    }
                    let p_alarm = reg.subregister_probability(&[2], 1);
                    if p_alarm < worst_x_alarm {
                        worst_x_alarm = p_alarm;
                        worst_fault_lbl = lbl;
                    }
                }

                // 3) Verify every single Z fault (fault_case 5..=8 -> Z0..Z3) triggers Z-alarm q[3] == 1
                let mut worst_z_alarm = 1.0_f64;
                for (f_case, lbl) in [(5, "Z on q[0]"), (6, "Z on q[1]"), (7, "Z on q[2]"), (8, "Z on q[3]")] {
                    let mut reg = QuantumRegister::from_inits(&probes[0], 0);
                    for c in 0..self.num_cols {
                        self.execute_column_on(c, &mut reg, f_case, false);
                    }
                    let p_alarm = reg.subregister_probability(&[3], 1);
                    if p_alarm < worst_z_alarm {
                        worst_z_alarm = p_alarm;
                        worst_fault_lbl = lbl;
                    }
                }

                let overall = worst_clean.min(worst_x_alarm).min(worst_z_alarm);
                let ok = overall >= min_fidelity;
                let msg = if ok {
                    format!(
                        "[[4,2,2]] CODE VERIFIED! Clean data {:.0}% intact, and all 8 single X/Z glitches caught 100%!",
                        worst_clean * 100.0
                    )
                } else if worst_clean < min_fidelity {
                    format!(
                        "Clean unpack match is {:.1}% (need {:.0}%+) — mirror all 6 encoder gates in reverse order!",
                        worst_clean * 100.0,
                        min_fidelity * 100.0
                    )
                } else {
                    format!(
                        "Glitch '{}' only rang the syndrome alarm {:.1}% of the time (need 99%+).",
                        worst_fault_lbl,
                        overall * 100.0
                    )
                };
                (ok, overall, msg)
            }
            TargetSpec::BombTester {
                qubit,
                min_safe_prob,
                ..
            } => {
                let dud_p1 = self.dud_crate_p1(qubit);
                let p0 = (1.0 - self.live_reg.qubit_bloch(qubit).p1).clamp(0.0, 1.0);
                let safe_p0 = (1.0 - self.live_reg.bomb_exploded_prob) * p0;
                let boom_p = self.live_reg.bomb_exploded_prob;
                let ok = dud_p1 >= 0.98 && safe_p0 >= min_safe_prob;
                let metric = dud_p1 * safe_p0;
                let msg = if ok {
                    format!(
                        "BOMB TESTER SOLVED! Dud crates flip {:.0}% to |1>, while live bombs stay {:.1}% unexploded on |0>!",
                        dud_p1 * 100.0,
                        safe_p0 * 100.0
                    )
                } else if dud_p1 < 0.98 {
                    format!(
                        "Empty dud crate only reached {:.1}% |1> (need 99%+) — your Ry tilts must add up to 180 deg!",
                        dud_p1 * 100.0
                    )
                } else {
                    format!(
                        "BOOM ({:.1}% exploded, only {:.1}% safe on |0>; need {:.0}%+) — use 6 gentle +30 deg Dial Ry steps!",
                        boom_p * 100.0,
                        safe_p0 * 100.0,
                        min_safe_prob * 100.0
                    )
                };
                (ok, metric, msg)
            }
            TargetSpec::BasisSubsetProbability {
                measured_qubits,
                target_bitstrings,
                min_prob,
                ..
            } => {
                let prob: f64 = target_bitstrings
                    .iter()
                    .map(|&bits| self.live_reg.subregister_probability(&measured_qubits, bits))
                    .sum::<f64>()
                    .clamp(0.0, 1.0);
                let ok = prob >= min_prob;
                let width = measured_qubits.len();
                let labels: Vec<String> = target_bitstrings
                    .iter()
                    .map(|b| format!("|{b:0width$b}>"))
                    .collect();
                let joined = labels.join(" + ");
                let msg = if ok {
                    format!(
                        "QAOA MAXCUT SOLVED! Optimal split {joined} reached {:.1}% (up from 25% random)!",
                        prob * 100.0
                    )
                } else {
                    format!(
                        "Optimal split {joined} is at {:.1}% (need {:.0}%+) — apply Dial Rx(+60 deg) on all 3 rails!",
                        prob * 100.0,
                        min_prob * 100.0
                    )
                };
                (ok, prob, msg)
            }
            TargetSpec::MagicStateInjection {
                data_qubit,
                min_fidelity,
                ..
            } => {
                let mut worst_fid = 1.0_f64;
                let mut worst_probe = "|0>";
                for probe in 0..4 {
                    let mut ref_reg = QuantumRegister::from_inits(&[InitState::ProbePsi], probe);
                    ref_reg.apply_phase(0, std::f64::consts::FRAC_PI_4);
                    let ref_amps = ref_reg.representative_amplitudes();

                    let mut test_inits = self.init_states.clone();
                    if data_qubit < test_inits.len() {
                        test_inits[data_qubit] = InitState::ProbePsi;
                    }
                    let mut reg = QuantumRegister::from_inits(&test_inits, probe);
                    for c in 0..self.num_cols {
                        self.execute_column_on(c, &mut reg, 0, false);
                    }
                    let fid = reg.fidelity_with_single_qubit(data_qubit, ref_amps[0], ref_amps[1]);
                    if fid < worst_fid {
                        worst_fid = fid;
                        worst_probe = ["|0>", "|1>", "|+>", "|+i>"][probe];
                    }
                }
                let ok = worst_fid >= min_fidelity;
                let msg = if ok {
                    format!(
                        "MAGIC STATE INJECTED! Exact +45 deg T|psi> teleported onto q[{data_qubit}] ({:.1}% across all probes & branches)!",
                        worst_fid * 100.0
                    )
                } else {
                    format!(
                        "Probe {worst_probe} only reached {:.1}% T|psi> match (need {:.0}%+) — wire CNOT(q0->q1), MCM(q1), AND c->S(q1->q0)!",
                        worst_fid * 100.0,
                        min_fidelity * 100.0
                    )
                };
                (ok, worst_fid, msg)
            }
            TargetSpec::LogicalGate422 {
                expected_terms,
                min_fidelity,
                ..
            } => {
                let mut reg_clean = QuantumRegister::from_inits(&self.init_states, 0);
                for c in 0..self.num_cols {
                    self.execute_column_on(c, &mut reg_clean, 0, false);
                }
                let clean_fid = reg_clean.fidelity_with_full_state(&expected_terms);

                let mut worst_x_alarm = 1.0_f64;
                let mut worst_fault_lbl = "";
                for (f_case, lbl) in [
                    (1, "X on q[0]"),
                    (2, "X on q[1]"),
                    (3, "X on q[2]"),
                    (4, "X on q[3]"),
                ] {
                    let mut reg = QuantumRegister::from_inits(&self.init_states, 0);
                    for c in 0..self.num_cols {
                        self.execute_column_on(c, &mut reg, f_case, false);
                    }
                    let p_alarm = reg.subregister_probability(&[2], 1);
                    if p_alarm < worst_x_alarm {
                        worst_x_alarm = p_alarm;
                        worst_fault_lbl = lbl;
                    }
                }

                let mut worst_z_alarm = 1.0_f64;
                for (f_case, lbl) in [
                    (5, "Z on q[0]"),
                    (6, "Z on q[1]"),
                    (7, "Z on q[2]"),
                    (8, "Z on q[3]"),
                ] {
                    let mut reg = QuantumRegister::from_inits(&self.init_states, 0);
                    for c in 0..self.num_cols {
                        self.execute_column_on(c, &mut reg, f_case, false);
                    }
                    let p_alarm = reg.subregister_probability(&[3], 1);
                    if p_alarm < worst_z_alarm {
                        worst_z_alarm = p_alarm;
                        worst_fault_lbl = lbl;
                    }
                }

                let overall = clean_fid.min(worst_x_alarm).min(worst_z_alarm);
                let ok = overall >= min_fidelity;
                let msg = if ok {
                    format!(
                        "FAULT-TOLERANT LOGIC VERIFIED! Logical CZ + Z_0 {:.0}% exact AND all 8 single-rail X/Z glitches caught 100%!",
                        clean_fid * 100.0
                    )
                } else if clean_fid < min_fidelity {
                    format!(
                        "Decoded logical state match is {:.1}% (need {:.0}%+) — pair CZ(0,1)+CZ(2,3) and Z(0)+Z(3) inside t5-t6!",
                        clean_fid * 100.0,
                        min_fidelity * 100.0
                    )
                } else {
                    format!(
                        "Glitch '{}' only rang the syndrome alarm {:.1}% of the time (need 99%+).",
                        worst_fault_lbl,
                        overall * 100.0
                    )
                };
                (ok, overall, msg)
            }
        }
    }

    fn finish_and_verify(&mut self) {
        self.sim_active = false;
        self.paused = false;
        let (ok, metric, msg) = self.evaluate_solution();
        self.last_fidelity = metric;
        self.sampled_shots = self.live_reg.sample_shots(1024, self.sample_seed);

        if self.sandbox_mode && !self.challenge_mode {
            self.sim_state = SimState::Success;
            self.status_msg = msg;
            self.status_color = ACCENT_GREEN;
            self.pending_sfx.push(SfxEvent::Success);
            return;
        }

        if ok {
            self.sim_state = SimState::Success;
            let stars = self.compute_current_stars();
            self.level_complete = true;
            if !self.challenge_mode {
                self.completed_levels.insert(self.level_idx);
                let prev = self.level_stars.get(&self.level_idx).copied().unwrap_or(0);
                if stars > prev {
                    self.level_stars.insert(self.level_idx, stars);
                }
            }
            if let Some(code) = self.active_challenge_verification_code() {
                self.status_msg = format!(
                    "{}  [{}* PAR | VERIFY CODE: {}]",
                    msg, stars, code
                );
            } else {
                self.status_msg = format!(
                    "{}  [{}* PAR: {} gates used]",
                    msg,
                    stars,
                    self.user_placed_count()
                );
            }
            self.status_color = ACCENT_GREEN;
            self.pending_sfx.push(if stars == 3 {
                SfxEvent::ThreeStar
            } else {
                SfxEvent::Success
            });
        } else {
            self.sim_state = SimState::Failed;
            self.status_msg = msg;
            self.status_color = ACCENT_RED;
            self.pending_sfx.push(SfxEvent::Fail);
        }
    }

    pub fn compute_current_stars(&self) -> u8 {
        let used = self.user_placed_count();
        let (par_g, par_d) = if self.challenge_mode {
            (self.challenge_par, self.challenge_par + 2)
        } else {
            let l = self.current_level();
            (l.par_gates, l.par_depth)
        };
        if used <= par_g && self.circuit_depth() <= par_d + 2 {
            3
        } else if used <= par_g + 2 {
            2
        } else {
            1
        }
    }

    pub fn total_stars(&self) -> u32 {
        self.level_stars.values().map(|&s| s as u32).sum()
    }

    pub fn generate_lab_report_markdown(&self) -> String {
        let mut md = String::with_capacity(2048);
        md.push_str("# QC Bench — Quantum Computing Lab Report\n\n");
        if !self.cert_student_name.trim().is_empty() {
            md.push_str(&format!("* **Researcher:** {}\n", self.cert_student_name.trim()));
        }
        md.push_str(&format!(
            "* **Completed Labs:** {} / {}\n* **Total Efficiency Stars:** {} / {}\n",
            self.completed_levels.len(),
            self.levels.len(),
            self.total_stars(),
            self.levels.len() * 3
        ));
        if self.completed_levels.len() == self.levels.len() {
            md.push_str(&format!(
                "* **Verification Certificate Code:** `{}`\n",
                self.certificate_verification_code()
            ));
        }
        md.push_str("\n| Lab | Experiment | Status | Stars | Optimal Gate Par |\n");
        md.push_str("| :--- | :--- | :--- | :--- | :--- |\n");
        for (idx, lvl) in self.levels.iter().enumerate() {
            let done = self.completed_levels.contains(&idx);
            let st = if done { "VERIFIED" } else { "PENDING" };
            let stars = self.level_stars.get(&idx).copied().unwrap_or(0);
            let star_str = match stars {
                3 => "*** (3/3)",
                2 => "**  (2/3)",
                1 => "*   (1/3)",
                _ => "---",
            };
            md.push_str(&format!(
                "| L{:02} | {} | {} | {} | {} |\n",
                idx,
                lvl.title,
                st,
                star_str,
                lvl.par_gates
            ));
        }
        md
    }

    pub fn certificate_verification_code(&self) -> String {
        let mut hasher = Sha256::new();
        hasher.update(b"QC-BENCH-CERT-V1:");
        hasher.update(self.cert_student_name.trim().as_bytes());
        hasher.update(format!(":{}:{}", self.completed_levels.len(), self.total_stars()).as_bytes());
        let digest = hasher.finalize();
        format!("QCB-{}", &hex_upper(&digest[..6]))
    }

    pub fn generate_completion_certificate_html(&self) -> String {
        let raw_name = self.cert_student_name.trim();
        let display_name = if raw_name.is_empty() {
            "Quantum Computing Explorer"
        } else {
            raw_name
        };
        let esc_name = display_name
            .replace('&', "&amp;")
            .replace('<', "&lt;")
            .replace('>', "&gt;")
            .replace('"', "&quot;");
        let stars = self.total_stars();
        let max_stars = self.levels.len() * 3;
        let completed = self.completed_levels.len();
        let total_labs = self.levels.len();
        let hash = self.certificate_verification_code();

        format!(
            r##"<!doctype html>
<html lang="en">
<head>
  <meta charset="utf-8">
  <title>QC Bench — Quantum Computing Architect Certificate</title>
  <style>
    @page {{ size: landscape; margin: 12mm; }}
    * {{ box-sizing: border-box; }}
    body {{
      margin: 0;
      min-height: 100vh;
      display: grid;
      place-items: center;
      padding: 24px;
      background: #080c14;
      color: #eef4fc;
      font-family: -apple-system, BlinkMacSystemFont, "SF Pro Display", "Segoe UI", Roboto, sans-serif;
    }}
    .wrap {{ width: min(980px, 100%); }}
    .toolbar {{
      display: flex;
      justify-content: flex-end;
      gap: 10px;
      margin-bottom: 14px;
    }}
    .btn {{
      padding: 10px 18px;
      border-radius: 8px;
      border: 2px solid #fbbf24;
      background: #fbbf24;
      color: #071019;
      font-weight: 800;
      font-size: 14px;
      cursor: pointer;
    }}
    .cert {{
      position: relative;
      background: radial-gradient(circle at 50% 18%, rgba(56,189,248,0.14), transparent 55%), #101726;
      border: 3px solid #fbbf24;
      border-radius: 18px;
      padding: 44px 52px;
      text-align: center;
      box-shadow: 0 24px 64px rgba(0,0,0,0.65);
    }}
    .cert::before {{
      content: "";
      position: absolute;
      inset: 10px;
      border: 1px solid rgba(56,189,248,0.45);
      border-radius: 12px;
      pointer-events: none;
    }}
    .kicker {{
      color: #fbbf24;
      font-family: ui-monospace, SFMono-Regular, Menlo, Consolas, monospace;
      font-size: 13px;
      font-weight: 700;
      letter-spacing: 0.14em;
    }}
    h1 {{
      margin: 12px 0 6px;
      font-size: 36px;
      letter-spacing: -0.01em;
      color: #eef4fc;
    }}
    .sub {{ color: #9db0ca; font-size: 15px; margin: 0 0 26px; }}
    .recipient {{
      display: inline-block;
      min-width: 55%;
      padding: 10px 28px 12px;
      margin: 6px 0 20px;
      border-bottom: 2px solid #38bdf8;
      font-size: 32px;
      font-weight: 800;
      color: #38bdf8;
    }}
    .body-copy {{
      max-width: 680px;
      margin: 0 auto 28px;
      line-height: 1.6;
      color: #cad8ec;
      font-size: 15.5px;
    }}
    .metrics {{
      display: flex;
      justify-content: center;
      gap: 24px;
      flex-wrap: wrap;
      margin-bottom: 26px;
    }}
    .pill {{
      background: #162136;
      border: 1px solid #354968;
      border-radius: 10px;
      padding: 12px 22px;
      min-width: 200px;
    }}
    .pill .lbl {{
      display: block;
      font-size: 11px;
      font-family: ui-monospace, SFMono-Regular, Menlo, Consolas, monospace;
      color: #9db0ca;
      margin-bottom: 4px;
    }}
    .pill .val {{
      font-size: 18px;
      font-weight: 800;
      color: #34d399;
      font-family: ui-monospace, SFMono-Regular, Menlo, Consolas, monospace;
    }}
    .footer {{
      display: flex;
      justify-content: space-between;
      align-items: center;
      padding-top: 18px;
      border-top: 1px solid #26354d;
      font-size: 12.5px;
      color: #8ea3c0;
      font-family: ui-monospace, SFMono-Regular, Menlo, Consolas, monospace;
    }}
    @media print {{
      body {{ background: #101726; padding: 0; -webkit-print-color-adjust: exact; print-color-adjust: exact; }}
      .toolbar {{ display: none; }}
      .cert {{ box-shadow: none; }}
    }}
  </style>
</head>
<body>
  <div class="wrap">
    <div class="toolbar">
      <button class="btn" onclick="window.print()">Print / Save as PDF</button>
    </div>
    <section class="cert">
      <svg width="64" height="64" viewBox="0 0 64 64" fill="none" aria-hidden="true" style="margin-bottom:8px">
        <line x1="6" y1="18" x2="58" y2="18" stroke="#d6ac4c" stroke-width="3.5" stroke-linecap="round"/>
        <line x1="6" y1="46" x2="58" y2="46" stroke="#d6ac4c" stroke-width="3.5" stroke-linecap="round"/>
        <circle cx="32" cy="32" r="17" fill="#0f1826" stroke="#38bdf8" stroke-width="3"/>
        <ellipse cx="32" cy="32" rx="17" ry="6" stroke="#a78bfa" stroke-width="2"/>
        <line x1="32" y1="32" x2="43" y2="21" stroke="#34d399" stroke-width="4" stroke-linecap="round"/>
        <circle cx="43" cy="21" r="3.5" fill="#eef4fc"/>
      </svg>
      <div class="kicker">QC BENCH • 15 mK CRYOGENIC QUANTUM COMPUTING LAB</div>
      <h1>Certificate of Quantum Computing Mastery</h1>
      <p class="sub">Awarded for verified completion of the QC Bench Curriculum</p>
      <div class="recipient">{esc_name}</div>
      <p class="body-copy">
        Has successfully built, tested, and verified quantum circuits across the
        <strong>Lab 0 Symbols Primer</strong> and all <strong>6 Acts (Levels 1–32)</strong>:
        Superposition &amp; Wave Interference, Entanglement &amp; Quantum Teleportation,
        Grover's Search &amp; Shor's Period-Finding Core, Superconducting Chip Routing,
        Quantum Error Correction, VQE Chemistry, Entanglement Swapping, Quantum Phase Estimation,
        Counterfactual Zeno Sensing, QAOA Optimization, Magic State Injection, and Transversal Fault-Tolerant Logic.
      </p>
      <div class="metrics">
        <div class="pill">
          <span class="lbl">VERIFIED LABS</span>
          <span class="val">{completed} / {total_labs}</span>
        </div>
        <div class="pill">
          <span class="lbl">EFFICIENCY STARS</span>
          <span class="val" style="color:#fbbf24">{stars} / {max_stars} *</span>
        </div>
        <div class="pill">
          <span class="lbl">SHA-256 VERIFICATION CODE</span>
          <span class="val" style="color:#38bdf8">{hash}</span>
        </div>
      </div>
      <div class="footer">
        <span>QC Bench • skcalanderson2.github.io/qc_bench/</span>
        <span>OpenQASM 3.0 &amp; Cryogenic QPU Simulator</span>
      </div>
    </section>
  </div>
</body>
</html>"##
        )
    }

    #[cfg(not(target_arch = "wasm32"))]
    pub fn setup_showcase_scene(&mut self, scene_idx: usize) -> Option<(&'static str, Overlay)> {
        let place_1 = |s: &mut Self, col: usize, kind: Placeable, q: usize| {
            s.selected = Some(kind);
            s.click_cell(col, q);
        };
        let place_2 = |s: &mut Self, col: usize, kind: Placeable, q0: usize, q1: usize| {
            s.selected = Some(kind);
            s.click_cell(col, q0);
            s.click_cell(col, q1);
        };
        let place_3 = |s: &mut Self, col: usize, kind: Placeable, q0: usize, q1: usize, q2: usize| {
            s.selected = Some(kind);
            s.click_cell(col, q0);
            s.click_cell(col, q1);
            s.click_cell(col, q2);
        };
        let run_done = |s: &mut Self| {
            s.selected = None;
            s.fire_pulse();
            for _ in 0..((s.num_cols as u32 + 2) * FRAMES_PER_COL) {
                s.step_frame();
                if !s.sim_active {
                    break;
                }
            }
            s.pending_sfx.clear();
        };

        // Pre-populate realistic stars so the bottom REPORT pill & level pills look vibrant
        self.completed_levels = (0..=7).collect();
        for k in 0..=7 {
            self.level_stars.insert(k, 3);
        }

        match scene_idx {
            0 => {
                self.exit_sandbox(0);
                self.pending_sfx.clear();
                Some(("lab0-symbols-primer.png", Overlay::Level(0)))
            }
            1 => {
                self.exit_sandbox(7);
                place_1(self, 1, Placeable::H, 0);
                place_2(self, 3, Placeable::Cnot, 0, 1);
                run_done(self);
                Some(("level7-bell-entanglement.png", Overlay::None))
            }
            2 => {
                self.exit_sandbox(11);
                place_1(self, 0, Placeable::H, 1);
                place_2(self, 1, Placeable::Cnot, 1, 2);
                place_2(self, 2, Placeable::Cnot, 0, 1);
                place_1(self, 3, Placeable::H, 0);
                place_1(self, 4, Placeable::Mcm, 0);
                place_1(self, 4, Placeable::Mcm, 1);
                place_2(self, 6, Placeable::CxFeed, 1, 2);
                place_2(self, 7, Placeable::CzFeed, 0, 2);
                run_done(self);
                Some(("level11-quantum-teleportation.png", Overlay::None))
            }
            3 => {
                self.exit_sandbox(16);
                for q in 0..3 {
                    place_1(self, 10, Placeable::H, q);
                    place_1(self, 11, Placeable::X, q);
                }
                place_1(self, 12, Placeable::H, 2);
                place_3(self, 13, Placeable::Ccx, 0, 1, 2);
                place_1(self, 14, Placeable::H, 2);
                for q in 0..3 {
                    place_1(self, 15, Placeable::X, q);
                    place_1(self, 16, Placeable::H, q);
                }
                run_done(self);
                Some(("level16-grover-search.png", Overlay::None))
            }
            4 => {
                self.exit_sandbox(23);
                place_2(self, 1, Placeable::Cnot, 0, 1);
                place_2(self, 2, Placeable::Cnot, 0, 2);
                place_2(self, 6, Placeable::Cnot, 0, 1);
                place_2(self, 7, Placeable::Cnot, 0, 2);
                place_3(self, 8, Placeable::Ccx, 1, 2, 0);
                run_done(self);
                Some(("level23-bitflip-qec.png", Overlay::None))
            }
            5 => {
                self.exit_sandbox(17);
                place_1(self, 1, Placeable::H, 0);
                place_2(self, 2, Placeable::Cp90, 1, 0);
                place_2(self, 3, Placeable::Cp45, 2, 0);
                place_1(self, 4, Placeable::H, 1);
                place_2(self, 5, Placeable::Cp90, 2, 1);
                place_1(self, 6, Placeable::H, 2);
                place_2(self, 7, Placeable::Swap, 0, 2);
                run_done(self);
                Some(("qasm-state-inspector.png", Overlay::Inspector))
            }
            _ => None,
        }
    }
}

/// Computes exact CHSH parameter `S` and optimal game win rate `0.5 + S / 8.0` on rails `(0, 1)`.
pub fn compute_chsh_s(reg: &QuantumRegister) -> (f64, f64) {
    if reg.num_qubits < 2 {
        return (2.0, 0.75);
    }
    // Evaluate E(A_x, B_y) = <psi | sigma_x^(0) (x) sigma_y^(1) | psi> where sigma_0 = Z, sigma_1 = X.
    let exp_pauli = |ax_is_x: bool, by_is_x: bool| -> f64 {
        let mut test = reg.clone();
        if ax_is_x {
            test.apply_h(0);
        }
        if by_is_x {
            test.apply_h(1);
        }
        let m0 = test.bit_mask(0);
        let m1 = test.bit_mask(1);
        let dim = 1usize << test.num_qubits;
        let mut e = 0.0;
        for br in &test.branches {
            for (i, &amp) in br.amps.iter().enumerate().take(dim) {
                let b0 = (i & m0) != 0;
                let b1 = (i & m1) != 0;
                let parity_sign = if b0 ^ b1 { -1.0 } else { 1.0 };
                e += br.weight * parity_sign * amp.norm_sqr();
            }
        }
        e * reg.coherence
    };

    let e00 = exp_pauli(false, false);
    let e01 = exp_pauli(false, true);
    let e10 = exp_pauli(true, false);
    let e11 = exp_pauli(true, true);

    let s = [
        (e00 + e01 + e10 - e11).abs(),
        (e00 + e01 - e10 + e11).abs(),
        (e00 - e01 + e10 + e11).abs(),
        (-e00 + e01 + e10 + e11).abs(),
    ]
    .into_iter()
    .fold(0.0_f64, f64::max);

    let win_prob = (0.5 + s / 8.0).clamp(0.0, 1.0);
    (s, win_prob)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn run_to_completion(sim: &mut ChipSim) {
        sim.fire_pulse();
        for _ in 0..((sim.num_cols as u32 + 2) * FRAMES_PER_COL) {
            sim.step_frame();
            if !sim.sim_active {
                break;
            }
        }
        assert!(!sim.sim_active);
    }

    fn place_1q(sim: &mut ChipSim, col: usize, kind: Placeable, q: usize) {
        sim.selected = Some(kind);
        sim.click_cell(col, q);
    }

    fn place_2q(sim: &mut ChipSim, col: usize, kind: Placeable, q0: usize, q1: usize) {
        sim.selected = Some(kind);
        sim.click_cell(col, q0);
        sim.click_cell(col, q1);
    }

    fn place_3q(sim: &mut ChipSim, col: usize, kind: Placeable, q0: usize, q1: usize, q2: usize) {
        sim.selected = Some(kind);
        sim.click_cell(col, q0);
        sim.click_cell(col, q1);
        sim.click_cell(col, q2);
    }

    #[test]
    fn all_33_campaign_labs_fail_empty_and_pass_with_3_stars() {
        let mut sim = ChipSim::new();
        assert_eq!(sim.levels.len(), 33);

        // Verify Lab 0 + Levels 1..32 ALL fail when fired empty (zero trivial auto-wins!)
        for idx in 0..33 {
            sim.load_level(idx);
            run_to_completion(&mut sim);
            assert_eq!(
                sim.sim_state,
                SimState::Failed,
                "Lab {} ({}) should fail with no user gates placed!",
                idx,
                sim.levels[idx].title
            );
        }

        // Lab 0: Quantum Symbols & First Steps (flip |1> back to |0> after fixed X at col 1)
        sim.load_level(0);
        place_1q(&mut sim, 3, Placeable::X, 0);
        run_to_completion(&mut sim);
        assert_eq!(sim.sim_state, SimState::Success, "Lab 0: {}", sim.status_msg);
        assert_eq!(sim.level_stars[&0], 3);

        // L1..L24 (indices 1..=24)
        // L1: Flipping a Quantum Bit
        sim.load_level(1);
        place_1q(&mut sim, 2, Placeable::X, 0);
        run_to_completion(&mut sim);
        assert_eq!(sim.sim_state, SimState::Success, "L1: {}", sim.status_msg);
        assert_eq!(sim.level_stars[&1], 3);

        // L2: Superposition
        sim.load_level(2);
        place_1q(&mut sim, 2, Placeable::H, 0);
        run_to_completion(&mut sim);
        assert_eq!(sim.sim_state, SimState::Success, "L2: {}", sim.status_msg);
        assert_eq!(sim.level_stars[&2], 3);

        // L3: H-Z-H Interferometer
        sim.load_level(3);
        place_1q(&mut sim, 3, Placeable::Z, 0);
        run_to_completion(&mut sim);
        assert_eq!(sim.sim_state, SimState::Success, "L3: {}", sim.status_msg);
        assert_eq!(sim.level_stars[&3], 3);

        // L4: Quarter-Turn Phase Algebra (|-i>)
        sim.load_level(4);
        place_1q(&mut sim, 1, Placeable::H, 0);
        place_1q(&mut sim, 2, Placeable::T, 0);
        place_1q(&mut sim, 3, Placeable::T, 0);
        place_1q(&mut sim, 4, Placeable::Z, 0);
        run_to_completion(&mut sim);
        assert_eq!(sim.sim_state, SimState::Success, "L4: {}", sim.status_msg);
        assert_eq!(sim.level_stars[&4], 3);

        // L5: Flux Drift & Spin-Echo
        sim.load_level(5);
        place_1q(&mut sim, 1, Placeable::H, 0);
        run_to_completion(&mut sim);
        assert_eq!(sim.sim_state, SimState::Failed);
        place_1q(&mut sim, 2, Placeable::Echo, 0);
        run_to_completion(&mut sim);
        assert_eq!(sim.sim_state, SimState::Success, "L5: {}", sim.status_msg);
        assert_eq!(sim.level_stars[&5], 3);

        // L6: Coherent Rabi Ladder
        sim.load_level(6);
        place_1q(&mut sim, 0, Placeable::Ry45, 0);
        place_1q(&mut sim, 1, Placeable::Ry45, 0);
        place_1q(&mut sim, 2, Placeable::Echo, 0);
        place_1q(&mut sim, 5, Placeable::Ry45, 0);
        place_1q(&mut sim, 6, Placeable::Ry45, 0);
        run_to_completion(&mut sim);
        assert_eq!(sim.sim_state, SimState::Success, "L6: {}", sim.status_msg);
        assert_eq!(sim.level_stars[&6], 3);

        // L7: Bell Pair |Phi+>
        sim.load_level(7);
        place_1q(&mut sim, 1, Placeable::H, 0);
        place_2q(&mut sim, 3, Placeable::Cnot, 0, 1);
        run_to_completion(&mut sim);
        assert_eq!(sim.sim_state, SimState::Success, "L7: {}", sim.status_msg);
        assert_eq!(sim.level_stars[&7], 3);

        // L8: Spin Singlet |Psi->
        sim.load_level(8);
        place_1q(&mut sim, 3, Placeable::X, 0);
        place_1q(&mut sim, 4, Placeable::Z, 0);
        run_to_completion(&mut sim);
        assert_eq!(sim.sim_state, SimState::Success, "L8: {}", sim.status_msg);
        assert_eq!(sim.level_stars[&8], 3);

        // L9: Superdense Coding
        sim.load_level(9);
        place_1q(&mut sim, 2, Placeable::X, 0);
        place_1q(&mut sim, 3, Placeable::Z, 0);
        place_2q(&mut sim, 5, Placeable::Cnot, 0, 1);
        place_1q(&mut sim, 6, Placeable::H, 0);
        run_to_completion(&mut sim);
        assert_eq!(sim.sim_state, SimState::Success, "L9: {}", sim.status_msg);
        assert_eq!(sim.level_stars[&9], 3);

        // L10: 3-Qubit GHZ
        sim.load_level(10);
        place_1q(&mut sim, 1, Placeable::H, 0);
        place_2q(&mut sim, 2, Placeable::Cnot, 0, 1);
        place_2q(&mut sim, 3, Placeable::Cnot, 1, 2);
        run_to_completion(&mut sim);
        assert_eq!(sim.sim_state, SimState::Success, "L10: {}", sim.status_msg);
        assert_eq!(sim.level_stars[&10], 3);

        // L11: Quantum Circuit Teleportation
        sim.load_level(11);
        place_1q(&mut sim, 0, Placeable::H, 1);
        place_2q(&mut sim, 1, Placeable::Cnot, 1, 2);
        place_2q(&mut sim, 2, Placeable::Cnot, 0, 1);
        place_1q(&mut sim, 3, Placeable::H, 0);
        place_1q(&mut sim, 4, Placeable::Mcm, 0);
        place_1q(&mut sim, 4, Placeable::Mcm, 1);
        place_2q(&mut sim, 6, Placeable::CxFeed, 1, 2);
        place_2q(&mut sim, 7, Placeable::CzFeed, 0, 2);
        run_to_completion(&mut sim);
        assert_eq!(sim.sim_state, SimState::Success, "L11: {}", sim.status_msg);
        assert_eq!(sim.level_stars[&11], 3);

        // L12: CHSH Bell Game
        sim.load_level(12);
        place_1q(&mut sim, 1, Placeable::H, 0);
        place_2q(&mut sim, 2, Placeable::Cnot, 0, 1);
        run_to_completion(&mut sim);
        assert_eq!(sim.sim_state, SimState::Failed);
        place_1q(&mut sim, 4, Placeable::Ry45, 1);
        run_to_completion(&mut sim);
        assert_eq!(sim.sim_state, SimState::Success, "L12: {}", sim.status_msg);
        assert_eq!(sim.level_stars[&12], 3);

        // L13: Deutsch's Algorithm
        sim.load_level(13);
        place_1q(&mut sim, 1, Placeable::H, 0);
        place_1q(&mut sim, 1, Placeable::H, 1);
        place_1q(&mut sim, 5, Placeable::H, 0);
        run_to_completion(&mut sim);
        assert_eq!(sim.sim_state, SimState::Success, "L13: {}", sim.status_msg);
        assert_eq!(sim.level_stars[&13], 3);

        // L14: Bernstein-Vazirani
        sim.load_level(14);
        for q in 0..4 {
            place_1q(&mut sim, 1, Placeable::H, q);
        }
        for q in 0..3 {
            place_1q(&mut sim, 5, Placeable::H, q);
        }
        run_to_completion(&mut sim);
        assert_eq!(sim.sim_state, SimState::Success, "L14: {}", sim.status_msg);
        assert_eq!(sim.level_stars[&14], 3);

        // L15: Grover's Search I (2-Qubit)
        sim.load_level(15);
        place_1q(&mut sim, 2, Placeable::H, 0);
        place_1q(&mut sim, 2, Placeable::H, 1);
        place_1q(&mut sim, 3, Placeable::X, 0);
        place_1q(&mut sim, 3, Placeable::X, 1);
        place_2q(&mut sim, 4, Placeable::Cz, 0, 1);
        place_1q(&mut sim, 5, Placeable::X, 0);
        place_1q(&mut sim, 5, Placeable::X, 1);
        place_1q(&mut sim, 6, Placeable::H, 0);
        place_1q(&mut sim, 6, Placeable::H, 1);
        run_to_completion(&mut sim);
        assert_eq!(sim.sim_state, SimState::Success, "L15: {}", sim.status_msg);
        assert_eq!(sim.level_stars[&15], 3);

        // L16: Grover's Search II (3-Qubit)
        sim.load_level(16);
        for q in 0..3 {
            place_1q(&mut sim, 10, Placeable::H, q);
            place_1q(&mut sim, 11, Placeable::X, q);
        }
        place_1q(&mut sim, 12, Placeable::H, 2);
        place_3q(&mut sim, 13, Placeable::Ccx, 0, 1, 2);
        place_1q(&mut sim, 14, Placeable::H, 2);
        for q in 0..3 {
            place_1q(&mut sim, 15, Placeable::X, q);
            place_1q(&mut sim, 16, Placeable::H, q);
        }
        run_to_completion(&mut sim);
        assert_eq!(sim.sim_state, SimState::Success, "L16: {}", sim.status_msg);
        assert_eq!(sim.level_stars[&16], 3);

        // L17: 3-Qubit QFT
        sim.load_level(17);
        place_1q(&mut sim, 1, Placeable::H, 0);
        place_2q(&mut sim, 2, Placeable::Cp90, 1, 0);
        place_2q(&mut sim, 3, Placeable::Cp45, 2, 0);
        place_1q(&mut sim, 4, Placeable::H, 1);
        place_2q(&mut sim, 5, Placeable::Cp90, 2, 1);
        place_1q(&mut sim, 6, Placeable::H, 2);
        place_2q(&mut sim, 7, Placeable::Swap, 0, 2);
        run_to_completion(&mut sim);
        assert_eq!(sim.sim_state, SimState::Success, "L17: {}", sim.status_msg);
        assert_eq!(sim.level_stars[&17], 3);

        // L18: Shor's Algorithm Core (Inverse QFT+)
        sim.load_level(18);
        place_2q(&mut sim, 2, Placeable::Swap, 0, 2);
        place_1q(&mut sim, 3, Placeable::H, 2);
        place_2q(&mut sim, 4, Placeable::CpM90, 2, 1);
        place_1q(&mut sim, 5, Placeable::H, 1);
        place_2q(&mut sim, 6, Placeable::CpM45, 2, 0);
        place_1q(&mut sim, 8, Placeable::H, 0);
        run_to_completion(&mut sim);
        assert_eq!(sim.sim_state, SimState::Failed);
        place_2q(&mut sim, 7, Placeable::CpM90, 1, 0);
        run_to_completion(&mut sim);
        assert_eq!(sim.sim_state, SimState::Success, "L18: {}", sim.status_msg);
        assert_eq!(sim.level_stars[&18], 3);

        // L19: Broken Couplers & SWAP Routing
        sim.load_level(19);
        place_2q(&mut sim, 1, Placeable::Cnot, 0, 2);
        assert_eq!(sim.user_placed_count(), 0);
        place_1q(&mut sim, 1, Placeable::H, 0);
        place_2q(&mut sim, 2, Placeable::Swap, 0, 1);
        place_2q(&mut sim, 3, Placeable::Cnot, 1, 2);
        place_2q(&mut sim, 4, Placeable::Swap, 0, 1);
        run_to_completion(&mut sim);
        assert_eq!(sim.sim_state, SimState::Success, "L19: {}", sim.status_msg);
        assert_eq!(sim.level_stars[&19], 3);

        // L20: Native Transmon Compilation (CZ + H)
        sim.load_level(20);
        place_1q(&mut sim, 0, Placeable::H, 1);
        place_2q(&mut sim, 1, Placeable::Cz, 0, 1);
        place_1q(&mut sim, 2, Placeable::H, 1);
        place_1q(&mut sim, 2, Placeable::H, 0);
        place_2q(&mut sim, 3, Placeable::Cz, 0, 1);
        place_1q(&mut sim, 4, Placeable::H, 0);
        run_to_completion(&mut sim);
        assert_eq!(sim.sim_state, SimState::Success, "L20: {}", sim.status_msg);
        assert_eq!(sim.level_stars[&20], 3);

        // L21: Leakage & ZZ Crosstalk
        sim.load_level(21);
        place_1q(&mut sim, 2, Placeable::H, 0);
        place_1q(&mut sim, 3, Placeable::Z, 0);
        place_2q(&mut sim, 4, Placeable::Cnot, 0, 1);
        run_to_completion(&mut sim);
        assert_eq!(sim.sim_state, SimState::Failed, "Unshielded ANHARM/ZZ must fail!");
        place_1q(&mut sim, 0, Placeable::Drag, 0);
        place_1q(&mut sim, 1, Placeable::Isol, 0);
        run_to_completion(&mut sim);
        assert_eq!(sim.sim_state, SimState::Success, "L21: {}", sim.status_msg);
        assert_eq!(sim.level_stars[&21], 3);

        // L22: Quantum SWAP Test
        sim.load_level(22);
        place_1q(&mut sim, 1, Placeable::H, 0);
        place_3q(&mut sim, 3, Placeable::Cswap, 0, 1, 2);
        place_1q(&mut sim, 5, Placeable::H, 0);
        run_to_completion(&mut sim);
        assert_eq!(sim.sim_state, SimState::Success, "L22: {}", sim.status_msg);
        assert_eq!(sim.level_stars[&22], 3);

        // L23: 3-Qubit Bit-Flip QEC Code
        sim.load_level(23);
        place_2q(&mut sim, 1, Placeable::Cnot, 0, 1);
        place_2q(&mut sim, 2, Placeable::Cnot, 0, 2);
        place_2q(&mut sim, 6, Placeable::Cnot, 0, 1);
        place_2q(&mut sim, 7, Placeable::Cnot, 0, 2);
        place_3q(&mut sim, 8, Placeable::Ccx, 1, 2, 0);
        run_to_completion(&mut sim);
        assert_eq!(sim.sim_state, SimState::Success, "L23: {}", sim.status_msg);
        assert_eq!(sim.level_stars[&23], 3);

        // L24: Phase-Flip Fault-Tolerant Finale
        sim.load_level(24);
        place_2q(&mut sim, 0, Placeable::Cnot, 0, 1);
        place_2q(&mut sim, 1, Placeable::Cnot, 0, 2);
        for q in 0..3 {
            place_1q(&mut sim, 2, Placeable::H, q);
        }
        place_1q(&mut sim, 3, Placeable::Echo, 0);
        for q in 0..3 {
            place_1q(&mut sim, 8, Placeable::H, q);
        }
        place_2q(&mut sim, 9, Placeable::Cnot, 0, 1);
        place_2q(&mut sim, 10, Placeable::Cnot, 0, 2);
        place_3q(&mut sim, 11, Placeable::Ccx, 1, 2, 0);
        run_to_completion(&mut sim);
        assert_eq!(sim.sim_state, SimState::Success, "L24: {}", sim.status_msg);
        assert_eq!(sim.level_stars[&24], 3);

        // L25: Molecule Energy Tuner (VQE — H2 Ground State)
        sim.load_level(25);
        place_1q(&mut sim, 1, Placeable::X, 1);
        run_to_completion(&mut sim);
        assert_eq!(sim.sim_state, SimState::Failed, "Classical |01> alone (85.4%) must fail 99% VQE threshold");
        place_1q(&mut sim, 1, Placeable::RyM45, 0);
        place_2q(&mut sim, 3, Placeable::Cnot, 0, 1);
        run_to_completion(&mut sim);
        assert_eq!(sim.sim_state, SimState::Success, "L25: {}", sim.status_msg);
        assert_eq!(sim.level_stars[&25], 3);

        // L26: On-Chip Entanglement Swapping
        sim.load_level(26);
        place_2q(&mut sim, 2, Placeable::Cnot, 1, 2);
        place_1q(&mut sim, 3, Placeable::H, 1);
        place_1q(&mut sim, 4, Placeable::Mcm, 1);
        place_1q(&mut sim, 4, Placeable::Mcm, 2);
        run_to_completion(&mut sim);
        assert_eq!(sim.sim_state, SimState::Failed, "Swapping without classical feedforward must fail!");
        place_2q(&mut sim, 6, Placeable::CxFeed, 2, 3);
        place_2q(&mut sim, 7, Placeable::CzFeed, 1, 3);
        run_to_completion(&mut sim);
        assert_eq!(sim.sim_state, SimState::Success, "L26: {}", sim.status_msg);
        assert_eq!(sim.level_stars[&26], 3);

        // L27: [[4,2,2]] Error-Detecting Code
        sim.load_level(27);
        place_2q(&mut sim, 6, Placeable::Cnot, 3, 2);
        place_2q(&mut sim, 7, Placeable::Cnot, 3, 1);
        place_2q(&mut sim, 8, Placeable::Cnot, 3, 0);
        place_1q(&mut sim, 9, Placeable::H, 3);
        place_2q(&mut sim, 10, Placeable::Cnot, 1, 2);
        place_2q(&mut sim, 11, Placeable::Cnot, 0, 2);
        run_to_completion(&mut sim);
        assert_eq!(sim.sim_state, SimState::Success, "L27: {}", sim.status_msg);
        assert_eq!(sim.level_stars[&27], 3);

        // L28: Quantum Phase Estimation (QPE Finale)
        sim.load_level(28);
        place_1q(&mut sim, 0, Placeable::H, 0);
        place_1q(&mut sim, 0, Placeable::H, 1);
        place_1q(&mut sim, 0, Placeable::H, 2);
        place_1q(&mut sim, 0, Placeable::X, 3);
        place_2q(&mut sim, 5, Placeable::Swap, 0, 2);
        place_1q(&mut sim, 6, Placeable::H, 2);
        place_2q(&mut sim, 7, Placeable::CpM90, 2, 1);
        place_1q(&mut sim, 8, Placeable::H, 1);
        place_2q(&mut sim, 9, Placeable::CpM45, 2, 0);
        place_2q(&mut sim, 10, Placeable::CpM90, 1, 0);
        place_1q(&mut sim, 11, Placeable::H, 0);
        run_to_completion(&mut sim);
        assert_eq!(sim.sim_state, SimState::Failed, "Unshielded T2* drift on q[0] must fail QPE!");
        place_1q(&mut sim, 1, Placeable::Echo, 0);
        run_to_completion(&mut sim);
        assert_eq!(sim.sim_state, SimState::Success, "L28: {}", sim.status_msg);
        assert_eq!(sim.level_stars[&28], 3);

        // L29: Seeing in the Dark (Elitzur-Vaidman Bomb Tester)
        sim.load_level(29);
        assert_eq!(sim.dial_angle_tenths, 300);
        // Coarse 4x +45 deg tilts only survive 53.1% (< 64%) and must fail!
        for c in [0, 2, 4, 6] {
            place_1q(&mut sim, c, Placeable::Ry45, 0);
        }
        run_to_completion(&mut sim);
        assert_eq!(sim.sim_state, SimState::Failed, "Coarse 4x45 deg must fail 64% safe threshold!");
        // Reset and place 6x Dial Ry(+30.0 deg) -> 66.0% unexploded safe detection!
        sim.load_level(29);
        for c in [0, 2, 4, 6, 8, 10] {
            place_1q(&mut sim, c, Placeable::RyDial, 0);
        }
        run_to_completion(&mut sim);
        assert_eq!(sim.sim_state, SimState::Success, "L29: {}", sim.status_msg);
        assert_eq!(sim.level_stars[&29], 3);
        assert!(sim.bloch_trails[0].len() >= 12);

        // L30: Graph Puzzle Optimizer (QAOA MaxCut on 0-1-2)
        sim.load_level(30);
        assert_eq!(sim.dial_angle_tenths, 600);
        for q in 0..3 {
            place_1q(&mut sim, 7, Placeable::RxDial, q);
        }
        run_to_completion(&mut sim);
        assert_eq!(sim.sim_state, SimState::Success, "L30: {}", sim.status_msg);
        assert_eq!(sim.level_stars[&30], 3);

        // L31: Teleporting a Gate (T-Gate Magic State Injection)
        sim.load_level(31);
        place_2q(&mut sim, 2, Placeable::Cnot, 0, 1);
        place_1q(&mut sim, 3, Placeable::Mcm, 1);
        run_to_completion(&mut sim);
        assert_eq!(sim.sim_state, SimState::Failed, "Magic injection without c->S fix must fail!");
        place_2q(&mut sim, 5, Placeable::CsFeed, 1, 0);
        run_to_completion(&mut sim);
        assert_eq!(sim.sim_state, SimState::Success, "L31: {}", sim.status_msg);
        assert_eq!(sim.level_stars[&31], 3);

        // L32: Protected Logical Gate ([[4,2,2]] Transversal CZ + Virtual-Z Finale)
        sim.load_level(32);
        place_2q(&mut sim, 5, Placeable::Cz, 0, 1);
        run_to_completion(&mut sim);
        assert_eq!(sim.sim_state, SimState::Failed, "Unpaired physical CZ must break [[4,2,2]] codespace!");
        place_2q(&mut sim, 5, Placeable::Cz, 2, 3);
        let (ns_before_z, vz_before) = sim.physical_schedule_ns();
        place_1q(&mut sim, 6, Placeable::Z, 0);
        place_1q(&mut sim, 6, Placeable::Z, 3);
        let (ns_after_z, vz_after) = sim.physical_schedule_ns();
        assert_eq!(ns_before_z, ns_after_z, "Virtual-Z gates must add 0ns physical pulse duration!");
        assert_eq!(vz_after, vz_before + 2);
        run_to_completion(&mut sim);
        assert_eq!(sim.sim_state, SimState::Success, "L32: {}", sim.status_msg);
        assert_eq!(sim.level_stars[&32], 3);

        assert_eq!(sim.completed_levels.len(), 33);
        assert_eq!(sim.total_stars(), 99);
    }

    #[test]
    fn blueprint_and_challenge_share_codec_roundtrip() {
        let mut bp = SandboxBlueprint::default();
        bp.challenge_goal = Some("Prepare |Phi+>".into());
        bp.challenge_par = Some(2);
        let frag = bp.to_share_fragment(true).expect("encode #challenge=");
        assert!(frag.starts_with("#challenge="));
        let (decoded, is_chal) = SandboxBlueprint::from_share_str(&frag).expect("decode #challenge=");
        assert!(is_chal);
        assert_eq!(decoded.name, bp.name);
        assert_eq!(decoded.ops.len(), bp.ops.len());

        let mut sim = ChipSim::new();
        sim.cert_student_name = "Ada <Lovelace>".into();
        let html = sim.generate_completion_certificate_html();
        assert!(html.contains("Ada &lt;Lovelace&gt;"));
        assert!(html.contains(&sim.certificate_verification_code()));
    }

    #[test]
    fn educator_challenge_builder_and_verification_receipt_roundtrip() {
        let mut sim = ChipSim::new();
        sim.enter_sandbox();
        sim.clear_sandbox();
        sim.resize_sandbox_grid(2, 8);
        sim.sandbox_bp.name = "Spin-Echo Bell Quiz".into();

        // Educator places a locked [FIXED] H gate on (0, 0), a T2* DRIFT hazard on (2, 0),
        // plus unlocked solution gates Echo on (1, 0) and CNOT on (3, 0->1).
        sim.sandbox_tool = SandboxTool::Gate(Placeable::H);
        sim.click_cell(0, 0);
        sim.sandbox_tool = SandboxTool::ToggleLock;
        sim.click_cell(0, 0);
        assert!(sim.op_at(0, 0).unwrap().fixed);

        sim.sandbox_tool = SandboxTool::Hazard(CellHazard::Dephase);
        sim.click_cell(2, 0);

        sim.sandbox_tool = SandboxTool::Gate(Placeable::Echo);
        sim.click_cell(1, 0);
        sim.sandbox_tool = SandboxTool::Gate(Placeable::Cnot);
        sim.click_cell(3, 0);
        sim.click_cell(3, 1);

        sim.sync_builder_from_sandbox();
        assert_eq!(sim.builder_par, 2);
        assert_eq!(sim.builder_inventory.get(&Placeable::Echo), Some(&1));
        assert_eq!(sim.builder_inventory.get(&Placeable::Cnot), Some(&1));
        assert_eq!(sim.builder_inventory.get(&Placeable::H), None);

        // Educator adds a decoy X gate to the budget and customizes prompt
        sim.builder_inventory.insert(Placeable::X, 1);
        sim.builder_goal = "Shield q[0] from T2* drift and entangle q[0]->q[1]!".into();
        let chal_bp = sim.build_challenge_blueprint();
        assert_eq!(chal_bp.ops.len(), 1, "Only locked H gate stays pre-wired on board");
        assert_eq!(chal_bp.hazards.len(), 1);

        // Student loads #challenge= link: fails empty, passes with 3 stars when solved!
        let frag = chal_bp.to_share_fragment(true).unwrap();
        let (student_bp, is_chal) = SandboxBlueprint::from_share_str(&frag).unwrap();
        assert!(is_chal);

        let mut student_sim = ChipSim::new();
        student_sim.cert_student_name = "Grace Hopper".into();
        student_sim.load_sandbox_blueprint(student_bp, true).unwrap();
        run_to_completion(&mut student_sim);
        assert_eq!(student_sim.sim_state, SimState::Failed);

        place_1q(&mut student_sim, 1, Placeable::Echo, 0);
        place_2q(&mut student_sim, 3, Placeable::Cnot, 0, 1);
        run_to_completion(&mut student_sim);
        assert_eq!(student_sim.sim_state, SimState::Success);
        assert_eq!(student_sim.compute_current_stars(), 3);

        let receipt = student_sim.active_challenge_receipt().expect("receipt");
        assert!(receipt.contains("Grace Hopper"));
        assert!(receipt.contains("QCC-"));

        // Educator authenticates genuine receipt and detects forged star tier
        sim.verify_student_input = receipt.clone();
        sim.verify_student_challenge_receipt(&chal_bp);
        assert!(sim.verify_student_result.as_ref().unwrap().0.starts_with("AUTHENTICATED:"));

        sim.verify_student_input = receipt.replace("Grace Hopper", "Mallory");
        sim.verify_student_challenge_receipt(&chal_bp);
        assert!(sim.verify_student_result.as_ref().unwrap().0.starts_with("INVALID PROOF:"));
    }

    #[test]
    fn click_and_drag_stroke_groups_into_single_undo_step() {
        let mut sim = ChipSim::new();
        sim.enter_sandbox();
        sim.clear_sandbox();
        sim.resize_sandbox_grid(4, 8);
        let undo_before = sim.undo_stack.len();

        // Paint H across rails q[0]..q[3] in one drag stroke
        for q in 0..4 {
            sim.apply_drag_cell(1, q, DragStrokeMode::PlaceGate(Placeable::H));
        }
        sim.end_drag_stroke();
        assert_eq!(sim.ops.len(), 4);
        assert_eq!(sim.undo_stack.len(), undo_before + 1);

        // Single Undo removes all 4 dragged gates at once!
        sim.undo();
        assert_eq!(sim.ops.len(), 0);

        // Redo restores all 4, then drag-erase removes all 4 in a single undoable stroke
        sim.redo();
        assert_eq!(sim.ops.len(), 4);
        for q in 0..4 {
            sim.apply_drag_cell(1, q, DragStrokeMode::Erase);
        }
        sim.end_drag_stroke();
        assert_eq!(sim.ops.len(), 0);
        sim.undo();
        assert_eq!(sim.ops.len(), 4);
    }

    #[test]
    fn all_labs_have_ascii_why_it_matters_explanations() {
        let levels = crate::levels::build_levels();
        assert_eq!(levels.len(), 33);
        for (idx, lvl) in levels.iter().enumerate() {
            assert!(
                lvl.why_it_matters.len() >= 180,
                "Lab {idx} ({}) why_it_matters is unexpectedly short",
                lvl.title
            );
            assert!(
                lvl.why_it_matters.is_ascii(),
                "Lab {idx} ({}) why_it_matters contains non-ASCII characters",
                lvl.title
            );
            assert!(
                lvl.why_it_matters.contains("THE BIG PICTURE:"),
                "Lab {idx} ({}) why_it_matters missing 'THE BIG PICTURE:' section",
                lvl.title
            );
        }
    }
}
