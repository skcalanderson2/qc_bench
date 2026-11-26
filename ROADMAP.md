# QC Bench — Future Roadmap & Expansion Plan

Current baseline: **`v1.0.1`** (`Lab 0` Plain-English Symbols Primer + **24 Campaign Levels** across Acts I–IV = **25 Total Labs**, Free-Build Sandbox + `#bp=` & `#challenge=` share links, Live Statevector / 1,024-Shot / OpenQASM 3.0 Inspector `[K]`, `+10ns` Column Debugger `[.]`, 3D Bloch Globes, 1–3 Star Efficiency Ratings, Lab Report & Completion Certificate `[G]`, Touch Erase `[X]`, Colorblind Phase Glyphs `[C]`, and In-App YouTube Lab Video Guide support `[V]`).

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

## Phase 3 — YouTube Upload & Zero-Rebuild Live Activation (Next)
* **Goal:** Publish all 25 conceptual video guides on YouTube and showcase them in-app and on the website.
* **Key Tasks:**
  1. Upload `.mp4` + `.srt` batches to YouTube (working around YouTube's daily upload cap) and paste the 11-character video IDs + playlist URL into `docs/videos.json`.
  2. Push `docs/videos.json` to `main` — both the hosted WebAssembly app (`play/`) and already-installed desktop apps automatically enable **`> WATCH VIDEO GUIDE [V]`** with zero app rebuild.
  3. Add a browsable **25-Lab Video Curriculum** section to `docs/index.html` and cross-link **QC Bench** and **QN Bench**.

---

## Phase 4 — Classroom & Sandbox Power Tools
* **Goal:** Turn QC Bench into a seamless classroom authoring & Qiskit/OpenQASM companion tool.
* **Key Tasks:**
  1. **Dedicated Educator Challenge Builder:** Custom goal prompt editor, per-gate inventory budgets, locked chip hazards, and student verification codes for `#challenge=` links.
  2. **OpenQASM 3.0 Importer:** Paste standard `OPENQASM` circuits into Sandbox Mode to visualize their Bloch trajectories and entanglement arcs step-by-step.
  3. **Click-and-Drag Sandbox Editing:** Rapidly paint or erase gates and hazards across columns/rails.

---

## Phase 5 — Act V Expansion (`Levels 25–28`: NISQ & Early Fault-Tolerant Frontier)
* **Goal:** Introduce modern hybrid quantum-classical and fault-tolerant building blocks in plain language.
* **Planned Labs:**
  1. **Level 25 — Variational Quantum Eigensolver (`VQE`):** Tune rotation dials to find the lowest-energy state of a two-qubit molecule.
  2. **Level 26 — On-Chip Entanglement Swapping:** Link two qubits that never touch by performing a Bell measurement on their partners.
  3. **Level 27 — `[[4,2,2]]` Error-Detecting Code:** Protect two logical qubits at once and catch any single X or Z glitch.
  4. **Level 28 — Quantum Phase Estimation (`QPE`):** Measure an unknown gate's exact turn angle onto a multi-qubit dial.
