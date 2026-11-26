# QC Bench — Quantum Computing Processor & Circuit Bench
## Master Design, Curriculum & Implementation Plan

> **Working Directory:** `/Users/sysala/SynologyDrive/gemini/qc_bench`  
> **Reference Sister Project (Read-Only):** `/Users/sysala/SynologyDrive/python/qn_bench` (`QN Bench v2.10.3`)  
> **Target Platforms:** WebAssembly (Browser), macOS Universal (`arm64` + `x86_64`), Windows x64  
> **Core Stack:** Rust 2021 + `eframe` 0.31 / `egui` 0.31 • 100% Procedural Graphics & Audio (Zero External Binary Assets)

---

## 1. Executive Vision: Why QC Bench Stands Apart

Most quantum computing tools fall into one of two extremes:
1. **Dry textbook circuit composers** (static gate icons on white wires with an instant bar chart at the end—hiding *when* and *how* interference, phase kickback, and decoherence actually unfold), or
2. **Purely metaphorical puzzle games** that invent fictional mechanics disconnected from real quantum algorithms and real quantum hardware.

**QC Bench** applies the exact formula that made **QN Bench** compelling: **teach both the exact conceptual mathematics of quantum computing AND the real physical engineering constraints of a cryogenic Quantum Processing Unit (QPU)** on a tactile, real-time animated bench.

* **Tactile Cryogenic QPU Aesthetic:** Instead of plain paper lines, the workspace is a dark machined **15 mK Dilution-Refrigerator QPU Chip & Microwave Pulse Bench**—gold-plated superconducting coplanar waveguide rails (`q[0]..q[n-1]`), coaxial SMA input ports, dispersive readout resonators, tunable couplers, magnetic flux-noise zones, crosstalk hazards, and cryogenic single-shot detectors.
* **Animated Time-Domain Execution (`RUN PULSE [SPACE]` & `+10ns STEP [.]`):** Pressing `SPACE` fires synchronized microwave/laser control wavepackets sweeping left-to-right across nanosecond clock columns (`t = 0, 1, 2, ...`) at 60 Hz. As the wavefront crosses each gate or hardware hazard, learners *watch* each qubit's **3D-projected Bloch vector**, **complex phase wheel**, **multi-qubit entanglement arcs**, and **exact $2^n$ complex statevector amplitudes** transform step by step.
* **Dual-Layer Mastery (Algorithms + Hardware):** Learners progress from single-qubit superposition and Ramsey phase interference through Bell states, Superdense Coding, Teleportation, Deutsch-Jozsa, Bernstein-Vazirani, **Grover's Search**, **Quantum Fourier Transform (QFT)**, and **Shor's Period-Finding core**, culminating in **real NISQ & Fault-Tolerant QPU engineering**—SWAP routing around broken chip couplers, native-gate transpilation (`CZ` + Virtual-`Z`), Hahn spin-echo dynamical decoupling (`T2` refocusing), crosstalk suppression, and **3-Qubit Quantum Error Correction (QEC)** with mid-circuit syndrome measurement and classical feedforward.

---

## 2. System Architecture & Module Map (`qc_bench/`)

Modeled directly on `QN Bench`'s clean separation of physics/math, rendering, UI modals, and platform bridges:

```text
qc_bench/
├── Cargo.toml                  # Rust 2021, eframe/egui 0.31, serde, sha2, rand, png (+ native/wasm targets)
├── Trunk.toml                  # WASM build config (public_url = "./" or "/")
├── build.rs                    # Windows icon resource embedding
├── release.sh                  # macOS Universal build, Developer ID sign, notarize, DMG/ZIP, GitHub Release
├── installer_win.iss           # Inno Setup Windows x64 per-user installer script
├── LICENSE / NOTICE            # PolyForm Noncommercial 1.0.0 (code) + CC BY-NC-SA 4.0 (curriculum)
├── GEMINI.md / README.md       # Agent architecture rules & public documentation
├── PLAN.md                     # This master engineering & curriculum plan
├── web/
│   ├── index.html              # Trunk entry with `data-wasm-opt="0"` & dark cryogenic loader
│   └── favicon.png             # Generated procedurally via `gen_icons`
├── docs/
│   ├── index.html              # Public GitHub Pages download & curriculum showcase site
│   ├── videos.json             # Live async YouTube Lab Video Guide manifest
│   └── images/                 # Retina screenshots
├── scripts/
│   └── generate_lab_videos.py  # Automated 1080p 30fps Pillow + ffmpeg + Edge Neural TTS video generator
├── .github/workflows/
│   ├── deploy-pages.yml        # Trunk WASM build + GitHub Pages deployment (`/play/`)
│   └── build-windows.yml       # Automated Windows x64 `.exe` + `.zip` release attachment
└── src/
    ├── main.rs                 # Native (`eframe::run_native`) & WASM (`eframe::WebRunner`) entry points
    ├── version.rs              # Version constants, repo/Pages URLs
    ├── model.rs                # Core enums (`Gate`, `Placeable`, `BoardHazard`, `TargetSpec`, `Overlay`),
    │                           # `CircuitBlueprint`, `#bp=` & `#challenge=` base64url codecs, palette
    ├── quantum.rs              # Exact Complex64 statevector & noisy channel engine (up to 10 qubits):
    │                           # unitaries, Bloch partial trace, purity, entanglement mutual info,
    │                           # T1/T2 decay, ZZ crosstalk, projective mid-circuit readout & 1024-shot sampler
    ├── qasm.rs                 # Live OpenQASM 2.0 / 3.0 exporter (and simple parser for Sandbox import)
    ├── levels.rs               # 24 Campaign Levels (Acts I–IV), gate/depth par tables, `HARDWARE_DOCS` (30+ specs)
    ├── glossary.rs             # Searchable Quantum Computing Encyclopedia (~36 physics, algorithm & QPU terms)
    ├── sim.rs                  # Fixed-60Hz bench simulation (`ChipSim`), animated pulse wavefronts,
    │                           # `+10ns` single-column/sub-frame debugger, Live State Preview (`[L]`),
    │                           # 64-step Undo/Redo, 1–3 star efficiency scoring, unit test suite for all 24 levels
    ├── render_bench.rs         # Procedural `egui::Painter` cryogenic QPU grid (`ScrollArea::both()`),
    │                           # superconducting rails, multi-qubit control bridges, couplers, live entanglement
    │                           # chords, Bloch mini-badges, Colorblind phase glyphs (`[C]`), Touch Erase (`[X]`)
    ├── render_scopes.rs        # Responsive bottom 3-pane diagnostic deck:
    │                           # (1) Statevector Amplitude & Phase Scope, (2) Per-Qubit Bloch Spheres,
    │                           # (3) Fidelity / Coherence / 1024-Shot Histogram + Level Pills (`1..24` + `SANDBOX`)
    ├── ui_modals.rs            # All modal windows strictly on `egui::Order::Foreground`:
    │                           # Briefing (+ 2-tier hints & Video `[V]`), Hardware/Unitary Matrix Spec,
    │                           # UI Help (`[F1]`), Glossary (`[T]`), Statevector/Matrix/OpenQASM Inspector (`[K]`),
    │                           # Sandbox & Educator Challenge Share (`#bp=` / `#challenge=`), Lab Report & Certificate (`[G]`),
    │                           # and Desktop Self-Update modal
    ├── audio.rs                # 18 procedural PCM quantum/cryo SFX (`rodio` native + Safari-safe WebAudio WASM)
    ├── emblem.rs               # Procedural RGBA QPU Bloch-Hexagon app emblem renderer
    ├── video.rs                # Baked + live GitHub Pages `videos.json` catalog + WASM DOM / Desktop player
    ├── updater.rs              # Native GitHub Releases SHA-256 + macOS TeamIdentifier self-updater
    ├── app.rs                  # `eframe::App` shell, sidebar palette, bottom-up controls, shortcuts, persistence
    └── bin/
        └── gen_icons.rs        # Procedural `.icns`, `.ico`, and `favicon.png` generator
```

---

## 3. Core Quantum Math & Physical QPU Rules (`src/quantum.rs`)

Every puzzle and Sandbox experiment runs **exact complex quantum mechanics** (`Complex64` double-precision statevector $\lvert\psi\rangle = \sum_{x=0}^{2^n-1} c_x \lvert x\rangle$, normalized to $\sum |c_x|^2 = 1$), augmented by deterministic or trajectory-averaged physical QPU channel operators so hardware constraints behave predictably for puzzle solving.

### 3.1 Qubit Register & Grid Topology
* **Campaign Register Size:** `1` to `5` qubits (`q[0]` top rail = MSB or LSB selectable in display, standardized clearly as `|q0 q1 ...>` left-to-right so visual top-to-bottom rail order matches ket bit order `|q0 q1 q2>`—avoiding Qiskit's notorious beginners' bit-ordering confusion, while exporting compliant little-endian OpenQASM 3.0!).
* **Sandbox Register Size:** Expandable from `1` up to **`8` qubits** (`256` basis states; optional `10`-qubit power mode) and up to **`48` time-step columns** (`t = 0..47`, `10ns` per column).
* **Coupling Map (`CouplerMask`):** On ideal algorithm levels, any two rails can be linked by `CNOT`/`CZ`. On **Hardware Topology** levels (Act IV), physical coupler bridges are drawn between specific rails (e.g., linear `q0-q1-q2-q3` or broken coupler `q1-X-q2`), requiring `SWAP` routing or ancilla bridges.

### 3.2 Placeable Quantum Gates & QPU Hardware (`Placeable`)

| Category | Component | Symbol / Tile | Exact Unitary / Physical Action |
| :--- | :--- | :--- | :--- |
| **Pauli & Clifford** | **Pauli-X ($\pi$ Pulse)** | `X` | Bit flip $\lvert 0\rangle \leftrightarrow \lvert 1\rangle$; $180^\circ$ Bloch rotation around $X$-axis (`10ns` microwave pulse). |
| | **Pauli-Y** | `Y` | Bit + phase flip ($\lvert 0\rangle \to i\lvert 1\rangle, \lvert 1\rangle \to -i\lvert 0\rangle$); $180^\circ$ around $Y$. |
| | **Pauli-Z (Virtual-Z)** | `Z` | Phase flip $\lvert 1\rangle \to -\lvert 1\rangle$. **Zero physical pulse error** (teaches real superconducting LO frame-shift Virtual-$Z$!). |
| | **Hadamard** | `H` | Superposition & $X \leftrightarrow Z$ basis swap: $\lvert 0\rangle \to \lvert +\rangle, \lvert 1\rangle \to \lvert -\rangle$. |
| | **Phase `S` / `Sdg`** | `S` / `S+` | Quarter-turn $Z$-phase ($\pm 90^\circ$: $\lvert 1\rangle \to \pm i\lvert 1\rangle$). |
| **Non-Clifford & Rotations** | **Magic `T` / `Tdg`** | `T` / `T+` | Eighth-turn $Z$-phase ($\pm 45^\circ$: $\lvert 1\rangle \to e^{\pm i\pi/4}\lvert 1\rangle$); unlocks universal quantum computation. |
| | **Tunable Rotations** | `Rx` / `Ry` / `Rz` | Stepping angles ($\pm\pi/6, \pm\pi/4, \pm\pi/3, \pm\pi/2, 3\pi/4$) via click/scroll for CHSH, QFT, and variational puzzles. |
| **Multi-Qubit Entanglers** | **Controlled-NOT** | `CNOT` (`*` -> `X`) | Flips target qubit iff control qubit is $\lvert 1\rangle$; creates Bell entanglement & phase kickback. |
| | **Controlled-Z** | `CZ` (`*` -- `*`) | Native superconducting/neutral-atom entangler: applies $-1$ phase iff $\lvert 11\rangle$ (symmetric across rails!). |
| | **Controlled-Phase** | `CP(k)` (`CS`, `CT`) | Controlled $\pi/2$ (`CS`) and $\pi/4$ (`CT`) phase gates for exact **Quantum Fourier Transform** construction. |
| | **SWAP Router** | `SWAP` (`x` -- `x`) | Exchanges quantum states of two coupled rails to route information across chip topology gaps. |
| | **Toffoli / Fredkin** | `CCX` / `CSWAP` | 3-qubit reversible `CCNOT` (oracles & QEC decoders) and Controlled-SWAP (SWAP Test). |
| **QPU Hardware & QEC** | **Spin-Echo / DD** | `ECHO` | Refocuses deterministic $Z$-phase drift accumulated across `DEPHASE_ZONE` ($T_2^*$) tiles! |
| | **DRAG Pulse Calibrator** | `DRAG` | Pre-compensates microwave pulse spectrum so subsequent fast gates on `ANHARM_TILE` incur `0%` $\lvert 2\rangle$-leakage. |
| | **Crosstalk Isolator** | `ISOL` | Deactivates parasitic `ZZ_CROSSTALK` coupling between two adjacent rails during parallel operations. |
| | **Mid-Circuit Readout** | `MCM` -> `c[k]` | Projectively measures a rail mid-circuit onto classical wire `c[k]` to trigger conditional `X_IF` / `Z_IF` feedforward! |

### 3.3 Board Hazards, Fixed Hardware & Target Evaluators
* **Fixed Initial States:** Rails can initialize in $\lvert 0\rangle$, $\lvert 1\rangle$, $\lvert +\rangle$, or a secret mystery state $\lvert\psi_{\text{in}}\rangle = \alpha\lvert 0\rangle + \beta\lvert 1\rangle$ (verified across all 4 tomographically complete input probes $\lvert 0\rangle, \lvert 1\rangle, \lvert +\rangle, \lvert +i\rangle$ so players cannot "cheat" Teleportation or QEC with a hardcoded state prep!).
* **Fixed Black-Box Oracles (`ORACLE`):** Multi-rail locked unitary blocks for Deutsch, Bernstein-Vazirani, Grover, and Shor levels.
* **Environmental Chip Hazards:**
  * `DEPHASE_ZONE` ($T_2^*$ Flux Drift): Rotates phase by $+\pi/2$ per tile unless cancelled via Hahn `ECHO` refocusing (`Z(\theta) -> X -> Z(\theta) -> X` or `ECHO` module).
  * `T1_DECAY_ZONE` (Thermal Relaxation): Degrades excited $\lvert 1\rangle$ fidelity by `-8%` per idle column if circuit depth is bloated—rewarding compact parallel gate scheduling!
  * `ZZ_CROSSTALK`: Injects unwanted `CZ`-like phase drift when adjacent rails carry simultaneous $\lvert 11\rangle$ amplitude unless shielded by `ISOL` or staggered.
  * `FAULT_CHANNEL` (QEC Levels): Deterministically tests all single-qubit error branches (`I`, `X` on `q0`, `X` on `q1`, `X` on `q2`—or `Z` phase flips) across verification sweeps to prove true fault-tolerant recovery!
* **Target Evaluators (`TargetMode`):**
  1. **Statevector Fidelity (`FIDELITY >= 99%`):** Global-phase-invariant overlap $F = |\langle\psi_{\text{goal}}\vert\psi_{\text{out}}\rangle|^2$ (or reduced-state overlap on target rails when ancillas are uncomputed/discarded).
  2. **Multi-Input Channel Verification (Teleportation / QEC / QFT):** Automatically sweeps a basis of test inputs in rapid succession (visualized as a 4-probe burst!) to verify the circuit implements the true quantum operation, not a coincidence.
  3. **Oracle Query / Shot Threshold (Grover / BV / CHSH):** Measures target probability $\ge 90\%$ or CHSH win rate $> 84\%$ ($S > 2.7$).

---

## 4. Visual UX, Accessibility & Telemetry Design

### 4.1 The Cryogenic QPU Bench (`src/render_bench.rs`)
* **Fixed `76px` Grid Tiles inside `egui::ScrollArea::both()` (`ScrollStyle::solid()`):** Expands cleanly on large monitors and adds solid scrollbars on compact screens or large Sandbox circuits.
* **Color & Phase Encoding (+ Colorblind `[C]` Mode):**
  * Quantum phase $\phi \in [0, 2\pi)$ is crucial in QC. Every wavepacket, basis bar, and rail preview displays phase via **both** a vivid lab palette (`+1` Cyan `0°`, `+i` Emerald `90°`, `-1` Rose-Red `180°`, `-i` Amber-Gold `270°`) **and**, in Colorblind/Pattern Mode `[C]`, crisp **compass-needle clock ticks + explicit ASCII phase badges (`+`, `+i`, `-`, `-i`)**.
* **Visualizing Entanglement Without Confusion:**
  * Single-qubit Bloch vectors are computed via exact partial trace $\rho_k = \text{Tr}_{\neq k}(\lvert\psi\rangle\langle\psi\rvert)$. When two qubits entangle into $\lvert\Phi^+\rangle$, each individual Bloch arrow smoothly contracts to the center of its sphere (purity $0.5$) while a **pulsing violet/cyan Entanglement Chord** arcs vertically between the entangled rails (`I(q_a : q_b) > 0`), instantly solving the #1 beginner misconception ("Why can't an entangled pair just be two separate Bloch spheres?").
* **Pinned Top HUD Strip:**
  * `PREVIEW [L]` toggle (shows instant live ideal circuit evolution as gates are placed/removed), `DEPTH: d | GATES: g (PAR: p)` counter, coupling-map status, and `REGISTER: N QUBITS x M STEPS`.

### 4.2 Bottom 3-Pane Quantum Telemetry Deck (`src/render_scopes.rs`)
1. **Left Scope — Complex Statevector Spectrum (`|psi>`):**
   * Bars for basis states (`|000> .. |111>`, auto-filtering top-16 nonzero states on 5–8 qubit Sandbox benches) with height = probability $|c_x|^2$, fill/compass = phase $\arg(c_x)$, and dashed target-probability markers.
2. **Center Scope — Live Qubit Bloch Array & Purity:**
   * Procedural 3D-projected wire spheres (`X`, `Y`, `Z` axes) for `q[0]..q[k-1]` updating at 60 Hz as the pulse wavefront sweeps across the circuit, with hover readouts (`<X>, <Y>, <Z>, Purity`).
3. **Right Scope — Adaptive Protocol Scope:**
   * *Algorithm Mode:* Fidelity $F(t)$ & Coherence trace over nanosecond ticks.
   * *CHSH / Grover / Shor Mode:* 1,024-Shot QPU Measurement Histogram + Classical vs. Quantum Advantage gauge.
   * *QEC Mode:* Stabilizer Syndrome Parity table (`Z0Z1`, `Z1Z2`) & Logical Qubit Fidelity across all fault branches.

### 4.3 Deep Quantum Inspector & OpenQASM 3.0 Modal (`[K]`)
* **Full Dirac Ket Readout:** Formatted exact symbolic/numeric ket string (e.g., `0.707 |00> - 0.707i |11>`).
* **Unitary / Density Matrix Visualizer:** Procedural real/imaginary phase-magnitude grid (`2^n x 2^n` up to 4 qubits; reduced subsystem view above 4 qubits).
* **1,024-Shot Hardware Sampler:** Click `SAMPLE 1024 SHOTS` to simulate shot noise and inspect empirical counts.
* **One-Click OpenQASM 3.0 Export:** Generates clean, standard `OPENQASM 3.0;` code for the current Campaign or Sandbox circuit so students and educators can run their exact bench creation on real IBM Quantum / IonQ / Rigetti hardware!

---

## 5. Complete 24-Level Curriculum & Sandbox (`src/levels.rs`)

### Act I — Single-Qubit Superposition, Phase & Coherence (Levels 1–6)
1. **L1: The Pi-Pulse (`X` Gate)** — Drive $\lvert 0\rangle \to \lvert 1\rangle$ with a resonant microwave $\pi$-pulse; read Bloch North vs. South pole.
2. **L2: Coin Toss in Cryo (`H` Superposition)** — Prepare $\lvert +\rangle$ and observe 50/50 projective collapse vs. coherent statevector.
3. **L3: The Invisible Phase (`H - Z - H` Interferometer)** — Why $Z$ seems to "do nothing" to probabilities until a second Hadamard converts phase (`|+>` vs `|->`) into deterministic bit outcomes!
4. **L4: Quarter-Turn Synthesis (`S`, `T` & Offline `X` Drive)** — Synthesize a deterministic bit flip and a $\lvert +i\rangle$ state when the direct `X` microwave channel is offline (`H · S · S · H`).
5. **L5: Ramsey Fringe & $T_2^*$ Dephasing (`DEPHASE_ZONE` + `ECHO`)** — Magnetic flux drift scrambles relative phase mid-rail; deploy a Hahn Spin-Echo refocusing sequence to restore $100\%$ interference visibility.
6. **L6: Quantum Bomb Tester (Interaction-Free Phase Sensing)** — Use tuned `Ry` rotations and interference to detect a phase hazard with minimal disturbance.

### Act II — Entanglement, Nonlocality & Quantum Protocols (Levels 7–12)
7. **L7: Forging a Bell Pair (`H` + `CNOT` -> $\lvert\Phi^+\rangle$)** — Create maximal entanglement; observe single-qubit Bloch vectors shrink to the origin while pair correlation hits $100\%$.
8. **L8: The Four Bell States ($\lvert\Phi^\pm\rangle, \lvert\Psi^\pm\rangle$)** — Transform $\lvert\Phi^+\rangle$ into the antisymmetric singlet $\lvert\Psi^-\rangle$ via local single-rail operations.
9. **L9: Superdense Coding** — Transmit 2 classical bits (`11`) by touching *only* Alice's qubit, then build Bob's Bell-basis decoder (`CNOT` + `H`).
10. **L10: 3-Qubit GHZ Cat State** — Synthesize $\frac{\lvert 000\rangle + \lvert 111\rangle}{\sqrt{2}}$ under minimum circuit-depth par.
11. **L11: Quantum Circuit Teleportation (`MCM` + Feedforward)** — Transfer an unknown 4-probe state $\lvert\psi\rangle$ from `q[0]` to `q[2]` using an EPR pair, mid-circuit Bell readout, and conditional `X`/`Z` recovery.
12. **L12: Winning the CHSH Bell Game ($S = 2\sqrt{2}$)** — Configure Alice & Bob's measurement basis rotations (`Ry`) to violate Bell's classical $75\%$ ceiling ($\approx 85.4\%$).

### Act III — Landmark Quantum Algorithms (Levels 13–18)
13. **L13: Phase Kickback & Deutsch's Algorithm** — Prepare an $\lvert -\rangle$ ancilla so a mystery 1-bit oracle kicks its answer back into the control qubit's phase in **1 query**.
14. **L14: Bernstein-Vazirani Secret Key (`s = 1011`)** — Extract a hidden 4-bit key from a multi-rail inner-product oracle in **one single pulse sweep** (vs. 4 classical queries).
15. **L15: Grover's Search I (2-Qubit Needle in a Haystack)** — Construct the **Grover Diffusion Operator** (`H - X - CZ - X - H`) after a phase oracle to hit **$100\%$ probability in 1 step**.
16. **L16: Grover's Search II (3-Qubit Amplification & Over-Rotation)** — Amplify 1 marked item out of 8 across **2 Grover iterations** ($\approx 94.5\%$) and see why a 3rd iteration *overshoots* the target!
17. **L17: The 3-Qubit Quantum Fourier Transform (`QFT`)** — Build the exact `QFT` (`H`, `CS`, `CT`, `SWAP`) to map time-domain phase waves into sharp frequency peaks.
18. **L18: Shor's Algorithm Core (Quantum Period Finding)** — Couple a modular-exponentiation oracle with **Inverse QFT (`QFT†`)** to extract hidden period $r=4$—the quantum engine behind RSA factoring.

### Act IV — Real QPU Hardware Compilation & Error Correction (Levels 19–24)
19. **L19: Heavy-Hex Topology & Broken Couplers (`SWAP` Routing)** — Route entangling gates across non-adjacent rails (`q[0]` to `q[3]`) around a dead coupler before $T_1$ relaxation drops fidelity below threshold.
20. **L20: Native Transmon Gate Compilation (`CZ` + `H` + Virtual-`Z`)** — Compile a target `CNOT` + `Toffoli`-like circuit using *only* native superconducting hardware gates (`CZ`, `H`, `T`/`Tdg`, `Z`).
21. **L21: Transmon Anharmonicity & $ZZ$ Crosstalk (`DRAG` + `ISOL`)** — Eliminate $\lvert 2\rangle$-level leakage on fast drives and cancel parasitic `ZZ` phase shifts on parallel neighboring rails.
22. **L22: The Quantum SWAP Test (`CSWAP` Fingerprinting)** — Nondestructively measure state overlap $|\langle\phi\vert\psi\rangle|^2$ via ancilla interferometry.
23. **L23: 3-Qubit Bit-Flip Error Correction Code** — Encode $\lvert\psi_L\rangle$ across `q[0..2]`, survive single-qubit `X` faults on *any* rail, extract `Z0Z1`/`Z1Z2` syndromes onto ancillas (`q[3..4]`), and apply feedforward recovery for **$100\%$ logical fidelity**.
24. **L24: Grand Finale — Phase-Flip Shor Code & Fault-Tolerant Link** — Conjugate into the Hadamard (`+/-`) basis (`X0X1`, `X1X2` stabilizers) while mitigating $T_2$ drift and chip routing constraints to protect a quantum state end-to-end!

### Free-Build Sandbox (`[S]`) & Educator Challenge Mode (`#challenge=`)
* Unlimited gates, parameterized rotations, custom qubit counts (`1..8`), custom coupling topologies, noise toggles (`Ideal` vs `Realistic NISQ`), 6 built-in Starter Labs, JSON import/export, `#bp=<base64url>` shareable URLs, **and `#challenge=<base64url>` Educator Assignment Links** (locking fixed tiles, custom inventory budgets, custom goal prompt, and par target—bringing `QN Bench` Roadmap Milestone A directly into `QC Bench` v1.0!).

---

## 6. Proven Engineering Guardrails (Inherited from `QN Bench`)

1. **Strict ASCII UI Text Policy:** `egui` default fonts (`Ubuntu-Light` / `Hack`) render Unicode arrows/stars/checkmarks (`→`, `★`, `✓`, `†`, `⟨`, `⟩`) as `□` tofu. Use clean ASCII (`|psi>`, `|0>`, `->`, `S+`, `T+`, `>`, `||`, `UNDO`, `REDO`, `*`) in text labels, and draw mathematical symbols, ket brackets, Bloch axes, stars (`draw_star_trio`), and phase arcs procedurally via `egui::Painter`.
2. **Cross-Platform Modal Z-Order:** Every `egui::Window` in `src/ui_modals.rs` MUST set `.order(egui::Order::Foreground)` above `modal_backdrop` (`egui::Order::Middle`).
3. **Sidebar `bottom_up` Clipping Prevention:** Wrap every horizontal row inside `Layout::bottom_up` with `ui.allocate_ui_with_layout(Vec2::new(w, h), Layout::left_to_right(Align::Center), ...)`.
4. **WASM & Safari Compatibility:** Keep `data-wasm-opt="0"` in `web/index.html` and retain the battle-tested `window.AudioContext || window.webkitAudioContext` + `Float32Array` + `resume().then()` WebAudio unlock bridge in `src/audio.rs`.
5. **Verification Discipline:** Every milestone must pass `cargo test --offline && cargo check --offline --target wasm32-unknown-unknown` with **0 errors and 0 warnings**, including automated unit tests proving both failure modes (unmitigated noise, wrong phase, single-input spoofing) and winning par solutions across all **24 levels**.

---

## 7. Phased Implementation Roadmap

### Phase 1 — Core Scaffolding, Quantum Math Engine & OpenQASM (`v0.1`)
* Initialize `Cargo.toml`, `Trunk.toml`, `web/index.html`, `build.rs`, `LICENSE`, `NOTICE`, and `GEMINI.md` inside `qc_bench/`.
* Implement `src/model.rs` (grid constants, cryogenic dark/gold/cyan palette, `Gate`/`Placeable`, `BoardHazard`, `CircuitBlueprint`, `#bp=` & `#challenge=` base64url codecs).
* Implement `src/quantum.rs` (exact `Complex64` statevector simulator up to 10 qubits, partial-trace Bloch vectors & purity, entanglement mutual information, $T_1$/$T_2$/$ZZ$ hardware channels, mid-circuit measurement + feedforward, 1,024-shot sampler) + `src/qasm.rs` (OpenQASM 3.0 exporter) with comprehensive unit tests (Bell states, QFT, Grover, Teleportation, QEC).

### Phase 2 — Simulation Engine (`ChipSim`) & 24-Level Curriculum (`v0.4`)
* Implement `src/levels.rs` (all **24 Campaign Levels** across Acts I–IV, par gate/depth tables, and `HARDWARE_DOCS` unitary/physics encyclopedia) + `src/glossary.rs` (36 searchable QC terms).
* Implement `src/sim.rs` (`ChipSim`: 60 Hz animated control-pulse wavefronts, `+10ns` single-step debugger, Live State Preview `[L]`, multi-probe channel verification for Teleportation/QEC, 64-step Undo/Redo, 1–3 star scoring, and unit tests solving all 24 levels + verifying failure modes).

### Phase 3 — Procedural Cryogenic QPU Renderer & 3-Pane Scopes (`v0.7`)
* Implement `src/render_bench.rs` (machined cryogenic QPU chip, superconducting waveguide rails, SMA ports, gate schematics, control-target bridges, entanglement chords, per-rail Bloch mini-spheres, Colorblind phase compass glyphs `[C]`, Touch Erase `[X]`, drag-paint, and rich hover tooltips).
* Implement `src/render_scopes.rs` (3-pane telemetry deck: Complex Statevector Spectrum, Live Bloch Sphere Array, Adaptive Fidelity/Histogram/Syndrome scope + playback controls + `1..24` & `SANDBOX` pills).

### Phase 4 — Modals, Audio, App Shell, Icons & Polish (`v0.9`)
* Implement `src/ui_modals.rs` (Level Briefing + 2-tier hints, Hardware/Unitary Matrix Spec, UI Help `[F1]`, Glossary `[T]`, Statevector/Matrix/OpenQASM Inspector `[K]`, Sandbox & `#challenge=` Share modal, Lab Report & Completion Certificate `[G]`, Desktop Updater modal).
* Implement `src/audio.rs` (18 procedural microwave/cryo/interference PCM SFX), `src/emblem.rs`, `src/bin/gen_icons.rs`, `src/video.rs`, `src/updater.rs`, and `src/app.rs` + `src/main.rs`.

### Phase 5 — Multi-Platform Packaging, Website & Lab Video Pipeline (`v1.0.0`)
* Create `release.sh` (macOS Universal `arm64`+`x86_64` bundle, signing, notarization, DMG/ZIP), `installer_win.iss`, `.github/workflows/deploy-pages.yml`, and `.github/workflows/build-windows.yml`.
* Build `docs/index.html` + `docs/videos.json` and adapt `scripts/generate_lab_videos.py` for the 24 QC Bench Conceptual Lab Guides.
* Run full native + WASM verification, generate Retina icons & screenshots, and prepare `v1.0.0` launch!
