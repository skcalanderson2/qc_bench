# QC Bench — Future Roadmap & Expansion Plan

Current shipped release: **`v1.1.0`** (`Lab 0` Plain-English Symbols Primer + **28 Campaign Levels** across Acts I–V = **29 Total Labs**, all **29/29 YouTube Lab Video Guides** live `[V]`, Free-Build Sandbox + `#bp=` & Educator `#challenge=` Builder with SHA-256 student verification receipts, Live Statevector / 1,024-Shot / OpenQASM 2.0 & 3.0 Importer + Exporter `[K]`, Click-and-Drag Gate Painting, `+10ns` Column Debugger `[.]`, 3D Bloch Globes, 1–3 Star Efficiency Ratings, Lab Report & Printable Completion Certificate `[G]`, Touch Erase `[X]`, and Colorblind Phase Glyphs `[C]`).

---

## Phase 1 — Landing Page Screenshots, Certificate & Pre-Video Polish (Completed in `v1.0.2`)
* **Status:** Shipped in `v1.0.2`.
* **Delivered:**
  1. **6-Card Retina Screenshot Gallery (`docs/images/` + `docs/index.html`):** Real Retina Rust UI screenshots showcasing `Lab 0` (Symbols Primer), `Level 7` (Linked Bell Twins & Entanglement Arcs), `Level 11` (Mid-Circuit Quantum Teleportation), `Level 16` (3-Qubit Grover Wave Magnifier), `Level 23` (3-Qubit Bit-Flip Error Correction), and `Quantum Inspector [K]` (1,024-Shot Sampler + OpenQASM 3.0 over the QFT Rainbow Spiral), with a native `<dialog>` lightbox.
  2. **Printable / Downloadable Completion Certificate (`[G]`):** 1-click printable HTML/SVG **Certificate of Quantum Computing Mastery** inside the Lab Report modal once all 25 labs are completed.
  3. **25-Lab Copy Consistency:** Aligned all UI tooltips, help entries, scope headers, and documentation to reflect `Lab 0` + `24 Levels` (`25 Labs` / `75 Stars`).

---

## Phase 2 — 5-Scene Animated 1080p YouTube Video Generator (`Lab 0` + `Levels 1–24`) (Completed)
* **Status:** All **25 `.mp4` videos + 25 `.srt` caption files + `videos/youtube_metadata.md`** generated in `videos/`.
* **Delivered:**
  1. **5 Animated 1080p 30fps Scenes per Video (`scripts/generate_lab_videos.py`):**
     * *Scene 1:* Animated title card, superconducting rails & 3D Bloch globe emblem.
     * *Scene 2:* Animated QPU waveguide rails, hazards/oracles & 3D Bloch compass.
     * *Scene 3:* Highlighted plain-English Gate / Hardware Spec cards.
     * *Scene 4:* No-spoiler conceptual signal-flow pipeline + 3-point checklist.
     * *Scene 5:* Call-to-action outro (`PREVIEW [L]`, `RUN PULSE [SPACE]`, `STEP +10ns [.]`, `play/` URL).
  2. **Studio Audio & Captions:** Microsoft Edge Neural TTS (`en-US-AndrewNeural`) with automatic WebSocket retry backoff, `-16 LUFS` YouTube loudness normalization, sentence-synced `.srt` closed captions, and `videos/youtube_metadata.md`.

---

## Phase 3 — YouTube Upload & Zero-Rebuild Live Activation (Completed in `v1.0.3`)
* **Status:** All **25/25 YouTube Lab Video Guides** live in `docs/videos.json`, in-app `[V]`, and on `docs/index.html`.
* **Delivered:**
  1. All 25 1080p `.mp4` + `.srt` guides uploaded to YouTube and linked in `docs/videos.json` (`"0"`–`"24"`), verified unique & valid in `cargo test`.
  2. Active **`> VIDEO GUIDE [V]`** buttons across all 25 Lab Briefings, the bottom Telemetry Deck, and every row of `Lab Report [G]` (embedded `youtube-nocookie.com` modal on WebAssembly; default browser on Desktop).
  3. Added a browsable **25-Lab Plain-English Video Curriculum** showcase with privacy-preserving `youtube-nocookie.com` modal playback on `docs/index.html` and cross-links with sister lab **QN Bench**.

---

## Phase 4 — Classroom & Sandbox Power Tools (Completed)
* **Status:** Completed & verified (`cargo test` + `wasm32-unknown-unknown`).
* **Delivered:**
  1. **Dedicated Educator Challenge Builder (`src/sim.rs`, `src/ui_modals.rs`):** Two-tab Sandbox Share & Assignment Studio with custom student goal prompts, 4 grading modes (`FULL STATE`, `SINGLE RAIL`, `MEASUREMENT ODDS`, `|psi> TRANSFER`), per-gate student inventory budgets, `Lock/Unlock Gate [FIXED]` chip pre-wiring, `TEST AS STUDENT` playtesting, deterministic 4-hex Assignment IDs, and SHA-256 tamper-evident `QCC-XXXX-XS-XXXXXX` student verification receipts + instructor verifier.
  2. **OpenQASM 2.0 / 3.0 Importer (`src/qasm.rs`, `src/ui_modals.rs`):** Paste or edit standard Qiskit / OpenQASM 2.0 & 3.0 circuits (`qubit`/`qreg`, broadcast gates, `rx`/`ry`/`rz`/`p`/`sx`/`cp` angle expressions, `cx`/`cz`/`swap`/`ccx`/`cswap`, barriers, mid-circuit `measure` + `if (c == 1)` classical feedforward) inside `Quantum Inspector [K]` or `LABS / SHARE` to visualize 3D Bloch trajectories and entanglement arcs step-by-step.
  3. **Click-and-Drag Sandbox & Campaign Editing (`src/render_bench.rs`, `src/sim.rs`):** Smoothly drag-paint 1-qubit gates and chip hazards or right-drag / `[X]` drag-erase across columns and rails with single-step Undo grouping per stroke.

---

## Phase 5 — Act V Expansion (`Levels 25–28`: NISQ & Early Fault-Tolerant Frontier) (Completed)
* **Status:** Completed & verified across all **29 Campaign Labs (`Lab 0` + `Levels 1–28`, 87 Stars)** + all **29/29 YouTube Lab Video Guides** published & live in `docs/videos.json` and `docs/index.html`.
* **Delivered:**
  1. **Level 25 — Molecule Energy Tuner (`VQE`):** Tune a two-orbital hydrogen ($H_2$) hardware-efficient ansatz (`X(q1)` + `Ry(-45)` + `CNOT`) from the 85.4% Hartree-Fock guess to the 100% correlated ground state.
  2. **Level 26 — Linking Strangers (On-Chip Entanglement Swapping):** Splice two separate Bell pairs `(q0, q1)` and `(q2, q3)` via a middle-rail Bell measurement (`CNOT` + `H` + `MCM`) and `c->X` / `c->Z` feedforward to entangle clamped outer strangers `q[0]` and `q[3]` across all 4 readout branches.
  3. **Level 27 — Dual-Qubit Alarm (`[[4,2,2]]` Error-Detecting Code):** Unpack two logical qubits encoded across four rails and pass all 9 hardware verification branches (3 multi-qubit clean probes + all 4 X-faults ringing `q[2]` + all 4 Z-faults ringing `q[3]`).
  4. **Level 28 — The Quantum Protractor (`QPE` Finale):** Prepare active eigenstate `|1>` on `q[3]`, shield magnetic drift on `q[0]` with `Spin-Echo`, and unscramble `CTRL-U^(4,2,1)` phase kickback via Reverse `QFT+` to measure the exact 3-bit angle `|101>` (`5/8 = 225 deg`).
  5. **Glossary, Hardware Encyclopedia & Video Generator:** Added plain-English `VQE`, `E-SWAP`, `[[4,2,2]]`, and `QPE` glossary entries, `CODE_422` & `ORACLE_QPE` hardware specs, and full 5-scene scripts for `Levels 25–28` in `scripts/generate_lab_videos.py`.
