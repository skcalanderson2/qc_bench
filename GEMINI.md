# QC Bench — Agent Architecture & Engineering Guide

## Project Overview
**QC Bench** is an educational 2D cryogenic QPU & quantum circuit lab built in **Rust + `eframe`/`egui` 0.31** targeting **WebAssembly**, **macOS Universal**, and **Windows x64**. All graphics, icons (`src/bin/gen_icons.rs`), emblems (`src/emblem.rs`), Bloch spheres, and 15 PCM waveforms (`src/audio.rs`) are 100% procedural (zero external image/audio files in `src/`).

## Module Map (`src/`)
* `src/main.rs` — Native (`eframe::run_native`) & WebAssembly (`eframe::WebRunner`, `#qc_bench_canvas`) entry points.
* `src/model.rs` — Core enums (`InitState`, `Placeable`, `PlacedOp`, `CellHazard`, `FixedBlockKind`, `TargetSpec`, `Overlay`), `SandboxBlueprint` + `#bp=` & `#challenge=` base64url codecs.
* `src/quantum.rs` — Exact `Complex64` statevector & weighted measurement-branch ensemble engine (`QuantumRegister`), Bloch partial traces, pairwise entanglement indicator, $T_1$/$T_2^*$/$ZZ$/Anharmonicity channels, and 1,024-shot sampler.
* `src/qasm.rs` — Standard `OPENQASM 2.0` / `3.0` circuit exporter & importer.
* `src/levels.rs` — `Lab 0` Plain-English Symbols Primer + **32 Campaign Levels** (Acts I–VI, 33 labs total) + `HARDWARE_DOCS` specs.
* `src/glossary.rs` — 42-entry searchable plain-language Quantum Computing & Cryogenic QPU Encyclopedia (`[T]`).
* `src/sim.rs` — `ChipSim` 60 Hz pulse simulator, `+10ns` column stepper, 3D Bloch breadcrumb trails, continuous angle dials (`Rx`/`Ry`/`Rz`), QPU pulse-duration & Virtual-Z telemetry, multi-probe QEC & `[[4,2,2]]` verifier, Educator `#challenge=` Builder + SHA-256 receipts, click-and-drag stroke editor, 64-step Undo/Redo, printable HTML/SVG Certificate generator, and unit tests solving all 33 labs.
* `src/render_bench.rs` — Procedural cryogenic QPU chip, superconducting waveguide rails, couplers, entanglement chords, pulse/T2 budget HUD, and multi-qubit gate schematics.
* `src/render_scopes.rs` — Bottom 3-pane diagnostic deck (Statevector Spectrum, 3D Bloch Spheres with breadcrumb trails, Fidelity/CHSH/Coherence trace) + 33 lab pills (`0..32` + `SANDBOX`).
* `src/ui_modals.rs` — All 9 foreground modals (`egui::Order::Foreground` strictly above `Middle` backdrop).
* `src/audio.rs` — 15 procedural 44.1 kHz PCM waveforms (`rodio` on desktop; Safari-safe WebAudio bridge on WASM).
* `src/video.rs` & `src/updater.rs` — All 33/33 live `docs/videos.json` YouTube Lab Video Guides (`[V]`, verified unique in `cargo test`) and desktop GitHub Releases self-updater.

## Critical Guardrails
* **ASCII-Only UI Glyphs:** Never use Unicode arrows/stars/daggers (`→`, `★`, `†`, `⟨`, `⟩`) in `egui` text; use ASCII (`->`, `*`, `S+`, `|psi>`) or procedural `egui::Painter` shapes (`draw_star_trio`, `draw_bloch_sphere`).
* **Modal Layering:** Every `egui::Window` in `src/ui_modals.rs` must set `.order(egui::Order::Foreground)`.
* **Sidebar `bottom_up`:** Always wrap fixed-height rows inside `Layout::bottom_up` with `allocate_ui_with_layout`.
* **Verification:** Always run `cargo test --offline && cargo check --offline --target wasm32-unknown-unknown` with 0 warnings.
