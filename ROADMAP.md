# QC Bench — Future Roadmap & Expansion Plan

Current baseline: **`v1.0.1`** (`Lab 0` Plain-English Symbols Primer + **24 Campaign Levels** across Acts I–IV = **25 Total Labs**, Free-Build Sandbox + `#bp=` & `#challenge=` share links, Live Statevector / 1,024-Shot / OpenQASM 3.0 Inspector `[K]`, `+10ns` Column Debugger `[.]`, 3D Bloch Globes, 1–3 Star Efficiency Ratings, Lab Report & Completion Certificate `[G]`, Touch Erase `[X]`, Colorblind Phase Glyphs `[C]`, and In-App YouTube Lab Video Guide support `[V]`).

---

## Phase 1 — Landing Page Screenshots, Certificate & Pre-Video Polish (Current)
* **Goal:** Lock in final plain-language UX polish across all 25 labs and bring the public download page (`docs/index.html`) to full visual parity with sister project **QN Bench** before batch-rendering videos.
* **Key Tasks:**
  1. **6-Card Retina Screenshot Gallery (`docs/images/` + `docs/index.html`):** Capture real Retina Rust UI screenshots showcasing `Lab 0` (Symbols Primer), `Level 7` (Linked Bell Twins & Entanglement Arcs), `Level 11` (Mid-Circuit Quantum Teleportation), `Level 16` (3-Qubit Grover Wave Magnifier), `Level 23` (3-Qubit Bit-Flip Error Correction), and `Quantum Inspector [K]` (1,024-Shot Sampler + OpenQASM 3.0 over the QFT Rainbow Spiral), with a native `<dialog>` lightbox.
  2. **Printable / Downloadable Completion Certificate (`[G]`):** Unlock a 1-click printable HTML/SVG **Quantum Computing Architect Certificate** inside the Lab Report modal once all 25 labs are completed (with researcher name, stars `/75`, and SHA-256 verification code).
  3. **25-Lab Copy Consistency:** Align all remaining UI tooltips, help entries, and documentation to reflect `Lab 0` + `24 Levels` (`25 Labs` / `75 Stars`).

---

## Phase 2 — 5-Scene Animated 1080p YouTube Video Generator (`Lab 0` + `Levels 1–24`)
* **Goal:** Upgrade `scripts/generate_lab_videos.py` to match QN Bench's full 5-scene 30fps animated studio pipeline using our approachable everyday language.
* **Key Tasks:**
  1. **5 Animated 1080p Scenes per Video:**
     * *Scene 1:* Animated title card & 15 mK cryogenic chip backdrop.
     * *Scene 2:* Animated QPU waveguide rails & 3D Bloch globe illustrating the core puzzle or chip hazard.
     * *Scene 3:* Highlighted plain-English Gate / Hardware Spec cards (`H`, `CNOT`, `ECHO`, `QFT`, `DRAG`, etc.).
     * *Scene 4:* No-spoiler conceptual signal-flow pipeline with a traveling microwave pulse + 3-point checklist.
     * *Scene 5:* Call-to-action outro (`STEP [.]`, `RUN [SPACE]`, `play/` URL).
  2. **Studio Audio & Captions:** Microsoft Edge Neural TTS (`en-US-AndrewNeural`), `-16 LUFS` YouTube loudness normalization, synced `.srt` closed captions, and auto-generated `videos/youtube_metadata.md` titles & descriptions.
  3. **Preview First, Batch Second:** Render `Lab 0` and `Lab 1` first to verify pacing, typography, and plain-English narration before batch-rendering all 25 videos.

---

## Phase 3 — YouTube Upload & Zero-Rebuild Live Activation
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
