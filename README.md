# QC Bench — Quantum Computing Processor & Circuit Bench

An educational 2D cryogenic QPU & quantum circuit puzzle lab built in **Rust + `eframe`/`egui`** (compiling to **WebAssembly**, **macOS Universal**, and **Windows x64**) that teaches quantum computing concepts and real superconducting Quantum Processing Unit hardware in approachable, everyday language across a **Lab 0 Symbols Primer + 32 campaign levels across Acts I–VI (33 labs total)** + **Free-Build Sandbox & Educator Challenge Studio**.

## Highlights

* **Exact `Complex64` Quantum Engine + Real QPU Physics:** Simulates pure statevectors, projective mid-circuit measurements (`MCM`) with classical feedforward (`c->X`, `c->Z`, `c->S`), continuous tunable rotation dials (`Rx(deg)`, `Ry(deg)`, `0ns` Virtual-Z `Rz(deg)`), 3D Bloch partial traces with glowing breadcrumb trails, physical superconducting pulse-duration vs $T_2$ coherence budget telemetry, pairwise entanglement chords, $T_2^*$ flux dephasing + Hahn Spin-Echo (`ECH`), DRAG pulse calibration (`DRG`), tunable-coupler $ZZ$ crosstalk isolation (`ISO`), hair-trigger `PhaseBomb` sensors, and linear/Heavy-Hex coupler `SWAP` routing.
* **Lab 0 Primer + 32-Level Curriculum Across 6 Acts (33 Labs Total):**
  * **Lab 0 (Symbols & Basics Primer):** Plain-English guide to Dirac brackets (`|0>`, `|1>`, `|psi>`), why `sqrt(2)` appears in wave probabilities, reading 3D Bloch globes, and stepping pulses.
  * **Act I (Levels 1–6):** Bit flips, 50/50 quantum coins (`H`), `H-Z-H` wave interference, `S` & `T` phase dials, magnetic wobble `ECHO`, and 45-degree `Ry` climbs.
  * **Act II (Levels 7–12):** Linked Bell twins, Opposite Twins, Superdense Coding, 3-way `GHZ` links, Quantum Circuit Teleportation (`MCM` + feedforward), and beating the 75% limit in the CHSH Game.
  * **Act III (Levels 13–18):** One-look mystery boxes (Deutsch & Bernstein-Vazirani), 2-qubit & 3-qubit **Grover's Wave Magnifier**, **3-Qubit Quantum Fourier Transform (`QFT`)**, and **Shor's Hidden Rhythm Finder (`QFT+`)**.
  * **Act IV (Levels 19–24):** Broken couplers & `SWAP` switches, homemade `CNOT`s (`CZ` + `H`), chip noise shields (`DRAG` & `ISOL`), **Quantum Fingerprint Check (`CSWAP`)**, and **3-Qubit Bit-Flip & Phase-Flip Error Voting**.
  * **Act V (Levels 25–28):** **Molecule Energy Tuner (`VQE`)**, **On-Chip Entanglement Swapping**, **Dual-Qubit `[[4,2,2]]` Error-Detecting Code**, and **Quantum Phase Estimation (`QPE`)**.
  * **Act VI (Levels 29–32):** **Seeing in the Dark (Elitzur-Vaidman Bomb Tester)**, **Graph Puzzle Optimizer (`QAOA` MaxCut)**, **`T`-Gate Magic State Injection (`c->S`)**, and **Protected `[[4,2,2]]` Transversal Logical Gates**.
* **Live Quantum Inspector & OpenQASM 2.0/3.0 Importer + Exporter (`[K]`):** Inspect full Dirac ket strings, 1,024-shot empirical QPU sampling, and copy or paste standard `OPENQASM 2.0` / `3.0` code ready for IBM Quantum / Qiskit!
* **33/33 Plain-English YouTube Video Guides (`[V]`):** Every lab (`Lab 0` through `Level 32`) includes a 5-scene 1080p animated conceptual video guide playable directly inside the browser app (`youtube-nocookie.com`) or on desktop.
* **Free-Build Sandbox (`[S]`) & Educator `#challenge=` Builder:** Build up to 8-qubit x 36-step circuits with click-and-drag painting, load starter labs, share `#bp=<base64url>` blueprints, or author custom `#challenge=<base64url>` student assignments with gate budgets, `[FIXED]` starter gates, and SHA-256 `QCC-` student verification receipts.

## Building & Testing from Source

```bash
# Run native desktop app
cargo run --release

# Run full 33-lab quantum physics, OpenQASM & QEC test suite
cargo test

# Generate procedural macOS .icns, Windows .ico, and web/favicon.png
cargo run --release --bin gen_icons -- --all

# Run locally in browser (WebAssembly via Trunk)
trunk serve --public-url /
```

## Controls

* **L-Click / Drag** — Place or drag-paint 1-qubit gates (or click 2–3 rails sequentially for `CNOT`, `CZ`, `SWAP`, `CCX`, `CSWAP`)
* **R-Click / R-Drag / `[X]`** — Remove or sweep-erase placed gates (`[X]` toggles Touch/Tap Erase Mode)
* **`Shift+Click` / `?`** — Inspect any gate or hazard's Unitary Matrix & QPU Physics Spec
* **`SPACE`** — Fire synchronized microwave control pulse wavefront
* **`.` (Period)** — **`+10ns` Column Debugger** (step one gate column at a time while watching Bloch spheres & ket amplitudes evolve)
* **`P`** — Pause / resume pulse animation (`0.5x` / `1x` / `2x`)
* **`L`** — Toggle Live State Preview while editing
* **`C`** — Toggle Colorblind / High-Contrast Phase Glyphs (`+1`, `+i`, `-1`, `-i`, `+w`)
* **`K`** — Open Live Statevector, 1,024-Shot Sampler & **OpenQASM 2.0/3.0 Importer + Exporter**
* **`T` / `F1`** — Open Searchable Quantum Glossary / Interface Manual
* **`S`** — Toggle Free-Build Sandbox Lab (`#bp=` links & Educator `#challenge=` Builder)
* **`G`** — Open 33-Lab Quantum Lab Report & Printable Completion Certificate
* **`H` / `I` / `V`** — Open Experiment Briefing / Progressive 2-Tier Hints / Lab Video Guide
* **`Cmd/Ctrl+Z` / `Cmd/Ctrl+Shift+Z`** — 64-step Undo / Redo
