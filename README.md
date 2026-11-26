# QC Bench — Quantum Computing Processor & Circuit Bench

An educational 2D cryogenic QPU & quantum circuit puzzle lab built in **Rust + `eframe`/`egui`** (compiling to **WebAssembly**, **macOS Universal**, and **Windows x64**) that teaches both the exact linear algebra of quantum computing and the physical engineering stack of real superconducting Quantum Processing Units across **24 campaign levels** + **Free-Build Sandbox Mode**.

## Highlights

* **Exact `Complex64` Quantum Engine + Real QPU Physics:** Simulates pure statevectors, projective mid-circuit measurements (`MCM`) with classical feedforward (`c->X`, `c->Z`), Bloch partial traces & reduced purity, pairwise entanglement chords, $T_2^*$ flux dephasing + Hahn Spin-Echo (`ECH`), DRAG pulse calibration (`DRG`), tunable-coupler $ZZ$ crosstalk isolation (`ISO`), and linear/Heavy-Hex coupler `SWAP` routing.
* **24-Level Curriculum Across 4 Acts:**
  * **Act I (Levels 1–6):** Pauli $\pi$-pulses, Hadamard superposition, $H$-$Z$-$H$ phase interferometry, Clifford $S$ & Magic $T$ phase algebra, $T_2^*$ spin-echo, and fractional $R_y(+45^\circ)$ Rabi ladders.
  * **Act II (Levels 7–12):** Bell pairs ($\lvert\Phi^+\rangle$), Spin Singlet ($\lvert\Psi^-\rangle$), Superdense Coding, 3-qubit GHZ cat states, Quantum Circuit Teleportation (`MCM` + feedforward), and the CHSH Bell Game ($S = 2\sqrt{2}$).
  * **Act III (Levels 13–18):** Phase kickback & Deutsch's Algorithm, Bernstein-Vazirani secret bitstring extraction, 2-qubit & 3-qubit **Grover's Search**, **3-Qubit Quantum Fourier Transform (`QFT`)**, and **Shor's Algorithm Modular Eigenphase Extraction (`QFT†`)**.
  * **Act IV (Levels 19–24):** Broken couplers & `SWAP` routing, native transmon compilation (`CZ` + `H`), anharmonicity leakage & $ZZ$ crosstalk suppression, **Quantum SWAP Test (`CSWAP`)**, **3-Qubit Bit-Flip QEC**, and **Phase-Flip Fault-Tolerant Finale**.
* **Live Quantum Inspector & OpenQASM 3.0 Exporter (`[K]`):** Inspect full Dirac ket strings, 1,024-shot empirical QPU sampling, and copy standard `OPENQASM 3.0;` code ready for IBM Quantum / Qiskit!
* **Free-Build Sandbox (`[S]`) & Educator `#challenge=` Links:** Build up to 8-qubit x 36-step circuits, load starter labs, and share `#bp=<base64url>` blueprints or `#challenge=<base64url>` student assignments.

## Building & Testing from Source

```bash
# Run native desktop app
cargo run --release

# Run full 24-level quantum physics & QEC test suite
cargo test

# Generate procedural macOS .icns, Windows .ico, and web/favicon.png
cargo run --release --bin gen_icons -- --all

# Run locally in browser (WebAssembly via Trunk)
trunk serve --public-url /
```

## Controls

* **L-Click / Tap** — Place 1-qubit gate (or click 2–3 rails sequentially for `CNOT`, `CZ`, `SWAP`, `CCX`, `CSWAP`)
* **R-Click / `[X]`** — Remove placed gate (`[X]` toggles Touch/Tap Erase Mode)
* **`Shift+Click` / `?`** — Inspect any gate or hazard's Unitary Matrix & QPU Physics Spec
* **`SPACE`** — Fire synchronized microwave control pulse wavefront
* **`.` (Period)** — **`+10ns` Column Debugger** (step one gate column at a time while watching Bloch spheres & ket amplitudes evolve)
* **`P`** — Pause / resume pulse animation (`0.5x` / `1x` / `2x`)
* **`L`** — Toggle Live State Preview while editing
* **`C`** — Toggle Colorblind / High-Contrast Phase Glyphs (`+1`, `+i`, `-1`, `-i`, `+w`)
* **`K`** — Open Live Statevector, 1,024-Shot Sampler & **OpenQASM 3.0** Inspector
* **`T` / `F1`** — Open Searchable Quantum Glossary / Interface Manual
* **`S`** — Toggle Free-Build Sandbox Lab (`#bp=` & `#challenge=` links)
* **`G`** — Open 24-Level Quantum Lab Report & Completion Certificate
* **`H` / `I` / `V`** — Open Experiment Briefing / Progressive 2-Tier Hints / Lab Video Guide
* **`Cmd/Ctrl+Z` / `Cmd/Ctrl+Shift+Z`** — 64-step Undo / Redo
