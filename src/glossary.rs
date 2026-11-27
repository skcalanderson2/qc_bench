//! Plain-Language Quantum Computing Terminology, Algorithm & QPU Hardware Glossary (`[T]`).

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
            GlossaryCategory::Foundations => "BASICS",
            GlossaryCategory::Gates => "GATES",
            GlossaryCategory::Algorithms => "ALGORITHMS",
            GlossaryCategory::Hardware => "CHIP TECH",
            GlossaryCategory::ErrorCorrection => "ERROR FIX",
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
        abbr: "|0> / |1>",
        term: "Ket Brackets ('Name-Tags')",
        category: GlossaryCategory::Foundations,
        summary: "The '|...>' wrapper (pronounced 'ket') is simply a label telling you what state a quantum bit is in. |0> means completely OFF, |1> means completely ON, and |10> means 'top rail is 1, bottom rail is 0'.",
        bench_context: "Shown on the left input ports, bottom-left bar chart, and Lab 0 Symbol Cards.",
    },
    GlossaryEntry {
        abbr: "|psi>",
        term: "Qubit & Statevector",
        category: GlossaryCategory::Foundations,
        summary: "Short for 'quantum bit'—a bit that can be |0>, |1>, or a smooth wave blend of both at once! |psi> (pronounced 'ket sigh') just means 'whatever state our qubit(s) currently hold', and the 'statevector' is the full list of wave heights for every possible bit combination.",
        bench_context: "Plotted live as colored bars in the bottom-left STATEVECTOR chart and Inspector [K].",
    },
    GlossaryEntry {
        abbr: "BLOCH",
        term: "Bloch Sphere (The 3D Qubit Globe)",
        category: GlossaryCategory::Foundations,
        summary: "Pictures a single qubit like a 3D compass needle inside a globe: pointing straight UP = |0>, straight DOWN = |1>, and pointing SIDEWAYS on the equator = a 50/50 superposition! When two qubits become entangled, their individual needles shrink into the center.",
        bench_context: "Drawn in the bottom-center BLOCH SPHERES pane—watch it move step-by-step with '.' [STEP]!",
    },
    GlossaryEntry {
        abbr: "SUP",
        term: "Superposition (50/50 Wave Blend)",
        category: GlossaryCategory::Foundations,
        summary: "Like a coin mid-spin rather than flat on the table, a qubit in superposition (such as |+> = (|0> + |1>)/sqrt(2)) holds both 0 and 1 wave parts at the same time until measured.",
        bench_context: "Created from |0> with a Hadamard (H) gate starting in Level 2.",
    },
    GlossaryEntry {
        abbr: "PHASE",
        term: "Wave Angle / Sign (Phase)",
        category: GlossaryCategory::Foundations,
        summary: "Which compass direction a qubit's wave points (+1, +i, -1, -i). Changing phase doesn't change 0/1 odds right away, but decides whether waves add up or cancel out when they meet another H gate!",
        bench_context: "Shown by bar colors (Cyan +1, Green +i, Red -1, Gold -i) and text labels in A11Y Mode [C].",
    },
    GlossaryEntry {
        abbr: "BORN",
        term: "Squaring Waves & 'Shots'",
        category: GlossaryCategory::Foundations,
        summary: "Why does |+> divide by sqrt(2)? Because the chance of measuring 0 or 1 equals the wave height SQUARED: (1/sqrt(2))^2 = 1/2 = 50% ('Born's Rule'). Real quantum computers run a circuit 1,000+ times ('shots') to count these percentages.",
        bench_context: "Click RESAMPLE 1024 SHOTS inside the Inspector [K] to try simulated hardware runs!",
    },
    GlossaryEntry {
        abbr: "EPR",
        term: "Entanglement & Bell Twins",
        category: GlossaryCategory::Foundations,
        summary: "Two qubits linked so tightly (like |00> + |11>) that neither has an independent state of its own—yet the instant you measure one, the other is guaranteed to match, even miles apart!",
        bench_context: "Built in Levels 7-8 using H + CNOT; shown as glowing purple arcs on the right side of the chip.",
    },
    GlossaryEntry {
        abbr: "GHZ",
        term: "GHZ Triplet State",
        category: GlossaryCategory::Foundations,
        summary: "Three or more qubits locked into an 'all-or-nothing' group state (|000> + |111>), where every rail comes out 0 together or 1 together.",
        bench_context: "Built across 3 rails in Level 10 by chaining two CNOT gates.",
    },
    GlossaryEntry {
        abbr: "X / Y / Z",
        term: "Pauli Gates (180-Degree Flips)",
        category: GlossaryCategory::Gates,
        summary: "The three basic half-turn flips: X flips 0 <-> 1, Z flips wave sign '+' <-> '-', and Y flips both at the same time.",
        bench_context: "Core single-rail building blocks used from Lab 0 onward.",
    },
    GlossaryEntry {
        abbr: "VIRT-Z",
        term: "Virtual-Z (Zero-Time Sign Flip)",
        category: GlossaryCategory::Gates,
        summary: "Clever real-world chip trick: instead of firing a physical pulse to do a Z gate, the control computer simply shifts its own clock timing—taking 0 nanoseconds and making 0% hardware error!",
        bench_context: "Why Pauli-Z never suffers energy-spill loss even inside orange ANHARM squares.",
    },
    GlossaryEntry {
        abbr: "HAD",
        term: "Hadamard Gate (H)",
        category: GlossaryCategory::Gates,
        summary: "Both creates a 50/50 blend from |0> or |1> AND converts wave-sign flips (Z) into bit flips (X) when used in pairs (H -> Z -> H = X).",
        bench_context: "Used in Superposition (L2), Wave Interference (L3), Search (L15-16), and Finale QEC (L24).",
    },
    GlossaryEntry {
        abbr: "S / T",
        term: "Quarter-Turn (S) & Eighth-Turn (T) Gates",
        category: GlossaryCategory::Gates,
        summary: "Spin the qubit's equator compass needle by +90 degrees (S) or +45 degrees (T). Stacking T + T makes S, and adding 45-degree T gates unlocks full quantum computing power beyond normal computers.",
        bench_context: "Used in Level 4's compass puzzle and QFT wave spirals.",
    },
    GlossaryEntry {
        abbr: "CNOT",
        term: "Controlled-NOT & Wave Bounce (Kickback)",
        category: GlossaryCategory::Gates,
        summary: "'If Control is 1, flip Target!' Placed with 2 clicks. Bonus superpower: if Target is in the minus-wave |->, CNOT bounces a '-' sign backward onto the Control rail ('Phase Kickback')!",
        bench_context: "Powers Entangled Twins (L7), Mystery Boxes (L13-14), and Error Correction (L23-24).",
    },
    GlossaryEntry {
        abbr: "CZ",
        term: "Controlled-Z Gate",
        category: GlossaryCategory::Gates,
        summary: "Flips the wave sign to '-' ONLY when both connected rails are 1 (|11>). Built natively into many superconducting chips; wrapping one rail in H gates turns CZ into CNOT!",
        bench_context: "Used in Grover's Wave Magnifier (L15) and Building CNOT from Scratch (L20).",
    },
    GlossaryEntry {
        abbr: "CCX",
        term: "Toffoli (CCX) & Fredkin (CSWAP)",
        category: GlossaryCategory::Gates,
        summary: "Three-rail switches placed with 3 clicks: Toffoli flips the 3rd rail only when BOTH controls are 1; Fredkin trades two rails when its control is 1.",
        bench_context: "Used in 8-Box Search (L16), Fingerprint Test (L22), and Error Correction (L23-24).",
    },
    GlossaryEntry {
        abbr: "SDC",
        term: "Superdense Coding",
        category: GlossaryCategory::Algorithms,
        summary: "Sends 2 bits of information while mailing only 1 physical qubit, thanks to a pre-shared entangled twin pair.",
        bench_context: "Level 9: Alice stamps '11' onto q[0] with X+Z, and Bob unpacks |11> with CNOT+H.",
    },
    GlossaryEntry {
        abbr: "TELE",
        term: "Quantum Teleportation",
        category: GlossaryCategory::Algorithms,
        summary: "Beams a delicate quantum state |psi> to a distant rail using entangled twins plus two normal 0/1 readout messages—without ever copying or moving the original qubit across the gap.",
        bench_context: "Level 11: combines Mid-Readout (MCM) with Feedforward X and Z wires.",
    },
    GlossaryEntry {
        abbr: "CHSH",
        term: "Bell Game (Beating 75%)",
        category: GlossaryCategory::Algorithms,
        summary: "A famous two-player test proving quantum entanglement can't be faked by hidden cheat sheets: everyday strategies max out at 75% wins (S = 2.0), while entangled qubits tilted by 45 deg win 85.4% (S = 2.83)!",
        bench_context: "Level 12: pair H + CNOT with an Ry(+45) tilt on Bob's rail.",
    },
    GlossaryEntry {
        abbr: "DJ / BV",
        term: "Deutsch & Bernstein-Vazirani",
        category: GlossaryCategory::Algorithms,
        summary: "Mystery-box algorithms that bounce hidden answers onto |+> waves so a single run reveals a secret rule or multi-digit combination that would take many tries on a normal computer.",
        bench_context: "Levels 13 and 14: uncover secret bit patterns in 1 pulse using only H gates!",
    },
    GlossaryEntry {
        abbr: "GROVER",
        term: "Grover's Search (Wave Magnifier)",
        category: GlossaryCategory::Algorithms,
        summary: "Finds 1 hidden winner among N choices in roughly sqrt(N) steps: first an oracle tags the winner upside-down (-), then a Wave Magnifier (Diffuser) boosts that tagged bar above 90-100%!",
        bench_context: "Levels 15 (4 choices in 1 step) and 16 (8 choices in 2 steps).",
    },
    GlossaryEntry {
        abbr: "QFT",
        term: "Quantum Fourier Transform",
        category: GlossaryCategory::Algorithms,
        summary: "Acts like a quantum prism: converts numbers into smooth wave spirals (or unscrambles repeating wave rhythms back into sharp numbers when run in reverse as QFT+).",
        bench_context: "Level 17 winds a rainbow spiral; Level 18 runs QFT+ in reverse.",
    },
    GlossaryEntry {
        abbr: "SHOR",
        term: "Shor's Code-Breaking Core",
        category: GlossaryCategory::Algorithms,
        summary: "Breaks RSA encryption by turning 'factoring a huge number' into 'finding the repeating rhythm of a wave', then using Reverse QFT+ to read out that rhythm exponentially faster than normal computers.",
        bench_context: "Level 18 focuses a repeating 3/8 pattern wave into a sharp |011> peak.",
    },
    GlossaryEntry {
        abbr: "SWAP-T",
        term: "Quantum SWAP Test",
        category: GlossaryCategory::Algorithms,
        summary: "Checks whether two qubits hold the same state without peeking at them directly, using a helper rail and H -> CSWAP -> H.",
        bench_context: "Level 22: helper q[0] reads 100% |0> when q[1] and q[2] match!",
    },
    GlossaryEntry {
        abbr: "QPU",
        term: "15 mK Superconducting Chip (QPU)",
        category: GlossaryCategory::Hardware,
        summary: "A Quantum Processing Unit cooled inside a special fridge to 0.015 Kelvin—colder than outer space!—so gold/aluminum circuits carry microwave signals with zero electrical resistance.",
        bench_context: "The physical chip represented by QC Bench's gold rails and microwave pulses.",
    },
    GlossaryEntry {
        abbr: "T1 / T2",
        term: "Energy Fade (T1) & Magnetic Wobble (T2*)",
        category: GlossaryCategory::Hardware,
        summary: "The two main ways real qubits lose accuracy: T1 is energy slowly fading out of |1>, and T2* is stray magnetic fields twisting a qubit's equator compass angle.",
        bench_context: "Shown as red T1 LOSS and amber T2* DRIFT hazard squares on the chip.",
    },
    GlossaryEntry {
        abbr: "ECHO",
        term: "Spin-Echo (Wobble Canceller)",
        category: GlossaryCategory::Hardware,
        summary: "Flips a qubit mid-flight like a boomerang so steady magnetic drift unwinds itself cleanly.",
        bench_context: "1 Spin-Echo (ECH) cancels up to 2 amber T2* DRIFT squares on its rail (Levels 5, 6, 24).",
    },
    GlossaryEntry {
        abbr: "DRAG",
        term: "DRAG Pulse Smoother",
        category: GlossaryCategory::Hardware,
        summary: "Gently shapes microwave pulses so fast gates don't accidentally bump a qubit past |1> into unwanted higher energy levels.",
        bench_context: "Place DRG upstream to protect rails with orange ANHARM squares (Level 21).",
    },
    GlossaryEntry {
        abbr: "ZZ-XTALK",
        term: "Neighbor Crosstalk & ISOL Shield",
        category: GlossaryCategory::Hardware,
        summary: "Side-by-side rails on a chip can accidentally nudge each other's waves ('ZZ crosstalk') unless an Isolator (ISO) turns off the coupling bridge between them.",
        bench_context: "Place ISO upstream to neutralize purple ZZ X-TALK squares (Level 21).",
    },
    GlossaryEntry {
        abbr: "TOPO",
        term: "Chip Wiring & SWAP Routing",
        category: GlossaryCategory::Hardware,
        summary: "Real chips only wire each qubit to its immediate neighbors. To entangle distant rails, compilers hop qubits along neighbors using SWAP gates.",
        bench_context: "Level 19 shows teal coupler bridges on connected rails and routes across the middle rail.",
    },
    GlossaryEntry {
        abbr: "MCM",
        term: "Mid-Readout & Feedforward",
        category: GlossaryCategory::Hardware,
        summary: "Measures a helper rail mid-circuit and sends the resulting 0 or 1 down a fast wire to trigger X or Z fixes on another qubit.",
        bench_context: "Powers Level 11 Quantum Teleportation (MCM + c->X + c->Z).",
    },
    GlossaryEntry {
        abbr: "QASM",
        term: "OpenQASM 3.0 Code",
        category: GlossaryCategory::Hardware,
        summary: "The standard programming language used to run quantum circuits on real cloud quantum computers (like IBM Quantum and Qiskit).",
        bench_context: "Press [K] anytime to inspect and copy real OpenQASM 3.0 code for your bench circuit!",
    },
    GlossaryEntry {
        abbr: "NO-CLONE",
        term: "No-Cloning Rule",
        category: GlossaryCategory::ErrorCorrection,
        summary: "Physics forbids making a standalone Xerox copy of an unknown quantum state |psi>. Instead of copying, error correction spreads one logical qubit across several entangled rails!",
        bench_context: "Why we protect qubits using entangled triplets in Levels 23 and 24.",
    },
    GlossaryEntry {
        abbr: "QEC",
        term: "2-Out-of-3 Quantum Error Correction",
        category: GlossaryCategory::ErrorCorrection,
        summary: "Spreads |psi> across 3 rails (|000> and |111> for bit flips, or |+++> and |---> for sign flips). CNOT gates check which rail disagrees without peeking at |psi>, and Toffoli (CCX) fixes it!",
        bench_context: "Tested against every possible single-rail glitch in Levels 23 and 24.",
    },
    GlossaryEntry {
        abbr: "VQE",
        term: "Variational Quantum Eigensolver",
        category: GlossaryCategory::Algorithms,
        summary: "A teamwork algorithm for chemistry and materials: a quantum chip prepares a trial molecule state using tunable rotation dials (like Ry), and a classical computer adjusts the dial until the molecule settles into its lowest-energy ground state!",
        bench_context: "Level 25: tune Ry(-45) + CNOT on a two-orbital hydrogen model to reach minimum energy.",
    },
    GlossaryEntry {
        abbr: "E-SWAP",
        term: "Entanglement Swapping",
        category: GlossaryCategory::Algorithms,
        summary: "Links two distant qubits that have NEVER touched each other! By entangling (q0, q1) and (q2, q3) separately, measuring middle partners (q1, q2) together, and sending 2 classical fix bits to q3, outer rails q0 and q3 snap into entangled twins!",
        bench_context: "Level 26: powers long-distance quantum repeaters and modular multi-chip quantum computers.",
    },
    GlossaryEntry {
        abbr: "[[4,2,2]]",
        term: "[[4,2,2]] Error-Detecting Code",
        category: GlossaryCategory::ErrorCorrection,
        summary: "Packs TWO protected data qubits into FOUR physical rails! Two helper syndrome rails act like smoke alarms: one lights up on ANY single X bit-flip, and the other lights up on ANY single Z wave-sign flip.",
        bench_context: "Level 27: unpack the 4-rail block so q[2] catches all X glitches and q[3] catches all Z glitches.",
    },
    GlossaryEntry {
        abbr: "QPE",
        term: "Quantum Phase Estimation",
        category: GlossaryCategory::Algorithms,
        summary: "Acts like a digital quantum protractor: fires 1x, 2x, and 4x powers of a mystery gate controlled by dial rails, bounces its turn angle onto those dials via phase kickback, and uses Reverse QFT+ to read out the exact angle in binary!",
        bench_context: "Level 28: prepare eigenstate |1>, steady drift with Spin-Echo, and read out 5/8 (|101>)!",
    },
    GlossaryEntry {
        abbr: "ZENO / EV",
        term: "Bomb Tester & Quantum Zeno Effect",
        category: GlossaryCategory::Algorithms,
        summary: "Elitzur & Vaidman's 'Seeing in the Dark' protocol: nudging a qubit in tiny angle steps (like +30 deg) lets an empty path add up to |1>, while a hair-trigger sensor keeps snapping the wave back to |0> without setting off the bomb!",
        bench_context: "Level 29: six gentle +30 deg Dial Ry steps detect live bombs unexploded 66% of the time.",
    },
    GlossaryEntry {
        abbr: "QAOA",
        term: "Quantum Approximate Optimization",
        category: GlossaryCategory::Algorithms,
        summary: "Alternates two layers—a Problem Phase Tagging layer (marking good vs bad combinations) and a tunable Rx Mixer layer—so wave interference boosts optimal puzzle answers like MaxCut!",
        bench_context: "Level 30: tune the Rx(+60 deg) mixer across 3 rails to spotlight MaxCut teams |010> and |101>.",
    },
    GlossaryEntry {
        abbr: "MAGIC |T>",
        term: "Magic State Gate Teleportation",
        category: GlossaryCategory::ErrorCorrection,
        summary: "Error-correcting codes struggle to run +45 deg T gates directly. Instead, chips brew a helper Magic State |T> = (|0> + e^(i*pi/4)|1>)/sqrt(2) and teleport the +45 deg rotation onto |psi> using CNOT, Mid-Readout, and a conditional +90 deg S fix!",
        bench_context: "Level 31: inject T|psi> onto q[0] with zero T gates in your inventory using CNOT + MCM + c->S.",
    },
    GlossaryEntry {
        abbr: "TRANSV",
        term: "Transversal Logical Gates",
        category: GlossaryCategory::ErrorCorrection,
        summary: "Computes directly on encrypted data qubits inside an error-detecting vault by applying matching physical gates across separate rails—so a single glitch on one rail can't spread and ruin the whole block!",
        bench_context: "Level 32 Finale: pair CZ(0,1)+CZ(2,3) and 0ns Virtual-Z(0)+Z(3) inside the [[4,2,2]] code.",
    },
    GlossaryEntry {
        abbr: "VIRT-Z",
        term: "Virtual-Z (0ns Software Phase Shift)",
        category: GlossaryCategory::Hardware,
        summary: "On superconducting chips, Z and Rz(deg) rotations don't fire a physical microwave pulse at all! Control electronics simply shift the phase clock of future pulses in software—taking 0 nanoseconds and 0 gate error!",
        bench_context: "Watch the top PULSE / T2 HUD: placing Z or Dial Rz(deg) adds 0ns to your circuit schedule!",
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
