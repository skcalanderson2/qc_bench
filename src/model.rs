//! Core domain types, cryogenic QPU palette, gate definitions, and `#bp=` / `#challenge=` share codecs.

use egui::Color32;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

pub const BENCH_TILE_PX: f32 = 76.0;
pub const MAX_COLS: usize = 36;
pub const MAX_QUBITS: usize = 8;

// --- 15 mK Cryogenic QPU Dark Palette ---
pub const BG_DARK: Color32 = Color32::from_rgb(11, 15, 24);
pub const GRID_BG: Color32 = Color32::from_rgb(18, 24, 36);
pub const GRID_LINE: Color32 = Color32::from_rgb(33, 44, 62);
pub const CHIP_VIA: Color32 = Color32::from_rgb(13, 18, 28);
pub const SIDEBAR_BG: Color32 = Color32::from_rgb(16, 21, 32);
pub const PANEL_BG: Color32 = Color32::from_rgb(24, 33, 48);
pub const TEXT_WHITE: Color32 = Color32::from_rgb(238, 244, 252);
pub const TEXT_MUTED: Color32 = Color32::from_rgb(138, 154, 178);

pub const ACCENT_CYAN: Color32 = Color32::from_rgb(56, 189, 248);    // Hadamard / +1 Phase (0 deg)
pub const ACCENT_GREEN: Color32 = Color32::from_rgb(52, 211, 153);   // +i Phase (90 deg) / Fidelity OK / Echo
pub const ACCENT_RED: Color32 = Color32::from_rgb(244, 63, 94);      // Pauli-X / -1 Phase (180 deg) / Alert
pub const ACCENT_AMBER: Color32 = Color32::from_rgb(251, 191, 36);   // Cryo Gold / -i Phase (270 deg) / T-Gate
pub const ACCENT_PURPLE: Color32 = Color32::from_rgb(167, 139, 250); // Entanglement / CNOT / Bell / Sandbox
pub const ACCENT_TEAL: Color32 = Color32::from_rgb(45, 212, 191);    // Phase / QFT / Readout
pub const ACCENT_ORANGE: Color32 = Color32::from_rgb(251, 146, 60);  // Hardware / DRAG / Isolator / Faults
pub const RAIL_GOLD: Color32 = Color32::from_rgb(214, 172, 76);      // Superconducting Coplanar Waveguide
pub const WALL_COLOR: Color32 = Color32::from_rgb(46, 56, 74);

/// Initial quantum state prepared at the left SMA port of a qubit rail.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum InitState {
    Zero,     // |0>
    One,      // |1>
    Plus,     // |+> = (|0> + |1>) / sqrt(2)
    Minus,    // |-> = (|0> - |1>) / sqrt(2)
    PlusI,    // |+i> = (|0> + i|1>) / sqrt(2)
    ProbePsi, // Unknown state |psi> swept over 4 tomographic probes (|0>, |1>, |+>, |+i>)
}

impl InitState {
    pub fn label(self) -> &'static str {
        match self {
            InitState::Zero => "|0>",
            InitState::One => "|1>",
            InitState::Plus => "|+>",
            InitState::Minus => "|->",
            InitState::PlusI => "|+i>",
            InitState::ProbePsi => "|psi>",
        }
    }

    pub fn color(self) -> Color32 {
        match self {
            InitState::Zero => ACCENT_CYAN,
            InitState::One => ACCENT_RED,
            InitState::Plus => ACCENT_GREEN,
            InitState::Minus => ACCENT_AMBER,
            InitState::PlusI => ACCENT_TEAL,
            InitState::ProbePsi => ACCENT_PURPLE,
        }
    }

    pub fn cycle_next(self) -> Self {
        match self {
            InitState::Zero => InitState::One,
            InitState::One => InitState::Plus,
            InitState::Plus => InitState::Minus,
            InitState::Minus => InitState::PlusI,
            InitState::PlusI => InitState::ProbePsi,
            InitState::ProbePsi => InitState::Zero,
        }
    }
}

/// Placeable quantum logic gates and physical QPU error-mitigation modules.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub enum Placeable {
    // 1-Qubit Gates
    H,
    X,
    Y,
    Z,
    S,
    Sdg,
    T,
    Tdg,
    Ry45,
    RyM45,
    RxDial,
    RyDial,
    RzDial,
    // 2-Qubit Gates
    Cnot,
    Cz,
    Cp90,
    CpM90,
    Cp45,
    CpM45,
    Swap,
    // 3-Qubit Gates
    Ccx,
    Cswap,
    // QPU Physical Hardware & Mid-Circuit Feedforward
    Echo,
    Drag,
    Isol,
    Mcm,
    CxFeed,
    CzFeed,
    CsFeed,
}

impl Placeable {
    pub const ALL: [Placeable; 29] = [
        Placeable::H,
        Placeable::X,
        Placeable::Y,
        Placeable::Z,
        Placeable::S,
        Placeable::Sdg,
        Placeable::T,
        Placeable::Tdg,
        Placeable::Ry45,
        Placeable::RyM45,
        Placeable::RxDial,
        Placeable::RyDial,
        Placeable::RzDial,
        Placeable::Cnot,
        Placeable::Cz,
        Placeable::Cp90,
        Placeable::CpM90,
        Placeable::Cp45,
        Placeable::CpM45,
        Placeable::Swap,
        Placeable::Ccx,
        Placeable::Cswap,
        Placeable::Echo,
        Placeable::Drag,
        Placeable::Isol,
        Placeable::Mcm,
        Placeable::CxFeed,
        Placeable::CzFeed,
        Placeable::CsFeed,
    ];

    /// Number of distinct qubit rails required to place this operation (`1`, `2`, or `3`).
    pub fn arity(self) -> usize {
        match self {
            Placeable::H
            | Placeable::X
            | Placeable::Y
            | Placeable::Z
            | Placeable::S
            | Placeable::Sdg
            | Placeable::T
            | Placeable::Tdg
            | Placeable::Ry45
            | Placeable::RyM45
            | Placeable::RxDial
            | Placeable::RyDial
            | Placeable::RzDial
            | Placeable::Echo
            | Placeable::Drag
            | Placeable::Isol
            | Placeable::Mcm => 1,
            Placeable::Cnot
            | Placeable::Cz
            | Placeable::Cp90
            | Placeable::CpM90
            | Placeable::Cp45
            | Placeable::CpM45
            | Placeable::Swap
            | Placeable::CxFeed
            | Placeable::CzFeed
            | Placeable::CsFeed => 2,
            Placeable::Ccx | Placeable::Cswap => 3,
        }
    }

    pub fn is_angle_dial(self) -> bool {
        matches!(self, Placeable::RxDial | Placeable::RyDial | Placeable::RzDial)
    }

    /// Physical superconducting QPU execution duration in nanoseconds (`0` for Virtual-Z).
    pub fn pulse_ns(self) -> u32 {
        match self {
            Placeable::Z | Placeable::RzDial => 0, // Virtual-Z frame update in FPGA!
            Placeable::H
            | Placeable::X
            | Placeable::Y
            | Placeable::S
            | Placeable::Sdg
            | Placeable::T
            | Placeable::Tdg
            | Placeable::Ry45
            | Placeable::RyM45
            | Placeable::RxDial
            | Placeable::RyDial
            | Placeable::Drag
            | Placeable::Isol => 20,
            Placeable::Echo => 40,
            Placeable::Cnot
            | Placeable::Cz
            | Placeable::Cp90
            | Placeable::CpM90
            | Placeable::Cp45
            | Placeable::CpM45 => 60,
            Placeable::CxFeed | Placeable::CzFeed | Placeable::CsFeed => 80,
            Placeable::Swap => 140,
            Placeable::Ccx | Placeable::Cswap => 220,
            Placeable::Mcm => 350,
        }
    }

    pub fn name(self) -> &'static str {
        match self {
            Placeable::H => "Hadamard (H)",
            Placeable::X => "Pauli-X (NOT)",
            Placeable::Y => "Pauli-Y",
            Placeable::Z => "Pauli-Z (Virt-Z)",
            Placeable::S => "Phase S (+90)",
            Placeable::Sdg => "Phase S+ (-90)",
            Placeable::T => "Magic T (+45)",
            Placeable::Tdg => "Magic T+ (-45)",
            Placeable::Ry45 => "Rotate Ry(+45)",
            Placeable::RyM45 => "Rotate Ry(-45)",
            Placeable::RxDial => "Dial Rx(deg)",
            Placeable::RyDial => "Dial Ry(deg)",
            Placeable::RzDial => "Dial Rz(deg)",
            Placeable::Cnot => "CNOT (CX)",
            Placeable::Cz => "Controlled-Z",
            Placeable::Cp90 => "Ctrl-Phase CS",
            Placeable::CpM90 => "Ctrl-Phase CS+",
            Placeable::Cp45 => "Ctrl-Phase CT",
            Placeable::CpM45 => "Ctrl-Phase CT+",
            Placeable::Swap => "SWAP Router",
            Placeable::Ccx => "Toffoli (CCX)",
            Placeable::Cswap => "Fredkin (CSWAP)",
            Placeable::Echo => "Spin-Echo (DD)",
            Placeable::Drag => "DRAG Calibrator",
            Placeable::Isol => "ZZ Isolator",
            Placeable::Mcm => "Mid-Readout",
            Placeable::CxFeed => "Feedforward X",
            Placeable::CzFeed => "Feedforward Z",
            Placeable::CsFeed => "Feedforward S",
        }
    }

    pub fn badge(self) -> &'static str {
        match self {
            Placeable::H => "H",
            Placeable::X => "X",
            Placeable::Y => "Y",
            Placeable::Z => "Z",
            Placeable::S => "S",
            Placeable::Sdg => "S+",
            Placeable::T => "T",
            Placeable::Tdg => "T+",
            Placeable::Ry45 => "Ry+",
            Placeable::RyM45 => "Ry-",
            Placeable::RxDial => "Rx",
            Placeable::RyDial => "Ry",
            Placeable::RzDial => "Rz",
            Placeable::Cnot => "CX",
            Placeable::Cz => "CZ",
            Placeable::Cp90 => "CS",
            Placeable::CpM90 => "CS+",
            Placeable::Cp45 => "CT",
            Placeable::CpM45 => "CT+",
            Placeable::Swap => "SWP",
            Placeable::Ccx => "CCX",
            Placeable::Cswap => "CSW",
            Placeable::Echo => "ECH",
            Placeable::Drag => "DRG",
            Placeable::Isol => "ISO",
            Placeable::Mcm => "MCM",
            Placeable::CxFeed => "c->X",
            Placeable::CzFeed => "c->Z",
            Placeable::CsFeed => "c->S",
        }
    }

    pub fn desc(self) -> &'static str {
        match self {
            Placeable::H => "50/50 blend: |0>->|+>, |1>->|->",
            Placeable::X => "Flips OFF <-> ON (|0> <-> |1>)",
            Placeable::Y => "Flips bit + twists wave 90 deg",
            Placeable::Z => "Flips wave sign '+' <-> '-' (0ns)",
            Placeable::S => "Spins equator angle +90 deg (+i)",
            Placeable::Sdg => "Spins equator angle -90 deg (-i)",
            Placeable::T => "Spins equator angle +45 deg",
            Placeable::Tdg => "Spins equator angle -45 deg",
            Placeable::Ry45 => "Tilts globe needle +45 deg",
            Placeable::RyM45 => "Tilts globe needle -45 deg",
            Placeable::RxDial => "Custom X-axis tilt (-180..+180 deg)",
            Placeable::RyDial => "Custom Y-axis tilt (-180..+180 deg)",
            Placeable::RzDial => "Custom Z-phase spin (0ns Virt-Z)",
            Placeable::Cnot => "2 clicks: Control (*) -> flip Target",
            Placeable::Cz => "2 clicks: '-' sign when both are 1",
            Placeable::Cp90 => "2 clicks: +90 deg when both are 1",
            Placeable::CpM90 => "2 clicks: -90 deg when both are 1",
            Placeable::Cp45 => "2 clicks: +45 deg when both are 1",
            Placeable::CpM45 => "2 clicks: -45 deg when both are 1",
            Placeable::Swap => "2 clicks: trade states of two rails",
            Placeable::Ccx => "3 clicks: if BOTH 1 -> flip 3rd rail",
            Placeable::Cswap => "3 clicks: if 1 -> trade two rails",
            Placeable::Echo => "Cancels 2 amber T2* DRIFT squares",
            Placeable::Drag => "Shields rail from orange ANHARM loss",
            Placeable::Isol => "Shields rail from purple ZZ crosstalk",
            Placeable::Mcm => "Checks rail mid-way into wire c[q]",
            Placeable::CxFeed => "2 clicks: if c[q]==1 -> flip target",
            Placeable::CzFeed => "2 clicks: if c[q]==1 -> sign-flip tgt",
            Placeable::CsFeed => "2 clicks: if c[q]==1 -> +90 S on tgt",
        }
    }

    pub fn doc_key(self) -> &'static str {
        match self {
            Placeable::H => "H",
            Placeable::X => "X",
            Placeable::Y => "Y",
            Placeable::Z => "Z",
            Placeable::S => "S",
            Placeable::Sdg => "SDG",
            Placeable::T => "T",
            Placeable::Tdg => "TDG",
            Placeable::Ry45 => "RY45",
            Placeable::RyM45 => "RYM45",
            Placeable::RxDial | Placeable::RyDial | Placeable::RzDial => "RDIAL",
            Placeable::Cnot => "CNOT",
            Placeable::Cz => "CZ",
            Placeable::Cp90 => "CP90",
            Placeable::CpM90 => "CPM90",
            Placeable::Cp45 => "CP45",
            Placeable::CpM45 => "CPM45",
            Placeable::Swap => "SWAP",
            Placeable::Ccx => "CCX",
            Placeable::Cswap => "CSWAP",
            Placeable::Echo => "ECHO",
            Placeable::Drag => "DRAG",
            Placeable::Isol => "ISOL",
            Placeable::Mcm => "MCM",
            Placeable::CxFeed => "CXFEED",
            Placeable::CzFeed => "CZFEED",
            Placeable::CsFeed => "CSFEED",
        }
    }

    pub fn color(self) -> Color32 {
        match self {
            Placeable::H => ACCENT_CYAN,
            Placeable::X => ACCENT_RED,
            Placeable::Y => ACCENT_ORANGE,
            Placeable::Z | Placeable::RzDial => ACCENT_TEAL,
            Placeable::S | Placeable::Sdg => ACCENT_GREEN,
            Placeable::T | Placeable::Tdg => ACCENT_AMBER,
            Placeable::Ry45 | Placeable::RyM45 | Placeable::RyDial => Color32::from_rgb(125, 211, 252),
            Placeable::RxDial => ACCENT_ORANGE,
            Placeable::Cnot | Placeable::Ccx => ACCENT_PURPLE,
            Placeable::Cz => Color32::from_rgb(192, 132, 252),
            Placeable::Cp90 | Placeable::CpM90 | Placeable::Cp45 | Placeable::CpM45 => ACCENT_TEAL,
            Placeable::Swap | Placeable::Cswap => RAIL_GOLD,
            Placeable::Echo => ACCENT_GREEN,
            Placeable::Drag | Placeable::Isol => ACCENT_ORANGE,
            Placeable::Mcm | Placeable::CxFeed | Placeable::CzFeed | Placeable::CsFeed => ACCENT_AMBER,
        }
    }

    /// Whether this gate requires physical QPU coupler adjacency on topology-restricted levels.
    pub fn requires_coupler(self) -> bool {
        matches!(
            self,
            Placeable::Cnot
                | Placeable::Cz
                | Placeable::Cp90
                | Placeable::CpM90
                | Placeable::Cp45
                | Placeable::CpM45
                | Placeable::Swap
        )
    }
}

fn is_zero_i32(v: &i32) -> bool {
    *v == 0
}

/// Concrete gate instance placed in a specific nanosecond column `col`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct PlacedOp {
    pub col: usize,
    pub kind: Placeable,
    /// `qubits[0]` = target (for 1Q) or control-1 (for 2Q/3Q);
    /// `qubits[1]` = target (for 2Q) or control-2 / swap-A (for 3Q);
    /// `qubits[2]` = target / swap-B (for 3Q).
    pub qubits: [usize; 3],
    pub fixed: bool,
    /// Optional rotation angle in tenths of a degree (`-1800..=1800`) for `RxDial`/`RyDial`/`RzDial`.
    #[serde(default, skip_serializing_if = "is_zero_i32")]
    pub angle_tenths: i32,
}

impl PlacedOp {
    pub fn single(col: usize, kind: Placeable, q: usize, fixed: bool) -> Self {
        Self {
            col,
            kind,
            qubits: [q, q, q],
            fixed,
            angle_tenths: if kind.is_angle_dial() { 450 } else { 0 },
        }
    }

    pub fn dial(col: usize, kind: Placeable, q: usize, angle_tenths: i32, fixed: bool) -> Self {
        Self {
            col,
            kind,
            qubits: [q, q, q],
            fixed,
            angle_tenths: angle_tenths.clamp(-1800, 1800),
        }
    }

    pub fn two(col: usize, kind: Placeable, q0: usize, q1: usize, fixed: bool) -> Self {
        Self {
            col,
            kind,
            qubits: [q0, q1, q1],
            fixed,
            angle_tenths: 0,
        }
    }

    pub fn three(col: usize, kind: Placeable, q0: usize, q1: usize, q2: usize, fixed: bool) -> Self {
        Self {
            col,
            kind,
            qubits: [q0, q1, q2],
            fixed,
            angle_tenths: 0,
        }
    }

    pub fn angle_degrees(&self) -> f64 {
        (self.angle_tenths as f64) * 0.1
    }

    pub fn active_qubits(&self) -> &[usize] {
        &self.qubits[..self.kind.arity()]
    }

    pub fn touches_qubit(&self, q: usize) -> bool {
        self.active_qubits().contains(&q)
    }

    pub fn span_range(&self) -> (usize, usize) {
        let qs = self.active_qubits();
        let min_q = qs.iter().copied().min().unwrap_or(0);
        let max_q = qs.iter().copied().max().unwrap_or(0);
        (min_q, max_q)
    }
}

/// Environmental QPU chip hazards or locked cryostat cells on `(col, qubit)`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum CellHazard {
    Dephase,        // T2* magnetic flux drift (+90 deg Z-phase error unless cancelled by ECHO)
    T1Decay,        // Thermal relaxation (-12% excited-state fidelity)
    Anharm,         // Transmon |2>-leakage zone (-28% fidelity on gates unless DRAG armed)
    ZzCrosstalk,    // Parasitic ZZ coupling with q+1 (-90 deg on |11> unless ISOL armed)
    OfflineSlot,    // Blocked/cryo-clamped cell where user cannot place gates
    PhaseBomb,      // Elitzur-Vaidman live bomb: collapses/explodes if |1> probability hits it!
}

impl CellHazard {
    pub fn label(self) -> &'static str {
        match self {
            CellHazard::Dephase => "T2* DRIFT",
            CellHazard::T1Decay => "T1 LOSS",
            CellHazard::Anharm => "ANHARM",
            CellHazard::ZzCrosstalk => "ZZ X-TALK",
            CellHazard::OfflineSlot => "CLAMPED",
            CellHazard::PhaseBomb => "BOMB",
        }
    }

    pub fn doc_key(self) -> &'static str {
        match self {
            CellHazard::Dephase => "DEPHASE",
            CellHazard::T1Decay => "T1_DECAY",
            CellHazard::Anharm => "ANHARM",
            CellHazard::ZzCrosstalk => "ZZ_XTALK",
            CellHazard::OfflineSlot => "CLAMPED",
            CellHazard::PhaseBomb => "BOMB",
        }
    }

    pub fn color(self) -> Color32 {
        match self {
            CellHazard::Dephase => ACCENT_AMBER,
            CellHazard::T1Decay => ACCENT_RED,
            CellHazard::Anharm => ACCENT_ORANGE,
            CellHazard::ZzCrosstalk => ACCENT_PURPLE,
            CellHazard::OfflineSlot => WALL_COLOR,
            CellHazard::PhaseBomb => ACCENT_RED,
        }
    }
}

/// Multi-rail black-box unitary or QEC fault injector locked at column `col`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum FixedBlockKind {
    DeutschOracle,                  // Balanced 1-bit oracle on (q0, q1): f(x) = x XOR 1
    BernsteinOracle { secret: u8 }, // Inner-product oracle f(x) = s . x mod 2 into bottom ancilla
    Grover2Q { marked: u8 },        // 2-qubit phase oracle flipping sign of |marked>
    Grover3Q { marked: u8 },        // 3-qubit phase oracle flipping sign of |marked>
    ShorMod4,                       // 4-qubit modular oracle (phi = 3/8)
    BitFlipFault3Q,                 // 3-qubit QEC fault channel testing I, X0, X1, X2
    PhaseFlipFault3Q,               // 3-qubit QEC fault channel testing I, Z0, Z1, Z2
    Code422Fault,                   // 4-qubit [[4,2,2]] fault channel testing I, X0..X3, Z0..Z3
    QpeEigenphase5,                 // 4-qubit QPE Controlled-U^(4,2,1) ladder (phi = 5/8 = 225 deg)
}

impl FixedBlockKind {
    pub fn title(self) -> &'static str {
        match self {
            FixedBlockKind::DeutschOracle => "ORACLE U_f",
            FixedBlockKind::BernsteinOracle { .. } => "BV ORACLE",
            FixedBlockKind::Grover2Q { .. } | FixedBlockKind::Grover3Q { .. } => "GROVER U_w",
            FixedBlockKind::ShorMod4 => "SHOR U_mod",
            FixedBlockKind::BitFlipFault3Q => "X-FAULT CH",
            FixedBlockKind::PhaseFlipFault3Q => "Z-FAULT CH",
            FixedBlockKind::Code422Fault => "X/Z GLITCH",
            FixedBlockKind::QpeEigenphase5 => "CTRL-U^4,2,1",
        }
    }

    pub fn doc_key(self) -> &'static str {
        match self {
            FixedBlockKind::DeutschOracle | FixedBlockKind::BernsteinOracle { .. } => "ORACLE_UF",
            FixedBlockKind::Grover2Q { .. } | FixedBlockKind::Grover3Q { .. } => "ORACLE_GROVER",
            FixedBlockKind::ShorMod4 => "ORACLE_SHOR",
            FixedBlockKind::BitFlipFault3Q | FixedBlockKind::PhaseFlipFault3Q => "QEC_FAULT",
            FixedBlockKind::Code422Fault => "CODE_422",
            FixedBlockKind::QpeEigenphase5 => "ORACLE_QPE",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct FixedBlock {
    pub col: usize,
    pub q_start: usize,
    pub q_end: usize,
    pub kind: FixedBlockKind,
}

/// Goal verification condition for a campaign level or custom challenge.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum TargetSpec {
    /// Exact pure statevector overlap `|<goal|psi>|^2 >= min_fidelity` across all qubits.
    /// Each entry is `(basis_index, re, im)` before automatic normalization.
    FullState {
        label: String,
        terms: Vec<(usize, f64, f64)>,
        min_fidelity: f64,
    },
    /// Reduced-state fidelity on `qubit` matching a single-qubit state `(a0_re, a0_im, a1_re, a1_im)`.
    SingleQubitState {
        label: String,
        qubit: usize,
        alpha: (f64, f64),
        beta: (f64, f64),
        min_fidelity: f64,
    },
    /// Basis measurement probability on `measured_qubits` (in rail order) equals `target_bits`
    /// with probability `>= min_prob` (e.g., Deutsch, Bernstein-Vazirani, Grover).
    BasisProbability {
        label: String,
        measured_qubits: Vec<usize>,
        target_bits: usize,
        min_prob: f64,
    },
    /// Quantum state transfer / QEC verification: `InitState::ProbePsi` on `src_qubit` must arrive intact
    /// on `dst_qubit` across all 4 tomographic probes (`|0>, |1>, |+>, |+i>`) AND all active fault branches!
    ChannelTransfer {
        label: String,
        src_qubit: usize,
        dst_qubit: usize,
        min_fidelity: f64,
    },
    /// CHSH Bell Game on `(q_alice, q_bob)`: evaluates all 4 classical challenge settings `(x, y) in {0,1}^2`
    /// where `x=1` applies an extra `H` test prompt on Alice and `y=1` tests Bob's basis; checks `S >= min_s`
    /// (or checks exact CHSH correlation `S = 2*sqrt(2) ~ 2.828` on prepared Bell + basis rotation!).
    ChshGame {
        label: String,
        min_win_prob: f64,
    },
    /// Shor Period-Finding spectrum on `counting_qubits` (`q0, q1, q2`): requires uniform peaks strictly
    /// on even multiples `k in {0, 2, 4, 6}` (period `r = 8 / 2 = 4`) with `>= min_prob` total support
    /// and `< 0.03` leakage on odd frequencies.
    ShorPeriod4Spectrum {
        label: String,
        counting_qubits: [usize; 3],
        min_prob: f64,
    },
    /// Quantum SWAP Test on ancilla `ancilla_qubit`: requires `P(ancilla == 0) >= min_p0` AND coherent
    /// sensitivity verified against an orthogonal control probe (`P_orth(0) <= 0.55`) so players cannot cheat!
    SwapTest {
        label: String,
        ancilla_qubit: usize,
    },
    /// Reduced 2-qubit Bell pair `|Phi+> = (|00> + |11>)/sqrt(2)` fidelity on `(qa, qb)` across all branches
    /// (used for On-Chip Entanglement Swapping where middle partner rails are measured mid-circuit).
    SubregisterBellPair {
        label: String,
        qa: usize,
        qb: usize,
        min_fidelity: f64,
    },
    /// `[[4,2,2]]` Error-Detecting Code verifier: checks intact 2-qubit logical state on `(q[0], q[1])`
    /// with `(q[2], q[3]) == |00>` when fault-free, AND 100% syndrome alarm on `q[2]` (for X0..X3)
    /// and `q[3]` (for Z0..Z3)!
    ErrorDetect422 {
        label: String,
        min_fidelity: f64,
    },
    /// Elitzur-Vaidman Counterfactual Bomb Tester (`Level 29`): requires empty dud crate to flip `q[qubit]`
    /// to `|1>` (`>= 99%`) while live `PhaseBomb` crate survives unexploded on `|0>` (`>= min_safe_prob`).
    BombTester {
        label: String,
        qubit: usize,
        min_safe_prob: f64,
    },
    /// Combined probability across multiple winning basis bitstrings (e.g. `QAOA` MaxCut `|010> + |101>`).
    BasisSubsetProbability {
        label: String,
        measured_qubits: Vec<usize>,
        target_bitstrings: Vec<usize>,
        min_prob: f64,
    },
    /// `T`-Gate Magic State Injection verifier (`Level 31`): checks across all 4 tomographic probes (`|0>, |1>, |+>, |+i>`)
    /// that `data_qubit` receives an exact `+45 deg` `T` rotation across every mid-circuit measurement branch!
    MagicStateInjection {
        label: String,
        data_qubit: usize,
        min_fidelity: f64,
    },
    /// `[[4,2,2]]` Transversal Logical Gate verifier (`Level 32`): checks that the encoded block executes
    /// the target logical unitary `expected_terms` when fault-free AND still catches all 8 single-rail X/Z faults!
    LogicalGate422 {
        label: String,
        expected_terms: Vec<(usize, f64, f64)>,
        min_fidelity: f64,
    },
    /// Free-Build Sandbox mode (exploratory readout, always displays live fidelity/entropy).
    Sandbox,
}

impl TargetSpec {
    pub fn short_badge(&self) -> &str {
        match self {
            TargetSpec::FullState { label, .. }
            | TargetSpec::SingleQubitState { label, .. }
            | TargetSpec::BasisProbability { label, .. }
            | TargetSpec::ChannelTransfer { label, .. }
            | TargetSpec::ChshGame { label, .. }
            | TargetSpec::ShorPeriod4Spectrum { label, .. }
            | TargetSpec::SwapTest { label, .. }
            | TargetSpec::SubregisterBellPair { label, .. }
            | TargetSpec::ErrorDetect422 { label, .. }
            | TargetSpec::BombTester { label, .. }
            | TargetSpec::BasisSubsetProbability { label, .. }
            | TargetSpec::MagicStateInjection { label, .. }
            | TargetSpec::LogicalGate422 { label, .. } => label.as_str(),
            TargetSpec::Sandbox => "SANDBOX EXPLORER",
        }
    }
}

/// Static campaign level definition.
#[derive(Debug, Clone)]
pub struct LevelDef {
    pub title: &'static str,
    pub subtitle: &'static str,
    pub briefing: &'static str,
    pub why_it_matters: &'static str,
    pub hint_nudge: &'static str,
    pub hint_tactical: &'static str,
    pub goal_text: &'static str,
    pub num_qubits: usize,
    pub num_cols: usize,
    pub init_states: Vec<InitState>,
    /// Allowed coupler pairs `(qa, qb)` if `restricted_topology` is true.
    pub restricted_topology: bool,
    pub couplers: Vec<(usize, usize)>,
    /// Per-idle-column T1 coherence decay rate (`0.0` on ideal algorithm levels).
    pub idle_t1_loss: f64,
    pub inventory: BTreeMap<Placeable, u32>,
    pub fixed_ops: Vec<PlacedOp>,
    pub hazards: Vec<(usize, usize, CellHazard)>,
    pub fixed_blocks: Vec<FixedBlock>,
    pub target: TargetSpec,
    pub par_gates: usize,
    pub par_depth: usize,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SimState {
    Ready,
    Running,
    Success,
    Failed,
}

impl SimState {
    pub fn label(self) -> &'static str {
        match self {
            SimState::Ready => "READY",
            SimState::Running => "PULSING",
            SimState::Success => "VERIFIED",
            SimState::Failed => "DECOHERED",
        }
    }

    pub fn colors(self) -> (Color32, Color32) {
        match self {
            SimState::Ready => (ACCENT_CYAN, Color32::from_rgb(16, 36, 52)),
            SimState::Running => (ACCENT_AMBER, Color32::from_rgb(48, 36, 14)),
            SimState::Success => (ACCENT_GREEN, Color32::from_rgb(14, 44, 34)),
            SimState::Failed => (ACCENT_RED, Color32::from_rgb(48, 18, 26)),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SandboxTab {
    SingleQ,
    MultiQ,
    Hardware,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SandboxTool {
    Gate(Placeable),
    Hazard(CellHazard),
    CycleInit,
    ToggleCoupler,
    ToggleLock,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SandboxShareTab {
    ShareImport,
    ChallengeBuilder,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ChallengeTargetKind {
    FullState,
    SingleQubit,
    BasisProb,
    ChannelTransfer,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Overlay {
    None,
    Level(usize),
    Why(usize),
    Comp(&'static str),
    UiHelp,
    Glossary,
    Inspector,
    SandboxShare,
    ChallengeInfo,
    LabReport,
    #[cfg(not(target_arch = "wasm32"))]
    Update,
}

pub struct HardwareDoc {
    pub key: &'static str,
    pub title: &'static str,
    pub color: Color32,
    pub matrix_ascii: &'static str,
    pub physics: &'static str,
    pub rule: &'static str,
    pub tip: &'static str,
}

/// Shareable Sandbox or Educator Challenge blueprint (`#bp=<base64url>` / `#challenge=<base64url>`).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SandboxBlueprint {
    pub name: String,
    pub num_qubits: usize,
    pub num_cols: usize,
    pub init_states: Vec<InitState>,
    #[serde(default)]
    pub restricted_topology: bool,
    #[serde(default)]
    pub couplers: Vec<(usize, usize)>,
    #[serde(default)]
    pub ops: Vec<PlacedOp>,
    #[serde(default)]
    pub hazards: Vec<(usize, usize, CellHazard)>,
    #[serde(default)]
    pub fixed_blocks: Vec<FixedBlock>,
    /// Optional Educator Challenge fields (`#challenge=`):
    #[serde(default)]
    pub challenge_goal: Option<String>,
    #[serde(default)]
    pub challenge_inventory: Option<BTreeMap<Placeable, u32>>,
    #[serde(default)]
    pub challenge_target: Option<TargetSpec>,
    #[serde(default)]
    pub challenge_par: Option<usize>,
}

impl Default for SandboxBlueprint {
    fn default() -> Self {
        Self {
            name: "Bell & Phase Lab".to_string(),
            num_qubits: 3,
            num_cols: 12,
            init_states: vec![InitState::Zero; 3],
            restricted_topology: false,
            couplers: vec![(0, 1), (1, 2)],
            ops: vec![
                PlacedOp::single(1, Placeable::H, 0, false),
                PlacedOp::two(3, Placeable::Cnot, 0, 1, false),
            ],
            hazards: Vec::new(),
            fixed_blocks: Vec::new(),
            challenge_goal: None,
            challenge_inventory: None,
            challenge_target: None,
            challenge_par: None,
        }
    }
}

const B64_TABLE: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789-_";

pub fn base64url_encode(data: &[u8]) -> String {
    let mut out = String::with_capacity((data.len() * 4).div_ceil(3));
    let mut i = 0;
    while i + 3 <= data.len() {
        let n = ((data[i] as u32) << 16) | ((data[i + 1] as u32) << 8) | (data[i + 2] as u32);
        out.push(B64_TABLE[((n >> 18) & 63) as usize] as char);
        out.push(B64_TABLE[((n >> 12) & 63) as usize] as char);
        out.push(B64_TABLE[((n >> 6) & 63) as usize] as char);
        out.push(B64_TABLE[(n & 63) as usize] as char);
        i += 3;
    }
    let rem = data.len() - i;
    if rem == 1 {
        let n = (data[i] as u32) << 16;
        out.push(B64_TABLE[((n >> 18) & 63) as usize] as char);
        out.push(B64_TABLE[((n >> 12) & 63) as usize] as char);
    } else if rem == 2 {
        let n = ((data[i] as u32) << 16) | ((data[i + 1] as u32) << 8);
        out.push(B64_TABLE[((n >> 18) & 63) as usize] as char);
        out.push(B64_TABLE[((n >> 12) & 63) as usize] as char);
        out.push(B64_TABLE[((n >> 6) & 63) as usize] as char);
    }
    out
}

pub fn base64url_decode(s: &str) -> Result<Vec<u8>, String> {
    let clean: Vec<u8> = s
        .bytes()
        .filter(|b| !b.is_ascii_whitespace() && *b != b'=')
        .collect();
    let mut out = Vec::with_capacity(clean.len() * 3 / 4);
    let val = |b: u8| -> Result<u32, String> {
        match b {
            b'A'..=b'Z' => Ok((b - b'A') as u32),
            b'a'..=b'z' => Ok((b - b'a' + 26) as u32),
            b'0'..=b'9' => Ok((b - b'0' + 52) as u32),
            b'-' | b'+' => Ok(62),
            b'_' | b'/' => Ok(63),
            _ => Err(format!("Invalid base64url character: {}", b as char)),
        }
    };
    let mut i = 0;
    while i + 4 <= clean.len() {
        let n = (val(clean[i])? << 18)
            | (val(clean[i + 1])? << 12)
            | (val(clean[i + 2])? << 6)
            | val(clean[i + 3])?;
        out.push(((n >> 16) & 0xFF) as u8);
        out.push(((n >> 8) & 0xFF) as u8);
        out.push((n & 0xFF) as u8);
        i += 4;
    }
    let rem = clean.len() - i;
    if rem == 2 {
        let n = (val(clean[i])? << 18) | (val(clean[i + 1])? << 12);
        out.push(((n >> 16) & 0xFF) as u8);
    } else if rem == 3 {
        let n = (val(clean[i])? << 18) | (val(clean[i + 1])? << 12) | (val(clean[i + 2])? << 6);
        out.push(((n >> 16) & 0xFF) as u8);
        out.push(((n >> 8) & 0xFF) as u8);
    } else if rem == 1 {
        return Err("Truncated base64url payload.".to_string());
    }
    Ok(out)
}

impl SandboxBlueprint {
    pub fn to_share_fragment(&self, as_challenge: bool) -> Result<String, String> {
        let json = serde_json::to_vec(self).map_err(|e| e.to_string())?;
        let prefix = if as_challenge { "#challenge=" } else { "#bp=" };
        Ok(format!("{prefix}{}", base64url_encode(&json)))
    }

    pub fn from_share_str(input: &str) -> Result<(Self, bool), String> {
        let trimmed = input.trim();
        let (b64, is_chal) = if let Some((_, rhs)) = trimmed.split_once("#challenge=") {
            (rhs, true)
        } else if let Some((_, rhs)) = trimmed.split_once("#bp=") {
            (rhs, false)
        } else if trimmed.starts_with('{') {
            let bp: Self = serde_json::from_str(trimmed).map_err(|e| e.to_string())?;
            let chal = bp.challenge_inventory.is_some();
            return Ok((bp, chal));
        } else {
            (trimmed, false)
        };
        let payload = b64.split('&').next().unwrap_or(b64);
        let raw = base64url_decode(payload)?;
        let bp: Self = serde_json::from_slice(&raw).map_err(|e| format!("Blueprint JSON error: {e}"))?;
        if bp.num_qubits == 0 || bp.num_qubits > MAX_QUBITS || bp.num_cols == 0 || bp.num_cols > MAX_COLS {
            return Err("Blueprint dimensions out of supported QPU bounds.".to_string());
        }
        let chal = is_chal || bp.challenge_inventory.is_some();
        Ok((bp, chal))
    }
}

pub fn hex_upper(bytes: &[u8]) -> String {
    const HEX: &[u8; 16] = b"0123456789ABCDEF";
    let mut s = String::with_capacity(bytes.len() * 2);
    for &b in bytes {
        s.push(HEX[(b >> 4) as usize] as char);
        s.push(HEX[(b & 0x0F) as usize] as char);
    }
    s
}
