# QC Bench — Roadmap & Expansion Plan

Current shipped release: **`v1.2.0`** (`Lab 0` Plain-English Symbols Primer + **32 Campaign Levels** across Acts I–VI = **33 Total Labs / 99 Stars**, `29` YouTube Lab Video Guides live `[V]` + 4 Act VI video scripts ready, **3D Bloch Breadcrumb Trails**, **Continuous Angle Rotation Dials (`Rx(deg)`, `Ry(deg)`, `Rz(deg)`)**, **Physical QPU Pulse-Duration & `0ns` Virtual-Z Coherence Budget HUD**, Free-Build Sandbox + `#bp=` & Educator `#challenge=` Builder with SHA-256 `QCC-` student verification receipts, Live Statevector / 1,024-Shot / OpenQASM 2.0 & 3.0 Importer + Exporter `[K]`, Click-and-Drag Gate Painting, `+10ns` Column Debugger `[.]`, Lab Report & Printable Completion Certificate `[G]`, Touch Erase `[X]`, Colorblind Phase Glyphs `[C]`, and Desktop Self-Updater `[U]` with rendered Markdown release notes).

---

## Completed Milestones (`Phases 1–7`)

### Phase 1 — Landing Page Screenshots, Certificate & Plain-English Polish (Completed in `v1.0.2`)
* **Status:** Completed & shipped (`v1.0.1` – `v1.0.2`).
* **Delivered:**
  1. **Plain-Language Curriculum Pass (`Lab 0` + `Levels 1–24`):** Added `Lab 0: Quantum Symbols & First Steps` with 4 beginner-friendly Symbol Decoder Cards and simplified every briefing, progressive hint, hardware card, and glossary entry into everyday language.
  2. **6-Card Retina Screenshot Gallery (`docs/images/` + `docs/index.html`):** Native `--capture-screenshots` CLI harness and `<dialog closedby="any">` lightbox gallery showcasing `Lab 0`, `Level 7` (Bell Twins), `Level 11` (Quantum Teleportation), `Level 16` (Grover Search), `Level 23` (Bit-Flip QEC), and `Quantum Inspector [K]`.
  3. **Printable / Downloadable Completion Certificate (`[G]`):** 1-click printable HTML/SVG **Certificate of Quantum Computing Mastery** with SHA-256 verification hash inside the Lab Report modal.

### Phase 2 — 5-Scene Animated 1080p YouTube Video Generator (Completed in `v1.0.3`)
* **Status:** Completed (`29/29` `.mp4` videos + `.srt` captions + YouTube-safe `videos/youtube_metadata.md`).
* **Delivered:**
  1. **5 Animated 1080p 30fps Scenes per Video (`scripts/generate_lab_videos.py`):** Title card with 3D Bloch emblem, animated superconducting rails & pulse wavefront, highlighted Gate/Hardware Spec cards, no-spoiler conceptual pipeline, and call-to-action outro.
  2. **Studio Audio & Captions:** Microsoft Edge Neural TTS (`en-US-AndrewNeural`) with automatic WebSocket retry backoff, `-16 LUFS` YouTube loudness normalization, and sentence-synced `.srt` closed captions.

### Phase 3 — YouTube Upload & Zero-Rebuild Live Activation (Completed in `v1.0.3`)
* **Status:** Completed & shipped (`v1.0.3`, expanded to all `29/29` guides in `v1.1.0`).
* **Delivered:**
  1. All Lab Video Guides uploaded to the public [Quantum Computing - QC-Bench Playlist](https://www.youtube.com/playlist?list=PLSA2BTNMzFZY) and linked in `docs/videos.json`, verified unique & valid in `cargo test`.
  2. Active **`> VIDEO GUIDE [V]`** buttons across Lab Briefings, the bottom Telemetry Deck, and every row of `Lab Report [G]` (embedded `youtube-nocookie.com` modal on WebAssembly; default browser on Desktop).
  3. Browsable multi-Act **Plain-English Video Curriculum** accordion with `Expand all / Collapse all` and privacy-preserving `youtube-nocookie.com` modal playback on `docs/index.html`.

### Phase 4 — Classroom & Sandbox Power Tools (Completed in `v1.1.0`)
* **Status:** Completed & shipped in `v1.1.0`.
* **Delivered:**
  1. **Dedicated Educator Challenge Builder (`src/sim.rs`, `src/ui_modals.rs`):** Two-tab Sandbox Share & Assignment Studio with custom student goal prompts, 4 grading modes (`FULL STATE`, `SINGLE RAIL`, `MEASUREMENT ODDS`, `|psi> TRANSFER`), per-gate student inventory budgets, `Lock/Unlock Gate [FIXED]` chip pre-wiring, `TEST AS STUDENT` playtesting, deterministic 4-hex Assignment IDs, and SHA-256 tamper-evident `QCC-XXXX-XS-XXXXXX` student verification receipts + instructor verifier.
  2. **OpenQASM 2.0 / 3.0 Importer (`src/qasm.rs`, `src/ui_modals.rs`):** Paste or edit standard Qiskit / OpenQASM 2.0 & 3.0 circuits (`qubit`/`qreg`, broadcast gates, `rx`/`ry`/`rz`/`p`/`sx`/`cp` angle expressions, `cx`/`cz`/`swap`/`ccx`/`cswap`/`ccz`, barriers, mid-circuit `measure` + `if (c == 1)` classical feedforward) inside `Quantum Inspector [K]` or `LABS / SHARE`.
  3. **Click-and-Drag Sandbox & Campaign Editing (`src/render_bench.rs`, `src/sim.rs`):** Smoothly drag-paint 1-qubit gates and chip hazards or right-drag / `[X]` drag-erase across columns and rails with single-step Undo grouping per stroke.

### Phase 5 — Act V Expansion (`Levels 25–28`: NISQ & Early Fault-Tolerant Frontier) (Completed in `v1.1.0`)
* **Status:** Completed & shipped in `v1.1.0` (**29 Total Labs / 87 Stars** + **29/29 YouTube Video Guides** live).
* **Delivered:**
  1. **Level 25 — Molecule Energy Tuner (`VQE`):** Tune a two-orbital hydrogen ($H_2$) hardware-efficient ansatz (`X(q1)` + `Ry(-45)` + `CNOT`) from the 85.4% Hartree-Fock guess to the 100% correlated ground state.
  2. **Level 26 — Linking Strangers (On-Chip Entanglement Swapping):** Splice two separate Bell pairs `(q0, q1)` and `(q2, q3)` via a middle-rail Bell measurement (`CNOT` + `H` + `MCM`) and `c->X` / `c->Z` feedforward to entangle clamped outer strangers `q[0]` and `q[3]` across all 4 readout branches.
  3. **Level 27 — Dual-Qubit Alarm (`[[4,2,2]]` Error-Detecting Code):** Unpack two logical qubits encoded across four rails and pass all 9 hardware verification branches (3 multi-qubit clean probes + all 4 X-faults ringing `q[2]` + all 4 Z-faults ringing `q[3]`).
  4. **Level 28 — The Quantum Protractor (`QPE` Finale):** Prepare active eigenstate `|1>` on `q[3]`, shield magnetic drift on `q[0]` with `Spin-Echo`, and unscramble `CTRL-U^(4,2,1)` phase kickback via Reverse `QFT+` to measure the exact 3-bit angle `|101>` (`5/8 = 225 deg`).
  5. **Glossary, Hardware Encyclopedia & Update Modal Polish:** Added plain-English `VQE`, `E-SWAP`, `[[4,2,2]]`, and `QPE` glossary entries, `CODE_422` & `ORACLE_QPE` hardware specs, all 4 Act V YouTube videos, and pure-Rust rich Markdown rendering in the Desktop Software Update modal (`[U]` in `v1.1.1`).

### Phase 6 — Continuous Angle Dials, Bloch Trails & Real QPU Timing (Completed in `v1.2.0`)
* **Status:** Completed & shipped in `v1.2.0`.
* **Delivered:**
  1. **3D Bloch Breadcrumb Trails (`[.] STEP` & Live Preview):** Renders a glowing step-by-step trajectory along each 3D Bloch sphere (`t0 -> t1 -> t2...`) so learners can watch exact rotation arcs during `Ry` climbs, Quantum Zeno resets, `H-Z-H` interference, and `VQE` / `QAOA`.
  2. **Continuous Angle Rotation Dials (`Rx(deg)`, `Ry(deg)`, `Rz(deg)`):** Added tunable `-180..+180 deg` angle dials with sidebar slider & preset pills (`-90`, `-60`, `-45`, `+30`, `+45`, `+60`, `+90`), backward-compatible `#bp=` / `#challenge=` serialization, and arbitrary continuous-angle `rx` / `ry` / `rz` / `p` / `u1` OpenQASM 2.0 & 3.0 import/export.
  3. **Physical QPU Pulse-Duration & Coherence Budget Meter:** Top HUD displays critical-path superconducting pulse time vs an `80 us` $T_2$ coherence window (`Virtual-Z = 0ns`, `1Q = 20ns`, `Echo = 40ns`, `2Q = 60ns`, `Feedforward = 80ns`, `SWAP = 140ns`, `CCX/CSWAP = 220ns`, `MCM = 350ns`) and highlights zero-time `Virtual-Z` (`Z` / `Rz(deg)`) frame updates.

### Phase 7 — Act VI: Quantum Counterfactuals, Optimization & Magic States (`Levels 29–32`) (Completed in `v1.2.0`)
* **Status:** Completed & shipped in `v1.2.0` (**33 Total Labs / 99 Stars**).
* **Delivered:**
  1. **Level 29 — Seeing in the Dark (Elitzur-Vaidman Bomb Tester):** Activated `CellHazard::PhaseBomb`! Six gentle `+30 deg` `Dial Ry` nudges flip empty dud crates 100% to `|1>` while keeping hair-trigger live bombs `66.0%` unexploded on `|0>` via the Quantum Zeno effect (beating coarse 45-degree steps).
  2. **Level 30 — Graph Puzzle Optimizer (`QAOA` MaxCut):** Apply a tunable `Dial Rx(+60 deg)` mixer across 3 coupled rails to convert `-90 deg` edge phase tags into `65.4%` probability on optimal MaxCut team splits `|010>` and `|101>`.
  3. **Level 31 — Teleporting a Gate (`T`-Gate Magic State Injection):** Added `Placeable::CsFeed` (`c->S`) and OpenQASM `if (c == 1) { s q; }` support to inject an exact `+45 deg` `T` rotation onto `|psi>` from a `|T>` helper state with zero `T` gates in inventory.
  4. **Level 32 — Protected Logical Gate (`[[4,2,2]]` Transversal Logic Finale):** Execute transversal Logical $\overline{CZ}$ (`CZ(0,1) + CZ(2,3)`) and `0ns` Virtual-Z Logical $\bar{Z}_0$ (`Z(0) + Z(3)`) directly inside the `[[4,2,2]]` vault while still catching all 8 single-rail `X` and `Z` glitches 100%!

---

## Next Horizon — Future Expansion Roadmap (`Phases 8–9`)

### Phase 8 — Vector Circuit Diagrams, Multi-Lab Packs & Caption Sync
* **Goal:** Streamline classroom grading, lab report publishing, and YouTube maintenance.
* **Planned Tools:**
  1. **SVG / PNG Circuit Diagram Exporter (`[K]`):** Export crisp vector schematics of any bench circuit (Cryo Dark or Print-Light theme) for slides, homework, and papers.
  2. **Multi-Challenge Homework Packs (`#pack=`):** Bundle 3–5 custom `#challenge=` exercises into a single link with a unified student progress checklist and one combined SHA-256 verification receipt.
  3. **YouTube `.srt` Caption & Metadata Sync CLI (`scripts/sync_youtube.py`):** Official YouTube Data API v3 helper (`captions.insert` / `videos.update`) to attach `.srt` closed captions and sync descriptions across all published videos in one command (avoids `videos.insert` so videos are never locked private).

### Phase 9 — Unified Two-Course Quantum Suite (`QC Bench` + `QN Bench`)
* **Goal:** Pair **QC Bench** (*Inside the 15 mK Processor*) and sister project **QN Bench** (*Across the Quantum Internet*) into a cohesive end-to-end curriculum, bringing `#challenge=` Assignment Builder, Printable Certificates, and Click-and-Drag ergonomics to `QN Bench`.
