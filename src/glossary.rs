//! Searchable Quantum Computing Terminology, Algorithm & QPU Hardware Glossary (`[T]`).

use crate::model::*;
use egui::Color32;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GlossaryCategory {
    All,
    Foundations,
    Gates,
    Algorithms,
    Hardware,
    ErrorCorrection,
}

impl GlossaryCategory {
    pub const ALL_TABS: [GlossaryCategory; 6] = [
        GlossaryCategory::All,
        GlossaryCategory::Foundations,
        GlossaryCategory::Gates,
        GlossaryCategory::Algorithms,
        GlossaryCategory::Hardware,
        GlossaryCategory::ErrorCorrection,
    ];

    pub fn label(self) -> &'static str {
        match self {
            GlossaryCategory::All => "ALL",
            GlossaryCategory::Foundations => "STATES",
            GlossaryCategory::Gates => "GATES",
            GlossaryCategory::Algorithms => "ALGORITHMS",
            GlossaryCategory::Hardware => "QPU CRYO",
            GlossaryCategory::ErrorCorrection => "QEC",
        }
    }

    pub fn color(self) -> Color32 {
        match self {
            GlossaryCategory::All => TEXT_WHITE,
            GlossaryCategory::Foundations => ACCENT_CYAN,
            GlossaryCategory::Gates => ACCENT_GREEN,
            GlossaryCategory::Algorithms => ACCENT_PURPLE,
            GlossaryCategory::Hardware => ACCENT_ORANGE,
            GlossaryCategory::ErrorCorrection => ACCENT_AMBER,
        }
    }
}

pub struct GlossaryEntry {
    pub abbr: &'static str,
    pub term: &'static str,
    pub category: GlossaryCategory,
    pub summary: &'static str,
    pub bench_context: &'static str,
}

#[derive(Debug, Default)]
pub struct GlossaryState {
    pub query: String,
    pub category: Option<GlossaryCategory>,
}

impl GlossaryState {
    pub fn active_category(&self) -> GlossaryCategory {
        self.category.unwrap_or(GlossaryCategory::All)
    }
}

pub const GLOSSARY_TERMS: &[GlossaryEntry] = &[
    GlossaryEntry {
        abbr: "|psi>",
        term: "Qubit & Statevector",
        category: GlossaryCategory::Foundations,
        summary: "A two-level quantum system |psi> = alpha|0> + beta|1> where alpha and beta are complex probability amplitudes satisfying |alpha|^2 + |beta|^2 = 1. Across n qubits, the register spans a 2^n-dimensional complex Hilbert space.",
        bench_context: "Shown live in the bottom-left Statevector Spectrum and full Dirac ket readout in the Inspector [K].",
    },
    GlossaryEntry {
        abbr: "BLOCH",
        term: "Bloch Sphere & Reduced Purity",
        category: GlossaryCategory::Foundations,
        summary: "Geometric representation of a single-qubit state as a 3D vector (x, y, z) inside the unit ball. Pure unentangled states sit on the surface (r = 1); entangled qubits have mixed partial traces that shrink toward the center (r = 0 for a Bell pair).",
        bench_context: "Rendered in the center telemetry pane; watch the vector contract to zero when entanglement chords ignite on Level 7!",
    },
    GlossaryEntry {
        abbr: "SUP",
        term: "Quantum Superposition",
        category: GlossaryCategory::Foundations,
        summary: "A coherent linear combination of computational basis states (such as |+> = (|0> + |1>)/sqrt(2)). Unlike a classical coin toss, superposition preserves relative complex phase, enabling constructive and destructive wave interference.",
        bench_context: "Created from |0> using Hadamard (H) or Ry(+45) gates in Act I.",
    },
    GlossaryEntry {
        abbr: "PHASE",
        term: "Relative Quantum Phase",
        category: GlossaryCategory::Foundations,
        summary: "The angle arg(beta/alpha) between basis amplitudes. Relative phase cannot be seen by direct Z-basis measurement alone, but governs whether paths add constructively or cancel destructively at subsequent Hadamard interferometers.",
        bench_context: "Encoded by color (+1 cyan, +i green, -1 red, -i amber) and explicit compass ticks in A11Y Mode [C].",
    },
    GlossaryEntry {
        abbr: "BORN",
        term: "Born Rule & Shot Noise",
        category: GlossaryCategory::Foundations,
        summary: "Projective measurement collapses |psi> = sum c_x |x> onto basis outcome x with probability P(x) = |c_x|^2. Real QPUs estimate P(x) by repeating the circuit hundreds or thousands of 'shots'.",
        bench_context: "Click SAMPLE 1024 SHOTS in the Quantum Inspector [K] to observe empirical shot statistics.",
    },
    GlossaryEntry {
        abbr: "EPR",
        term: "Entanglement & Bell States",
        category: GlossaryCategory::Foundations,
        summary: "Non-separable multi-qubit correlations (|Phi+>, |Phi->, |Psi+>, |Psi->) that cannot be written as any tensor product |a> x |b>. Measuring one qubit instantaneously correlates the partner's outcome in any shared basis.",
        bench_context: "Forged on Levels 7-8 using H + CNOT and visualized as glowing violet chords between rails.",
    },
    GlossaryEntry {
        abbr: "GHZ",
        term: "Greenberger-Horne-Zeilinger State",
        category: GlossaryCategory::Foundations,
        summary: "A maximally entangled multi-qubit 'cat' state (|000> + |111>)/sqrt(2) exhibiting extreme sensitivity to dephasing and all-or-nothing parity correlations.",
        bench_context: "Synthesized across 3 superconducting rails in Level 10.",
    },
    GlossaryEntry {
        abbr: "PAULI",
        term: "Pauli Operators (X, Y, Z)",
        category: GlossaryCategory::Gates,
        summary: "Fundamental 180-degree rotations around the X, Y, and Z axes of the Bloch sphere. X flips bits (|0><->|1>), Z flips phase (|1>->-|1>), and Y = iXZ flips both.",
        bench_context: "Core single-qubit building blocks and basic quantum error basis in QEC.",
    },
    GlossaryEntry {
        abbr: "VIRT-Z",
        term: "Virtual-Z Gate (Frame Shift)",
        category: GlossaryCategory::Gates,
        summary: "On superconducting and trapped-ion QPUs, Z-rotations are executed in software by shifting the phase reference of subsequent microwave local-oscillator pulses—taking 0 ns duration and 0% physical gate error!",
        bench_context: "Pauli-Z incurs zero gate-leakage penalty even inside transmon ANHARM zones.",
    },
    GlossaryEntry {
        abbr: "HAD",
        term: "Hadamard Gate (H)",
        category: GlossaryCategory::Gates,
        summary: "Self-inverse unitary (H^2 = I) mapping Z-basis eigenstates |0>, |1> to X-basis eigenstates |+>, |->. Conjugating X with H yields Z (HXH = Z and HZH = X).",
        bench_context: "Used for superposition, Ramsey interferometry (L3), Bell decoding (L9), and phase-flip QEC (L24).",
    },
    GlossaryEntry {
        abbr: "CLIFF",
        term: "Clifford Group vs. Magic T Gate",
        category: GlossaryCategory::Gates,
        summary: "Gates generated by {H, S, CNOT} map Pauli operators to Pauli operators and can be simulated efficiently on classical computers (Gottesman-Knill theorem). Adding the non-Clifford pi/4 T gate unlocks universal quantum computation.",
        bench_context: "Used in Level 4 quarter-turn synthesis (T * T = S) and QFT controlled-T rotations.",
    },
    GlossaryEntry {
        abbr: "CNOT",
        term: "Controlled-NOT (CX) & Phase Kickback",
        category: GlossaryCategory::Gates,
        summary: "Two-qubit entangler flipping the target bit when control is |1>. In the Hadamard basis, if the target is in |->, CNOT leaves the target unchanged and kicks a -1 phase back onto the control!",
        bench_context: "Placed via 2 clicks (Control rail -> Target rail); powers Bell states, QEC, and Deutsch/BV oracles.",
    },
    GlossaryEntry {
        abbr: "CZ",
        term: "Controlled-Z Native Entangler",
        category: GlossaryCategory::Gates,
        summary: "Symmetric two-qubit gate applying a -1 phase solely to |11>. Native hardware entangler on flux-tunable transmons and neutral Rydberg atoms; converts to CNOT via H on the target (CNOT = (I x H) CZ (I x H)).",
        bench_context: "Used in Grover diffusers (L15) and native transmon compilation (L20).",
    },
    GlossaryEntry {
        abbr: "CCX",
        term: "Toffoli (CCNOT) & Fredkin (CSWAP)",
        category: GlossaryCategory::Gates,
        summary: "Universal reversible 3-qubit gates: CCX flips the target iff both controls are |1>; CSWAP exchanges two target rails iff the control is |1>.",
        bench_context: "Powers 3-qubit Grover diffusion (L16), Quantum SWAP Test (L22), and QEC majority recovery (L23-L24).",
    },
    GlossaryEntry {
        abbr: "SDC",
        term: "Superdense Coding",
        category: GlossaryCategory::Algorithms,
        summary: "Bennett-Wiesner protocol transmitting 2 classical bits by applying one of {I, X, Z, XZ} to half of a pre-shared Bell pair, doubling single-qubit channel capacity.",
        bench_context: "Level 9 challenge: encode '11' on Alice's rail while Bob's rail is cryo-clamped, then Bell-decode.",
    },
    GlossaryEntry {
        abbr: "TELE",
        term: "Quantum Teleportation",
        category: GlossaryCategory::Algorithms,
        summary: "Transfers an unknown qubit |psi> across space without moving the physical particle, consuming 1 shared Bell pair and 2 classical feedforward bits (c->X, c->Z) while obeying no-cloning.",
        bench_context: "Level 11: verified across 4 tomographic probes using mid-circuit readout (MCM) and classical feedforward.",
    },
    GlossaryEntry {
        abbr: "CHSH",
        term: "CHSH Bell Inequality & Tsirelson Bound",
        category: GlossaryCategory::Algorithms,
        summary: "Tests local hidden-variable theories. Classical strategies cap correlation at S <= 2 (75% game win rate); entangled qubits measured at 45-degree tilted bases achieve Tsirelson's quantum maximum S = 2*sqrt(2) ~ 2.828 (85.4%).",
        bench_context: "Level 12: combine a Bell pair with Ry(+45) / Ry(-45) basis rotation to surpass S = 2.7.",
    },
    GlossaryEntry {
        abbr: "DJ / BV",
        term: "Deutsch-Jozsa & Bernstein-Vazirani",
        category: GlossaryCategory::Algorithms,
        summary: "Oracle algorithms using |-> phase kickback and parallel Hadamard interference to determine global properties or extract an n-bit secret string s in 1 quantum query instead of O(n) classical queries.",
        bench_context: "Levels 13 and 14: extract parity and hidden bitstring s = 101 in a single pulse sweep.",
    },
    GlossaryEntry {
        abbr: "GROVER",
        term: "Grover's Amplitude Amplification",
        category: GlossaryCategory::Algorithms,
        summary: "Unstructured search algorithm alternating a phase-marking oracle U_w with inversion about the mean (Diffuser = H X CZ X H) to rotate statevector amplitude into the target in O(sqrt(N)) queries.",
        bench_context: "Levels 15 (2-qubit, 100% in 1 step) and 16 (3-qubit, 94.5% in 2 steps).",
    },
    GlossaryEntry {
        abbr: "QFT",
        term: "Quantum Fourier Transform",
        category: GlossaryCategory::Algorithms,
        summary: "Unitary mapping computational basis states |k> into phase-wound superpositions sum e^(2*pi*i*k*x/2^n)|x> using O(n^2) Hadamard, controlled-phase (CS, CT), and bit-reversal SWAP gates.",
        bench_context: "Level 17 builds forward QFT; Level 18 uses Inverse QFT (QFT+) to extract hidden eigenphases.",
    },
    GlossaryEntry {
        abbr: "SHOR",
        term: "Shor's Factoring & Quantum Phase Estimation",
        category: GlossaryCategory::Algorithms,
        summary: "Reduces integer factoring to finding the period r of modular exponentiation a^x mod N, using Quantum Phase Estimation + Inverse QFT to locate frequency peaks k/r exponentially faster than known classical algorithms.",
        bench_context: "Level 18 extracts modular eigenphase 5/8 = 0.101_2 into |101> at 100% precision via QFT+.",
    },
    GlossaryEntry {
        abbr: "SWAP-T",
        term: "Quantum SWAP Test",
        category: GlossaryCategory::Algorithms,
        summary: "Ancilla-assisted interferometric circuit (H - CSWAP - H) estimating state overlap |<phi|psi>|^2 via P(ancilla = 0) = (1 + |<phi|psi>|^2)/2 without full state tomography.",
        bench_context: "Level 22: verified simultaneously against identical and orthogonal state pairs.",
    },
    GlossaryEntry {
        abbr: "TRANSMON",
        term: "Superconducting Transmon Qubit",
        category: GlossaryCategory::Hardware,
        summary: "A Josephson-junction nonlinear LC resonator cooled to ~15 mK inside a dilution refrigerator, operated at 4-6 GHz microwave frequencies with weak anharmonicity (~200-300 MHz) separating |0>->|1> from |1>->|2>.",
        bench_context: "Physical architecture modeled by QC Bench's gold waveguide rails, couplers, and ANHARM zones.",
    },
    GlossaryEntry {
        abbr: "T1 / T2",
        term: "T1 Relaxation & T2* Dephasing",
        category: GlossaryCategory::Hardware,
        summary: "T1 measures energy decay from |1> back to |0>; T2* measures phase coherence loss from low-frequency magnetic flux or charge fluctuations scrambling superposition phase.",
        bench_context: "Modeled by T1 LOSS and T2* DRIFT hazards; keep circuit depth low and refocus drift with ECHO.",
    },
    GlossaryEntry {
        abbr: "ECHO",
        term: "Hahn Spin-Echo & Dynamical Decoupling",
        category: GlossaryCategory::Hardware,
        summary: "Refocusing pulse sequence that flips qubit phase mid-evolution so quasi-static environmental Z-drift cancels itself out, extending effective coherence from T2* toward 2*T1.",
        bench_context: "Spin-Echo (ECH) cancels up to 2 T2* DRIFT tiles on the same rail (Levels 5, 6, 24).",
    },
    GlossaryEntry {
        abbr: "DRAG",
        term: "DRAG Pulse Calibration",
        category: GlossaryCategory::Hardware,
        summary: "Derivative Removal by Adiabatic Gate: shapes quadrature microwave envelopes to put a spectral null at the |1>->|2> transition, preventing leakage out of the computational subspace.",
        bench_context: "Place DRG upstream on rails carrying ANHARM transmon hazards (Level 21).",
    },
    GlossaryEntry {
        abbr: "ZZ-XTALK",
        term: "Parasitic ZZ Crosstalk & Tunable Couplers",
        category: GlossaryCategory::Hardware,
        summary: "Residual capacitive coupling between neighboring qubits shifts |11> energy even when idle, accumulating unwanted conditional phase unless cancelled by a tunable coupler isolator.",
        bench_context: "Place ISO upstream to neutralize ZZ X-TALK zones between adjacent rails (Level 21).",
    },
    GlossaryEntry {
        abbr: "TOPO",
        term: "Coupling Map & SWAP Routing",
        category: GlossaryCategory::Hardware,
        summary: "Solid-state QPU chips wire each qubit only to 2-3 nearest neighbors (linear, grid, or IBM Heavy-Hex). Compiler passes insert SWAP chains to bring distant logical qubits onto coupled neighbors.",
        bench_context: "Level 19 enforces physical coupler bridges so non-adjacent CNOTs must be routed via SWAP.",
    },
    GlossaryEntry {
        abbr: "MCM",
        term: "Mid-Circuit Measurement & Feedforward",
        category: GlossaryCategory::Hardware,
        summary: "Fast dispersive resonator readout collapses selected ancilla qubits mid-execution and routes classical bits through sub-microsecond FPGA logic to trigger conditional Pauli corrections.",
        bench_context: "Used in Level 11 Teleportation: MCM writes c[q], driving c->X and c->Z feedforward gates.",
    },
    GlossaryEntry {
        abbr: "QASM",
        term: "OpenQASM 3.0",
        category: GlossaryCategory::Hardware,
        summary: "Open Quantum Assembly Language standard describing quantum registers, parameterized gates, mid-circuit measurements, and real-time classical control flow across QPU hardware vendors.",
        bench_context: "Open the Quantum Inspector [K] to view and copy live OpenQASM 3.0 code for any bench circuit!",
    },
    GlossaryEntry {
        abbr: "NO-CLONE",
        term: "No-Cloning Theorem",
        category: GlossaryCategory::ErrorCorrection,
        summary: "Linearity of quantum mechanics forbids any unitary from copying an arbitrary unknown state |psi>|0> -> |psi>|psi>. Quantum error correction instead spreads logical information across entangled multi-qubit subspaces!",
        bench_context: "Why CNOT copies |0> and |1> into |00> and |11>, yet turns |+>|0> into an entangled Bell pair rather than |+>|+>.",
    },
    GlossaryEntry {
        abbr: "SYND",
        term: "Error Syndrome & Stabilizer Parity",
        category: GlossaryCategory::ErrorCorrection,
        summary: "Non-destructive parity checks (such as Z0Z1 and Z1Z2 for bit flips, or X0X1 and X1X2 for phase flips) that reveal WHICH error occurred without measuring—and collapsing—the encoded logical superposition.",
        bench_context: "Levels 23 and 24 extract error parity onto q1, q2 and correct q0 via Toffoli (CCX).",
    },
    GlossaryEntry {
        abbr: "QEC-3",
        term: "3-Qubit Repetition & Phase-Flip Codes",
        category: GlossaryCategory::ErrorCorrection,
        summary: "Encodes alpha|0> + beta|1> into alpha|000> + beta|111> (correcting any single X bit-flip) or alpha|+++> + beta|---> (correcting any single Z phase-flip via Hadamard basis conjugation).",
        bench_context: "Levels 23 & 24 test all 4 single-fault trajectories across all 4 input probes (16 quantum branches!).",
    },
];

pub fn filter_glossary(state: &GlossaryState) -> Vec<&'static GlossaryEntry> {
    let q = state.query.trim().to_lowercase();
    let cat = state.active_category();
    GLOSSARY_TERMS
        .iter()
        .filter(|e| cat == GlossaryCategory::All || e.category == cat)
        .filter(|e| {
            if q.is_empty() {
                true
            } else {
                e.abbr.to_lowercase().contains(&q)
                    || e.term.to_lowercase().contains(&q)
                    || e.summary.to_lowercase().contains(&q)
                    || e.bench_context.to_lowercase().contains(&q)
            }
        })
        .collect()
}
