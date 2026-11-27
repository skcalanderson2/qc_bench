//! Exact Complex64 statevector & trajectory-ensemble quantum engine for QC Bench.
//!
//! Conventions:
//! * Visual rail order matches ket bit order: `q = 0` is the leftmost bit in `|q0 q1 ... q_{n-1}>`,
//!   so bit mask for qubit `q` in an `n`-qubit register is `1 << (n - 1 - q)`.
//! * Supports pure unitary evolution, projective mid-circuit measurement (`MCM`) with classical
//!   feedforward (`CxFeed` / `CzFeed`) via exact weighted quantum branches, Bloch partial traces,
//!   pairwise entanglement indicators, and NISQ hardware decoherence penalties.

use crate::model::*;
use rand::rngs::StdRng;
use rand::{Rng, SeedableRng};
use std::f64::consts::{FRAC_1_SQRT_2, FRAC_PI_4, FRAC_PI_8, PI};

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Complex {
    pub re: f64,
    pub im: f64,
}

impl Complex {
    pub const ZERO: Self = Self { re: 0.0, im: 0.0 };
    pub const ONE: Self = Self { re: 1.0, im: 0.0 };
    pub const I: Self = Self { re: 0.0, im: 1.0 };

    #[inline]
    pub fn new(re: f64, im: f64) -> Self {
        Self { re, im }
    }

    #[inline]
    pub fn polar(r: f64, theta: f64) -> Self {
        Self {
            re: r * theta.cos(),
            im: r * theta.sin(),
        }
    }

    #[inline]
    pub fn norm_sqr(self) -> f64 {
        self.re * self.re + self.im * self.im
    }

    #[inline]
    pub fn abs(self) -> f64 {
        self.norm_sqr().sqrt()
    }

    #[inline]
    pub fn arg(self) -> f64 {
        self.im.atan2(self.re)
    }

    #[inline]
    pub fn conj(self) -> Self {
        Self {
            re: self.re,
            im: -self.im,
        }
    }

    #[inline]
    pub fn scale(self, s: f64) -> Self {
        Self {
            re: self.re * s,
            im: self.im * s,
        }
    }
}

impl std::ops::Add for Complex {
    type Output = Self;
    #[inline]
    fn add(self, rhs: Self) -> Self {
        Self {
            re: self.re + rhs.re,
            im: self.im + rhs.im,
        }
    }
}

impl std::ops::Sub for Complex {
    type Output = Self;
    #[inline]
    fn sub(self, rhs: Self) -> Self {
        Self {
            re: self.re - rhs.re,
            im: self.im - rhs.im,
        }
    }
}

impl std::ops::Mul for Complex {
    type Output = Self;
    #[inline]
    fn mul(self, rhs: Self) -> Self {
        Self {
            re: self.re * rhs.re - self.im * rhs.im,
            im: self.re * rhs.im + self.im * rhs.re,
        }
    }
}

/// Single-qubit reduced density matrix summary (Bloch sphere coordinates + purity).
#[derive(Debug, Clone, Copy)]
pub struct BlochInfo {
    pub x: f64,
    pub y: f64,
    pub z: f64,
    /// `Tr(rho^2) = 0.5 * (1 + r^2)` in `[0.5, 1.0]`.
    pub purity: f64,
    /// Bloch vector length `r = sqrt(x^2 + y^2 + z^2)` in `[0.0, 1.0]`.
    pub radius: f64,
    pub p1: f64,
}

#[derive(Debug, Clone)]
pub struct QuantumBranch {
    pub weight: f64,
    pub amps: Vec<Complex>,
    pub cbits: u16,
}

/// Exact multi-qubit ensemble state + hardware coherence budget.
#[derive(Debug, Clone)]
pub struct QuantumRegister {
    pub num_qubits: usize,
    pub branches: Vec<QuantumBranch>,
    /// Accumulated deterministic T2* flux drift units (`+pi/2` per unit) per rail that can be refocused by `Echo`.
    pub dephase_units: Vec<i32>,
    /// Pre-armed spin-echo refocusing credits on each rail (handles symmetric `Dephase -> Echo -> Dephase` or post-Echo).
    pub echo_credits: Vec<i32>,
    /// Whether `DRAG` pulse shaping is active on each rail.
    pub drag_armed: Vec<bool>,
    /// Whether `ISOL` crosstalk shield is active on each rail.
    pub isol_armed: Vec<bool>,
    /// Multiplicative physical hardware coherence survival factor in `[0.0, 1.0]` (T1 / Anharmonic leakage).
    pub coherence: f64,
    /// Probability that an interaction-free `PhaseBomb` exploded during execution!
    pub bomb_exploded_prob: f64,
}

impl QuantumRegister {
    pub fn from_inits(inits: &[InitState], probe_idx: usize) -> Self {
        let n = inits.len().clamp(1, MAX_QUBITS);
        let dim = 1usize << n;
        let mut amps = vec![Complex::ZERO; dim];
        amps[0] = Complex::ONE;

        let mut reg = Self {
            num_qubits: n,
            branches: vec![QuantumBranch {
                weight: 1.0,
                amps,
                cbits: 0,
            }],
            dephase_units: vec![0; n],
            echo_credits: vec![0; n],
            drag_armed: vec![false; n],
            isol_armed: vec![false; n],
            coherence: 1.0,
            bomb_exploded_prob: 0.0,
        };

        for (q, &st) in inits.iter().take(n).enumerate() {
            match st {
                InitState::Zero => {}
                InitState::One => reg.apply_1q_unitary(q, [[Complex::ZERO, Complex::ONE], [Complex::ONE, Complex::ZERO]]),
                InitState::Plus => reg.apply_h(q),
                InitState::Minus => {
                    reg.apply_x(q);
                    reg.apply_h(q);
                }
                InitState::PlusI => {
                    reg.apply_h(q);
                    reg.apply_phase(q, PI * 0.5);
                }
                InitState::ProbePsi => {
                    // 4 tomographically complete probe states (plus asymmetric tilted probe 4 when displaying live):
                    match probe_idx % 5 {
                        0 => {} // |0>
                        1 => reg.apply_x(q), // |1>
                        2 => reg.apply_h(q), // |+>
                        3 => {
                            reg.apply_h(q);
                            reg.apply_phase(q, PI * 0.5); // |+i>
                        }
                        _ => {
                            // Asymmetric general Bloch state cos(pi/6)|0> + e^{i pi/4} sin(pi/6)|1>
                            reg.apply_ry(q, PI / 3.0);
                            reg.apply_phase(q, FRAC_PI_4);
                        }
                    }
                }
            }
        }
        reg
    }

    #[inline]
    pub fn bit_mask(&self, q: usize) -> usize {
        1usize << (self.num_qubits - 1 - q)
    }

    pub fn apply_1q_unitary(&mut self, q: usize, u: [[Complex; 2]; 2]) {
        if q >= self.num_qubits {
            return;
        }
        let mask = self.bit_mask(q);
        let dim = 1usize << self.num_qubits;
        for br in &mut self.branches {
            for i in 0..dim {
                if (i & mask) == 0 {
                    let j = i | mask;
                    let a0 = br.amps[i];
                    let a1 = br.amps[j];
                    br.amps[i] = u[0][0] * a0 + u[0][1] * a1;
                    br.amps[j] = u[1][0] * a0 + u[1][1] * a1;
                }
            }
        }
    }

    pub fn apply_h(&mut self, q: usize) {
        let s = Complex::new(FRAC_1_SQRT_2, 0.0);
        let ms = Complex::new(-FRAC_1_SQRT_2, 0.0);
        self.apply_1q_unitary(q, [[s, s], [s, ms]]);
    }

    pub fn apply_x(&mut self, q: usize) {
        self.apply_1q_unitary(q, [[Complex::ZERO, Complex::ONE], [Complex::ONE, Complex::ZERO]]);
    }

    pub fn apply_y(&mut self, q: usize) {
        let mi = Complex::new(0.0, -1.0);
        self.apply_1q_unitary(q, [[Complex::ZERO, mi], [Complex::I, Complex::ZERO]]);
    }

    pub fn apply_z(&mut self, q: usize) {
        let m1 = Complex::new(-1.0, 0.0);
        self.apply_1q_unitary(q, [[Complex::ONE, Complex::ZERO], [Complex::ZERO, m1]]);
    }

    pub fn apply_phase(&mut self, q: usize, theta: f64) {
        let p = Complex::polar(1.0, theta);
        self.apply_1q_unitary(q, [[Complex::ONE, Complex::ZERO], [Complex::ZERO, p]]);
    }

    pub fn apply_rx(&mut self, q: usize, theta: f64) {
        let c = Complex::new((theta * 0.5).cos(), 0.0);
        let ms_i = Complex::new(0.0, -(theta * 0.5).sin());
        self.apply_1q_unitary(q, [[c, ms_i], [ms_i, c]]);
    }

    pub fn apply_ry(&mut self, q: usize, theta: f64) {
        let c = Complex::new((theta * 0.5).cos(), 0.0);
        let s = Complex::new((theta * 0.5).sin(), 0.0);
        let ms = Complex::new(-(theta * 0.5).sin(), 0.0);
        self.apply_1q_unitary(q, [[c, ms], [s, c]]);
    }

    pub fn apply_rz(&mut self, q: usize, theta: f64) {
        let p0 = Complex::polar(1.0, -theta * 0.5);
        let p1 = Complex::polar(1.0, theta * 0.5);
        self.apply_1q_unitary(q, [[p0, Complex::ZERO], [Complex::ZERO, p1]]);
    }

    pub fn apply_cnot(&mut self, ctrl: usize, tgt: usize) {
        if ctrl >= self.num_qubits || tgt >= self.num_qubits || ctrl == tgt {
            return;
        }
        let cm = self.bit_mask(ctrl);
        let tm = self.bit_mask(tgt);
        let dim = 1usize << self.num_qubits;
        for br in &mut self.branches {
            for i in 0..dim {
                if (i & cm) != 0 && (i & tm) == 0 {
                    let j = i | tm;
                    br.amps.swap(i, j);
                }
            }
        }
    }

    pub fn apply_cphase(&mut self, q0: usize, q1: usize, theta: f64) {
        if q0 >= self.num_qubits || q1 >= self.num_qubits || q0 == q1 {
            return;
        }
        let m0 = self.bit_mask(q0);
        let m1 = self.bit_mask(q1);
        let p = Complex::polar(1.0, theta);
        let dim = 1usize << self.num_qubits;
        for br in &mut self.branches {
            for (i, amp) in br.amps.iter_mut().enumerate().take(dim) {
                if (i & m0) != 0 && (i & m1) != 0 {
                    *amp = *amp * p;
                }
            }
        }
    }

    pub fn apply_swap(&mut self, q0: usize, q1: usize) {
        if q0 >= self.num_qubits || q1 >= self.num_qubits || q0 == q1 {
            return;
        }
        let m0 = self.bit_mask(q0);
        let m1 = self.bit_mask(q1);
        let dim = 1usize << self.num_qubits;
        for br in &mut self.branches {
            for i in 0..dim {
                if (i & m0) == 0 && (i & m1) != 0 {
                    let j = (i | m0) & !m1;
                    br.amps.swap(i, j);
                }
            }
        }
        self.dephase_units.swap(q0, q1);
        self.echo_credits.swap(q0, q1);
        self.drag_armed.swap(q0, q1);
        self.isol_armed.swap(q0, q1);
    }

    pub fn apply_ccx(&mut self, c1: usize, c2: usize, tgt: usize) {
        if c1 >= self.num_qubits || c2 >= self.num_qubits || tgt >= self.num_qubits {
            return;
        }
        if c1 == tgt || c2 == tgt || c1 == c2 {
            return;
        }
        let m1 = self.bit_mask(c1);
        let m2 = self.bit_mask(c2);
        let tm = self.bit_mask(tgt);
        let dim = 1usize << self.num_qubits;
        for br in &mut self.branches {
            for i in 0..dim {
                if (i & m1) != 0 && (i & m2) != 0 && (i & tm) == 0 {
                    let j = i | tm;
                    br.amps.swap(i, j);
                }
            }
        }
    }

    pub fn apply_cswap(&mut self, ctrl: usize, qa: usize, qb: usize) {
        if ctrl >= self.num_qubits || qa >= self.num_qubits || qb >= self.num_qubits {
            return;
        }
        if ctrl == qa || ctrl == qb || qa == qb {
            return;
        }
        let cm = self.bit_mask(ctrl);
        let ma = self.bit_mask(qa);
        let mb = self.bit_mask(qb);
        let dim = 1usize << self.num_qubits;
        for br in &mut self.branches {
            for i in 0..dim {
                if (i & cm) != 0 && (i & ma) == 0 && (i & mb) != 0 {
                    let j = (i | ma) & !mb;
                    br.amps.swap(i, j);
                }
            }
        }
    }

    /// Projective mid-circuit Z measurement on `q`, splitting branches with exact Born weights.
    pub fn apply_mcm(&mut self, q: usize) {
        if q >= self.num_qubits {
            return;
        }
        let mask = self.bit_mask(q);
        let dim = 1usize << self.num_qubits;
        let mut next_branches = Vec::with_capacity(self.branches.len() * 2);

        for br in &self.branches {
            let mut p0 = 0.0;
            let mut p1 = 0.0;
            for i in 0..dim {
                let pr = br.amps[i].norm_sqr();
                if (i & mask) == 0 {
                    p0 += pr;
                } else {
                    p1 += pr;
                }
            }
            if p0 > 1e-12 {
                let inv = 1.0 / p0.sqrt();
                let mut a0 = vec![Complex::ZERO; dim];
                for i in 0..dim {
                    if (i & mask) == 0 {
                        a0[i] = br.amps[i].scale(inv);
                    }
                }
                next_branches.push(QuantumBranch {
                    weight: br.weight * p0,
                    amps: a0,
                    cbits: br.cbits & !(1u16 << q),
                });
            }
            if p1 > 1e-12 {
                let inv = 1.0 / p1.sqrt();
                let mut a1 = vec![Complex::ZERO; dim];
                for i in 0..dim {
                    if (i & mask) != 0 {
                        a1[i] = br.amps[i].scale(inv);
                    }
                }
                next_branches.push(QuantumBranch {
                    weight: br.weight * p1,
                    amps: a1,
                    cbits: br.cbits | (1u16 << q),
                });
            }
        }
        if !next_branches.is_empty() {
            // Cap branch explosion if user places many MCMs in Sandbox by keeping top-32 branches
            if next_branches.len() > 32 {
                next_branches.sort_by(|a, b| b.weight.partial_cmp(&a.weight).unwrap_or(std::cmp::Ordering::Equal));
                next_branches.truncate(32);
                let sum_w: f64 = next_branches.iter().map(|b| b.weight).sum();
                if sum_w > 0.0 {
                    for b in &mut next_branches {
                        b.weight /= sum_w;
                    }
                }
            }
            self.branches = next_branches;
        }
    }

    pub fn apply_feedforward(&mut self, ctrl: usize, tgt: usize, is_z: bool) {
        if ctrl >= self.num_qubits || tgt >= self.num_qubits {
            return;
        }
        let tm = self.bit_mask(tgt);
        let dim = 1usize << self.num_qubits;
        for br in &mut self.branches {
            if ((br.cbits >> ctrl) & 1) != 0 {
                if is_z {
                    for i in 0..dim {
                        if (i & tm) != 0 {
                            br.amps[i] = br.amps[i].scale(-1.0);
                        }
                    }
                } else {
                    for i in 0..dim {
                        if (i & tm) == 0 {
                            br.amps.swap(i, i | tm);
                        }
                    }
                }
            }
        }
    }

    pub fn apply_feedforward_phase(&mut self, ctrl: usize, tgt: usize, theta: f64) {
        if ctrl >= self.num_qubits || tgt >= self.num_qubits {
            return;
        }
        let tm = self.bit_mask(tgt);
        let p = Complex::polar(1.0, theta);
        let dim = 1usize << self.num_qubits;
        for br in &mut self.branches {
            if ((br.cbits >> ctrl) & 1) != 0 {
                for i in 0..dim {
                    if (i & tm) != 0 {
                        br.amps[i] = br.amps[i] * p;
                    }
                }
            }
        }
    }

    /// Execute a placed gate/hardware module.
    pub fn apply_placed_op(&mut self, op: &PlacedOp) {
        let q0 = op.qubits[0];
        let q1 = op.qubits[1];
        let q2 = op.qubits[2];
        match op.kind {
            Placeable::H => self.apply_h(q0),
            Placeable::X => self.apply_x(q0),
            Placeable::Y => self.apply_y(q0),
            Placeable::Z => self.apply_z(q0),
            Placeable::S => self.apply_phase(q0, PI * 0.5),
            Placeable::Sdg => self.apply_phase(q0, -PI * 0.5),
            Placeable::T => self.apply_phase(q0, FRAC_PI_4),
            Placeable::Tdg => self.apply_phase(q0, -FRAC_PI_4),
            Placeable::Ry45 => self.apply_ry(q0, FRAC_PI_4),
            Placeable::RyM45 => self.apply_ry(q0, -FRAC_PI_4),
            Placeable::RxDial => self.apply_rx(q0, op.angle_degrees().to_radians()),
            Placeable::RyDial => self.apply_ry(q0, op.angle_degrees().to_radians()),
            Placeable::RzDial => self.apply_rz(q0, op.angle_degrees().to_radians()),
            Placeable::Cnot => self.apply_cnot(q0, q1),
            Placeable::Cz => self.apply_cphase(q0, q1, PI),
            Placeable::Cp90 => self.apply_cphase(q0, q1, PI * 0.5),
            Placeable::CpM90 => self.apply_cphase(q0, q1, -PI * 0.5),
            Placeable::Cp45 => self.apply_cphase(q0, q1, FRAC_PI_4),
            Placeable::CpM45 => self.apply_cphase(q0, q1, -FRAC_PI_4),
            Placeable::Swap => self.apply_swap(q0, q1),
            Placeable::Ccx => self.apply_ccx(q0, q1, q2),
            Placeable::Cswap => self.apply_cswap(q0, q1, q2),
            Placeable::Echo => {
                // Hahn Spin-Echo / Dynamical Decoupling: cancels up to 2 accumulated DEPHASE drift tiles
                // immediately, and banks any remaining credit for downstream DEPHASE tiles!
                if q0 < self.num_qubits {
                    let cancel = self.dephase_units[q0].clamp(0, 2);
                    if cancel > 0 {
                        self.apply_phase(q0, -(cancel as f64) * PI * 0.5);
                        self.dephase_units[q0] -= cancel;
                    }
                    self.echo_credits[q0] += 2 - cancel;
                }
            }
            Placeable::Drag => {
                if q0 < self.num_qubits {
                    self.drag_armed[q0] = true;
                }
            }
            Placeable::Isol => {
                if q0 < self.num_qubits {
                    self.isol_armed[q0] = true;
                }
            }
            Placeable::Mcm => self.apply_mcm(q0),
            Placeable::CxFeed => self.apply_feedforward(q0, q1, false),
            Placeable::CzFeed => self.apply_feedforward(q0, q1, true),
            Placeable::CsFeed => self.apply_feedforward_phase(q0, q1, PI * 0.5),
        }
    }

    /// Apply environmental chip hazards in column `col`.
    pub fn apply_hazard(&mut self, q: usize, haz: CellHazard, has_active_pulse_gate: bool) {
        if q >= self.num_qubits {
            return;
        }
        match haz {
            CellHazard::Dephase => {
                if self.echo_credits[q] > 0 {
                    self.echo_credits[q] -= 1;
                } else {
                    self.apply_phase(q, PI * 0.5);
                    self.dephase_units[q] += 1;
                }
            }
            CellHazard::T1Decay => {
                let p1 = self.qubit_bloch(q).p1;
                self.coherence *= (1.0 - 0.14 * p1.max(0.35)).max(0.0);
            }
            CellHazard::Anharm => {
                // Fast microwave drive on an uncalibrated transmon leaks into |2> unless DRAG is armed
                if has_active_pulse_gate && !self.drag_armed[q] {
                    self.coherence *= 0.68;
                } else if !self.drag_armed[q] {
                    self.coherence *= 0.86;
                }
            }
            CellHazard::ZzCrosstalk => {
                if q + 1 < self.num_qubits && !self.isol_armed[q] && !self.isol_armed[q + 1] {
                    self.apply_cphase(q, q + 1, PI * 0.5);
                }
            }
            CellHazard::OfflineSlot => {}
            CellHazard::PhaseBomb => {
                // Elitzur-Vaidman live bomb on rail q:
                // Any amplitude in |1> triggers the bomb (exploded_prob += P(1)), while surviving |0>
                // branch continues coherently! Equivalent to a weak/projective interaction test.
                let mask = self.bit_mask(q);
                let dim = 1usize << self.num_qubits;
                let mut p_boom = 0.0;
                let mut surviving = Vec::new();
                for br in &self.branches {
                    let mut p0 = 0.0;
                    let mut p1 = 0.0;
                    for i in 0..dim {
                        let pr = br.amps[i].norm_sqr();
                        if (i & mask) == 0 {
                            p0 += pr;
                        } else {
                            p1 += pr;
                        }
                    }
                    p_boom += br.weight * p1;
                    if p0 > 1e-12 {
                        let inv = 1.0 / p0.sqrt();
                        let mut a0 = vec![Complex::ZERO; dim];
                        for i in 0..dim {
                            if (i & mask) == 0 {
                                a0[i] = br.amps[i].scale(inv);
                            }
                        }
                        surviving.push(QuantumBranch {
                            weight: br.weight * p0,
                            amps: a0,
                            cbits: br.cbits,
                        });
                    }
                }
                self.bomb_exploded_prob = (self.bomb_exploded_prob + (1.0 - self.bomb_exploded_prob) * p_boom).clamp(0.0, 1.0);
                if !surviving.is_empty() {
                    let sum_w: f64 = surviving.iter().map(|b| b.weight).sum();
                    if sum_w > 0.0 {
                        for b in &mut surviving {
                            b.weight /= sum_w;
                        }
                    }
                    self.branches = surviving;
                }
            }
        }
    }

    /// Apply a fixed multi-rail black-box oracle or QEC fault block (`fault_case` selects `0=I, 1=q0, 2=q1, 3=q2`).
    pub fn apply_fixed_block(&mut self, blk: &FixedBlock, fault_case: usize) {
        match blk.kind {
            FixedBlockKind::DeutschOracle => {
                // Balanced oracle f(x) = x XOR 1 on (q_start, q_end): y -> y XOR (x XOR 1)
                let qx = blk.q_start;
                let qy = blk.q_end;
                self.apply_x(qx);
                self.apply_cnot(qx, qy);
                self.apply_x(qx);
            }
            FixedBlockKind::BernsteinOracle { secret } => {
                // Data qubits q_start .. q_end-1, ancilla at q_end
                let q_anc = blk.q_end;
                let n_data = q_anc.saturating_sub(blk.q_start);
                for k in 0..n_data {
                    let bit = (secret >> (n_data - 1 - k)) & 1;
                    if bit == 1 {
                        self.apply_cnot(blk.q_start + k, q_anc);
                    }
                }
            }
            FixedBlockKind::Grover2Q { marked } => {
                let m = (marked as usize) & 0b11;
                let q0 = blk.q_start;
                let q1 = blk.q_start + 1;
                if q1 < self.num_qubits {
                    let b0 = (m >> 1) & 1;
                    let b1 = m & 1;
                    if b0 == 0 {
                        self.apply_x(q0);
                    }
                    if b1 == 0 {
                        self.apply_x(q1);
                    }
                    self.apply_cphase(q0, q1, PI);
                    if b0 == 0 {
                        self.apply_x(q0);
                    }
                    if b1 == 0 {
                        self.apply_x(q1);
                    }
                }
            }
            FixedBlockKind::Grover3Q { marked } => {
                let m = (marked as usize) & 0b111;
                let q0 = blk.q_start;
                let q2 = q0 + 2;
                if q2 < self.num_qubits {
                    let m0 = self.bit_mask(q0);
                    let m1 = self.bit_mask(q0 + 1);
                    let m2 = self.bit_mask(q2);
                    let dim = 1usize << self.num_qubits;
                    for br in &mut self.branches {
                        for (i, amp) in br.amps.iter_mut().enumerate().take(dim) {
                            let bits = (((i & m0) != 0) as usize) << 2
                                | (((i & m1) != 0) as usize) << 1
                                | (((i & m2) != 0) as usize);
                            if bits == m {
                                *amp = amp.scale(-1.0);
                            }
                        }
                    }
                }
            }
            FixedBlockKind::ShorMod4 => {
                // 4-qubit Shor / QPE Modular Eigenphase Oracle (phi = 3/8 = 0.011_2):
                // Counting register (q0, q1, q2), eigenstate rail q3:
                // Applies U^(2^k) phase kickback e^(2*pi*i * (3/8) * x) where x = 4*q0 + 2*q1 + q2:
                //   q0: 4 * (3/8) * 2*pi = 3*pi == pi
                //   q1: 2 * (3/8) * 2*pi = 3*pi/2 == -pi/2
                //   q2: 1 * (3/8) * 2*pi = 3*pi/4
                if blk.q_start + 3 < self.num_qubits {
                    let q0 = blk.q_start;
                    let q1 = blk.q_start + 1;
                    let q2 = blk.q_start + 2;
                    let qu = blk.q_start + 3;
                    self.apply_cphase(qu, q0, PI);
                    self.apply_cphase(qu, q1, -PI * 0.5);
                    self.apply_cphase(qu, q2, 3.0 * FRAC_PI_4);
                }
            }
            FixedBlockKind::BitFlipFault3Q => {
                if (1..=3).contains(&fault_case) {
                    let target_q = blk.q_start + (fault_case - 1);
                    if target_q <= blk.q_end {
                        self.apply_x(target_q);
                    }
                }
            }
            FixedBlockKind::PhaseFlipFault3Q => {
                if (1..=3).contains(&fault_case) {
                    let target_q = blk.q_start + (fault_case - 1);
                    if target_q <= blk.q_end {
                        self.apply_z(target_q);
                    }
                }
            }
            FixedBlockKind::Code422Fault => {
                if (1..=4).contains(&fault_case) {
                    let target_q = blk.q_start + (fault_case - 1);
                    if target_q <= blk.q_end {
                        self.apply_x(target_q);
                    }
                } else if (5..=8).contains(&fault_case) {
                    let target_q = blk.q_start + (fault_case - 5);
                    if target_q <= blk.q_end {
                        self.apply_z(target_q);
                    }
                }
            }
            FixedBlockKind::QpeEigenphase5 => {
                // 4-qubit QPE Controlled-U^(4,2,1) Eigenphase Ladder (phi = 5/8 = 0.101_2 = 225 deg):
                // Counting dial (q0, q1, q2), eigenstate rail q3:
                //   q0 (4x): 4 * (5/8) * 2*pi = 5*pi == pi
                //   q1 (2x): 2 * (5/8) * 2*pi = 5*pi/2 == +pi/2
                //   q2 (1x): 1 * (5/8) * 2*pi = 5*pi/4 == -3*pi/4
                if blk.q_start + 3 < self.num_qubits {
                    let q0 = blk.q_start;
                    let q1 = blk.q_start + 1;
                    let q2 = blk.q_start + 2;
                    let qu = blk.q_start + 3;
                    self.apply_cphase(qu, q0, PI);
                    self.apply_cphase(qu, q1, PI * 0.5);
                    self.apply_cphase(qu, q2, -3.0 * FRAC_PI_4);
                }
            }
        }
    }

    /// Basis-state probabilities `P(x)` for `x in 0..2^n` across the ensemble.
    pub fn basis_probabilities(&self) -> Vec<f64> {
        let dim = 1usize << self.num_qubits;
        let mut probs = vec![0.0; dim];
        for br in &self.branches {
            for (i, &amp) in br.amps.iter().enumerate().take(dim) {
                probs[i] += br.weight * amp.norm_sqr();
            }
        }
        probs
    }

    /// Dominant pure branch amplitudes (with global phase normalized so the first significant
    /// amplitude has phase `0`, ensuring crisp, jitter-free phase badges in the UI!).
    pub fn representative_amplitudes(&self) -> Vec<Complex> {
        let dim = 1usize << self.num_qubits;
        let Some(best) = self
            .branches
            .iter()
            .max_by(|a, b| a.weight.partial_cmp(&b.weight).unwrap_or(std::cmp::Ordering::Equal))
        else {
            return vec![Complex::ZERO; dim];
        };
        let mut out = best.amps.clone();
        // Gauge-fix global phase so first basis state with |c| > 1e-4 is real positive
        if let Some(first) = out.iter().copied().find(|c| c.abs() > 1e-4) {
            let rot = Complex::polar(1.0, -first.arg());
            for c in &mut out {
                *c = *c * rot;
            }
        }
        out
    }

    /// Reduced single-qubit Bloch vector `(x, y, z)` and purity `Tr(rho_q^2)`.
    pub fn qubit_bloch(&self, q: usize) -> BlochInfo {
        if q >= self.num_qubits {
            return BlochInfo {
                x: 0.0,
                y: 0.0,
                z: 1.0,
                purity: 1.0,
                radius: 1.0,
                p1: 0.0,
            };
        }
        let mask = self.bit_mask(q);
        let dim = 1usize << self.num_qubits;
        let mut rho00 = 0.0;
        let mut rho11 = 0.0;
        let mut rho01 = Complex::ZERO;

        for br in &self.branches {
            for i in 0..dim {
                if (i & mask) == 0 {
                    let j = i | mask;
                    let a0 = br.amps[i];
                    let a1 = br.amps[j];
                    rho00 += br.weight * a0.norm_sqr();
                    rho11 += br.weight * a1.norm_sqr();
                    rho01 = rho01 + (a0 * a1.conj()).scale(br.weight);
                }
            }
        }
        let x = 2.0 * rho01.re;
        let y = -2.0 * rho01.im;
        let z = rho00 - rho11;
        let r2 = (x * x + y * y + z * z).clamp(0.0, 1.0);
        let radius = r2.sqrt();
        let purity = 0.5 * (1.0 + r2);
        BlochInfo {
            x,
            y,
            z,
            purity,
            radius,
            p1: rho11.clamp(0.0, 1.0),
        }
    }

    /// Pairwise entanglement indicator in `[0.0, 1.0]` between rails `qa` and `qb`
    /// computed from the 2-qubit reduced density matrix purity vs single-qubit purities.
    pub fn pair_entanglement(&self, qa: usize, qb: usize) -> f64 {
        if qa >= self.num_qubits || qb >= self.num_qubits || qa == qb {
            return 0.0;
        }
        let ma = self.bit_mask(qa);
        let mb = self.bit_mask(qb);
        let dim = 1usize << self.num_qubits;
        // Build 4x4 reduced density matrix rho_{ab}
        let mut rho = [[Complex::ZERO; 4]; 4];
        for br in &self.branches {
            for env in 0..dim {
                if (env & ma) != 0 || (env & mb) != 0 {
                    continue;
                }
                let idx = [env, env | mb, env | ma, env | ma | mb];
                for r in 0..4 {
                    for c in 0..4 {
                        rho[r][c] = rho[r][c] + (br.amps[idx[r]] * br.amps[idx[c]].conj()).scale(br.weight);
                    }
                }
            }
        }
        // Pure-state / mixed-state correlation: compare Tr(rho_ab^2) and connected correlator ||rho_ab - rho_a x rho_b||_F
        let mut rho_a = [[Complex::ZERO; 2]; 2];
        let mut rho_b = [[Complex::ZERO; 2]; 2];
        for a in 0..2 {
            for ap in 0..2 {
                rho_a[a][ap] = rho[a * 2][ap * 2] + rho[a * 2 + 1][ap * 2 + 1];
            }
        }
        for b in 0..2 {
            for bp in 0..2 {
                rho_b[b][bp] = rho[b][bp] + rho[2 + b][2 + bp];
            }
        }
        let mut corr2 = 0.0;
        for r in 0..4 {
            for c in 0..4 {
                let prod = rho_a[r >> 1][c >> 1] * rho_b[r & 1][c & 1];
                corr2 += (rho[r][c] - prod).norm_sqr();
            }
        }
        // For a maximally entangled Bell state, ||rho_ab - rho_a (x) rho_b||_F^2 = 0.75
        (corr2 / 0.75).sqrt().clamp(0.0, 1.0)
    }

    /// Reduced 2-qubit fidelity `<Phi+| rho_{ab} |Phi+>` on rails `(qa, qb)` across all measurement branches.
    pub fn fidelity_with_bell_pair(&self, qa: usize, qb: usize) -> f64 {
        if qa >= self.num_qubits || qb >= self.num_qubits || qa == qb {
            return 0.0;
        }
        let ma = self.bit_mask(qa);
        let mb = self.bit_mask(qb);
        let dim = 1usize << self.num_qubits;
        let mut rho00 = 0.0;
        let mut rho33 = 0.0;
        let mut rho03_re = 0.0;
        for br in &self.branches {
            for env in 0..dim {
                if (env & ma) != 0 || (env & mb) != 0 {
                    continue;
                }
                let a00 = br.amps[env];
                let a11 = br.amps[env | ma | mb];
                rho00 += br.weight * a00.norm_sqr();
                rho33 += br.weight * a11.norm_sqr();
                rho03_re += br.weight * (a00 * a11.conj()).re;
            }
        }
        let raw = 0.5 * (rho00 + rho33 + 2.0 * rho03_re);
        (raw * self.coherence * (1.0 - self.bomb_exploded_prob)).clamp(0.0, 1.0)
    }

    /// Exact statevector fidelity `<goal | rho | goal> * coherence * (1 - bomb_exploded)`.
    pub fn fidelity_with_full_state(&self, terms: &[(usize, f64, f64)]) -> f64 {
        let dim = 1usize << self.num_qubits;
        let mut goal = vec![Complex::ZERO; dim];
        let mut norm2 = 0.0;
        for &(idx, re, im) in terms {
            if idx < dim {
                let c = Complex::new(re, im);
                goal[idx] = c;
                norm2 += c.norm_sqr();
            }
        }
        if norm2 <= 1e-15 {
            return 0.0;
        }
        let inv = 1.0 / norm2.sqrt();
        for c in &mut goal {
            *c = c.scale(inv);
        }

        let mut fid = 0.0;
        for br in &self.branches {
            let mut inner = Complex::ZERO;
            for i in 0..dim {
                inner = inner + goal[i].conj() * br.amps[i];
            }
            fid += br.weight * inner.norm_sqr();
        }
        (fid * self.coherence * (1.0 - self.bomb_exploded_prob)).clamp(0.0, 1.0)
    }

    /// Exact reduced single-qubit fidelity `<psi_1q | rho_q | psi_1q> * coherence`.
    pub fn fidelity_with_single_qubit(&self, q: usize, alpha: Complex, beta: Complex) -> f64 {
        if q >= self.num_qubits {
            return 0.0;
        }
        let norm = (alpha.norm_sqr() + beta.norm_sqr()).sqrt().max(1e-12);
        let a = alpha.scale(1.0 / norm);
        let b = beta.scale(1.0 / norm);

        let mask = self.bit_mask(q);
        let dim = 1usize << self.num_qubits;
        let mut rho00 = 0.0;
        let mut rho11 = 0.0;
        let mut rho01 = Complex::ZERO;
        for br in &self.branches {
            for i in 0..dim {
                if (i & mask) == 0 {
                    let j = i | mask;
                    rho00 += br.weight * br.amps[i].norm_sqr();
                    rho11 += br.weight * br.amps[j].norm_sqr();
                    rho01 = rho01 + (br.amps[i] * br.amps[j].conj()).scale(br.weight);
                }
            }
        }
        // <psi|rho|psi> = |a|^2 rho00 + |b|^2 rho11 + 2 Re(a* b rho01)
        let ab_term = 2.0 * (a.conj() * b * rho01).re;
        let raw = a.norm_sqr() * rho00 + b.norm_sqr() * rho11 + ab_term;
        (raw * self.coherence * (1.0 - self.bomb_exploded_prob)).clamp(0.0, 1.0)
    }

    /// Probability of measuring `target_bits` on `measured_qubits` (listed MSB -> LSB).
    pub fn subregister_probability(&self, measured_qubits: &[usize], target_bits: usize) -> f64 {
        let dim = 1usize << self.num_qubits;
        let mut total = 0.0;
        for br in &self.branches {
            for (i, &amp) in br.amps.iter().enumerate().take(dim) {
                let mut bits = 0usize;
                for &q in measured_qubits {
                    bits = (bits << 1) | usize::from((i & self.bit_mask(q)) != 0);
                }
                if bits == target_bits {
                    total += br.weight * amp.norm_sqr();
                }
            }
        }
        (total * self.coherence * (1.0 - self.bomb_exploded_prob)).clamp(0.0, 1.0)
    }

    /// Simulate `shots` empirical projective measurements across all qubits.
    pub fn sample_shots(&self, shots: usize, seed: u64) -> Vec<usize> {
        let probs = self.basis_probabilities();
        let dim = probs.len();
        let mut counts = vec![0usize; dim];
        let mut rng = StdRng::seed_from_u64(seed);
        for _ in 0..shots {
            let r: f64 = rng.gen_range(0.0..1.0);
            let mut acc = 0.0;
            let mut chosen = dim.saturating_sub(1);
            for (i, &p) in probs.iter().enumerate() {
                acc += p;
                if r <= acc {
                    chosen = i;
                    break;
                }
            }
            counts[chosen] += 1;
        }
        counts
    }

    /// Format a clean, readable ASCII Dirac ket string (e.g. `0.707|00> - 0.707i|11>`).
    pub fn format_ket_string(&self, max_terms: usize) -> String {
        let amps = self.representative_amplitudes();
        let n = self.num_qubits;
        let mut terms: Vec<(usize, Complex)> = amps
            .into_iter()
            .enumerate()
            .filter(|(_, c)| c.abs() >= 0.015)
            .collect();
        terms.sort_by(|a, b| b.1.norm_sqr().partial_cmp(&a.1.norm_sqr()).unwrap_or(std::cmp::Ordering::Equal));
        if terms.is_empty() {
            return format!("0.000|{:0width$b}>", 0, width = n);
        }
        let truncated = terms.len() > max_terms;
        terms.truncate(max_terms);
        terms.sort_by_key(|(idx, _)| *idx);

        let mut s = String::new();
        for (k, (idx, c)) in terms.iter().enumerate() {
            let mag = c.abs();
            let ang = c.arg();
            let (sign_str, phase_tag) = classify_phase_ascii(ang, k == 0);
            s.push_str(sign_str);
            s.push_str(&format!("{mag:.3}{phase_tag}|{:0width$b}>", idx, width = n));
        }
        if truncated {
            s.push_str(" + ...");
        }
        if self.branches.len() > 1 {
            s.push_str(&format!("  [{} classical branches]", self.branches.len()));
        }
        s
    }
}

/// Helper mapping complex phase angle `theta in [-pi, pi]` to clean ASCII sign + badge.
pub fn classify_phase_ascii(theta: f64, is_first: bool) -> (&'static str, &'static str) {
    let deg = theta.to_degrees();
    if deg.abs() < 12.0 {
        (if is_first { "" } else { " + " }, "")
    } else if (deg - 180.0).abs() < 12.0 || (deg + 180.0).abs() < 12.0 {
        (if is_first { "-" } else { " - " }, "")
    } else if (deg - 90.0).abs() < 12.0 {
        (if is_first { "" } else { " + " }, "i")
    } else if (deg + 90.0).abs() < 12.0 {
        (if is_first { "-" } else { " - " }, "i")
    } else if (deg - 45.0).abs() < 12.0 {
        (if is_first { "" } else { " + " }, "e^(i*pi/4)")
    } else if (deg + 45.0).abs() < 12.0 {
        (if is_first { "" } else { " + " }, "e^(-i*pi/4)")
    } else {
        let _ = FRAC_PI_8;
        (if is_first { "" } else { " + " }, "*ph")
    }
}

/// Color & A11Y compass glyph label for a complex amplitude phase angle `theta`.
pub fn phase_color_and_glyph(theta: f64) -> (egui::Color32, &'static str) {
    let mut deg = theta.to_degrees();
    if deg < 0.0 {
        deg += 360.0;
    }
    if !(22.5..337.5).contains(&deg) {
        (ACCENT_CYAN, "+1")
    } else if deg < 67.5 {
        (ACCENT_TEAL, "+w")
    } else if deg < 112.5 {
        (ACCENT_GREEN, "+i")
    } else if deg < 157.5 {
        (egui::Color32::from_rgb(163, 230, 53), "-w*")
    } else if deg < 202.5 {
        (ACCENT_RED, "-1")
    } else if deg < 247.5 {
        (ACCENT_ORANGE, "-w")
    } else if deg < 292.5 {
        (ACCENT_AMBER, "-i")
    } else {
        (ACCENT_PURPLE, "+w*")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bell_pair_bloch_and_entanglement_exact() {
        let mut reg = QuantumRegister::from_inits(&[InitState::Zero, InitState::Zero], 0);
        reg.apply_h(0);
        reg.apply_cnot(0, 1);

        let b0 = reg.qubit_bloch(0);
        let b1 = reg.qubit_bloch(1);
        assert!(b0.radius < 1e-9, "Entangled qubit Bloch radius must shrink to 0");
        assert!((b0.purity - 0.5).abs() < 1e-9);
        assert!(b1.radius < 1e-9);
        assert!((reg.pair_entanglement(0, 1) - 1.0).abs() < 1e-6);
        assert!((reg.fidelity_with_full_state(&[(0b00, 1.0, 0.0), (0b11, 1.0, 0.0)]) - 1.0).abs() < 1e-9);
    }

    #[test]
    fn teleportation_mcm_feedforward_exact_across_all_probes() {
        for probe in 0..5 {
            let inits = [InitState::ProbePsi, InitState::Zero, InitState::Zero];
            let ref_reg = QuantumRegister::from_inits(&[InitState::ProbePsi], probe);
            let ref_amps = ref_reg.representative_amplitudes();

            let mut reg = QuantumRegister::from_inits(&inits, probe);
            // Prepare EPR pair on (q1, q2)
            reg.apply_h(1);
            reg.apply_cnot(1, 2);
            // Bell measurement on (q0, q1)
            reg.apply_cnot(0, 1);
            reg.apply_h(0);
            reg.apply_mcm(0);
            reg.apply_mcm(1);
            // Classical feedforward onto q2
            reg.apply_feedforward(1, 2, false);
            reg.apply_feedforward(0, 2, true);

            let fid = reg.fidelity_with_single_qubit(2, ref_amps[0], ref_amps[1]);
            assert!(
                (fid - 1.0).abs() < 1e-9,
                "Teleportation failed on probe {probe}: fid={fid}"
            );
        }
    }
}
