#!/usr/bin/env python3
"""
QC Bench — Automated 1080p YouTube Conceptual Lab Guide Video & Neural TTS Generator.

Generates 1920x1080 30fps H.264 + AAC MP4 videos with Microsoft Edge Neural TTS
(`edge-tts`) and synced `.srt` closed captions for all 24 QC Bench campaign levels.

Usage:
    python3 scripts/generate_lab_videos.py --levels 1
    python3 scripts/generate_lab_videos.py --levels 1-24 --voice en-US-AndrewNeural
"""

from __future__ import annotations

import argparse
import asyncio
from dataclasses import dataclass
from pathlib import Path
import subprocess
import tempfile
import textwrap
from typing import List, Tuple

W, H = 1920, 1080
FPS = 30

BG_DARK = (11, 15, 24)
CARD_BG = (20, 28, 42)
GOLD = (251, 191, 36)
CYAN = (56, 189, 248)
GREEN = (52, 211, 153)
PURPLE = (167, 139, 250)
WHITE = (238, 244, 252)
MUTED = (148, 166, 192)


@dataclass
class LabVideoSpec:
    num: int
    title: str
    act: str
    concept: str
    scenes: List[Tuple[str, str]]  # (Slide Heading, Spoken Narration)


LAB_SPECS: List[LabVideoSpec] = [
    LabVideoSpec(1, "The Microwave Pi-Pulse", "Act I", "Pauli-X & Bloch Poles", [
        ("15 mK Superconducting QPU", "Welcome to QC Bench! Every rail on our cryogenic chip begins cooled near absolute zero in the ground state ket zero."),
        ("Resonant Rabi Rotation", "Applying a calibrated microwave pi-pulse executes a Pauli-X gate, rotating the Bloch vector 180 degrees from the North Pole ket zero to the South Pole ket one."),
    ]),
    LabVideoSpec(2, "Breaking Determinism", "Act I", "Hadamard Superposition", [
        ("Beyond Classical Bits", "A Hadamard gate rotates ket zero onto the Bloch equator, forging an equal-phase superposition ket plus."),
        ("Phase vs Probability", "While individual Z-measurements yield fifty-fifty outcomes, the statevector retains definite relative phase for downstream interference."),
    ]),
    LabVideoSpec(3, "The Invisible Phase", "Act I", "H-Z-H Mach-Zehnder Interferometer", [
        ("Two Hadamards Cancel", "Because Hadamard is self-inverse, two Hadamards in series return ket zero right back to ket zero."),
        ("Virtual-Z Interference", "Inserting a zero-nanosecond Virtual-Z gate flips ket plus into ket minus, steering 100 percent of the output into ket one!"),
    ]),
    LabVideoSpec(4, "Quarter-Turn Phase Algebra", "Act I", "Clifford S & Magic T Gates", [
        ("Sculpting Bloch Longitude", "Each Magic T gate advances quantum phase by 45 degrees, so two T gates synthesize a 90-degree Clifford S rotation."),
        ("Reaching Ket Minus-i", "Combining H, two T gates, and a 180-degree Z flip winds total phase to minus 90 degrees on the Bloch equator."),
    ]),
    LabVideoSpec(5, "Flux Drift & Hahn Spin-Echo", "Act I", "T2* Dephasing & Dynamical Decoupling", [
        ("Low-Frequency Flux Noise", "Magnetic flux drift twists superposition phase along idle superconducting waveguides, spoiling interference."),
        ("Hahn Spin-Echo Refocusing", "Deploying a Spin-Echo module time-reverses quasi-static Z-phase drift across up to two hazard tiles."),
    ]),
    LabVideoSpec(6, "Coherent Rabi Ladder", "Act I", "Fractional Ry(+45) Pulses", [
        ("Climbing in 45-Degree Steps", "Four fractional Ry plus-45 pulses accumulate to a full 180-degree bit flip along the X-Z meridian."),
        ("Phase Lock Mid-Climb", "Use Spin-Echo to keep the equatorial state aligned so every fractional pulse adds constructively."),
    ]),
    LabVideoSpec(7, "Forging a Bell Pair", "Act II", "Maximal Two-Qubit Entanglement", [
        ("Hadamard Plus CNOT", "Preparing control rail zero in ket plus before a CNOT gate entangles both rails into Bell state Phi-plus."),
        ("Reduced Purity & Chords", "Notice each single-qubit Bloch vector shrinks to the center while a violet entanglement chord links the pair!"),
    ]),
    LabVideoSpec(8, "The Spin Singlet", "Act II", "Local Bell-State Steering", [
        ("Four Orthogonal Bell States", "Local Pauli gates on Alice's qubit alone can transform Phi-plus into any of the four maximally entangled Bell states."),
        ("Antisymmetric Singlet", "Combining X and Z on rail zero flips both bit correlation and relative sign to forge Psi-minus."),
    ]),
    LabVideoSpec(9, "Superdense Coding", "Act II", "2 Classical Bits in 1 Qubit", [
        ("Pre-Shared Entanglement", "With one half of a Bell pair, Alice encodes two full classical bits by applying I, X, Z, or XZ locally."),
        ("Bell-Basis Decoder", "When Alice sends her single qubit to Bob, CNOT followed by Hadamard deterministically decodes both bits!"),
    ]),
    LabVideoSpec(10, "3-Qubit GHZ Cat State", "Act II", "Tripartite Entanglement", [
        ("All-or-Nothing Parity", "Cascading a second CNOT extends a Bell pair into the three-qubit GHZ cat state ket 000 plus ket 111."),
        ("Global Coherence", "Every individual rail looks maximally mixed alone, yet all three outcomes lock together on measurement."),
    ]),
    LabVideoSpec(11, "Quantum Circuit Teleportation", "Act II", "Mid-Circuit Readout & Feedforward", [
        ("Disembodied State Transfer", "Quantum Teleportation transmits an unknown state ket psi without moving the physical qubit or violating no-cloning."),
        ("MCM & FPGA Feedforward", "Mid-circuit Bell readout latches two classical bits driving conditional X and Z recovery on Bob's distant rail."),
    ]),
    LabVideoSpec(12, "Winning the CHSH Bell Game", "Act II", "Bell's Theorem & Tsirelson's Bound", [
        ("The 75% Classical Ceiling", "Any local hidden-variable strategy caps CHSH game performance at S equals 2, or 75 percent."),
        ("45-Degree Basis Tilt", "Pairing a Bell state with a 45-degree Ry rotation hits Tsirelson's quantum maximum S equals two root two—85.4 percent!"),
    ]),
    LabVideoSpec(13, "Phase Kickback & Deutsch", "Act III", "Single-Query Oracle Interference", [
        ("Prepare Ancilla in Ket Minus", "When a CNOT or oracle targets ket minus, the target stays unchanged while kicking a minus-one phase back onto the control!"),
        ("One-Shot Global Parity", "Sandwiching the control rail in Hadamards reveals whether f is constant or balanced in a single query."),
    ]),
    LabVideoSpec(14, "Bernstein-Vazirani Key", "Act III", "Single-Shot Secret Extraction", [
        ("Classical N Queries vs Quantum 1", "Extracting an n-bit hidden key classically takes n separate oracle calls."),
        ("Parallel Phase Kickback", "With all data rails in ket plus and the ancilla in ket minus, every 1-bit of the secret key lights up simultaneously!"),
    ]),
    LabVideoSpec(15, "Grover's Search I (2-Qubit)", "Act III", "Inversion About the Mean", [
        ("Phase Oracle Marks the Needle", "Grover's oracle flips only the sign of the hidden target state, leaving probabilities flat at one-quarter."),
        ("The Grover Diffuser", "Applying H, X, Controlled-Z, X, and H reflects amplitudes about their mean—reaching 100 percent in one step!"),
    ]),
    LabVideoSpec(16, "Grover's Search II (3-Qubit)", "Act III", "Multi-Step Amplitude Amplification", [
        ("O(sqrt(N)) Scaling", "Across eight items, one Grover step reaches 78.1 percent; a second step amplifies the target to 94.5 percent!"),
        ("Synthesizing 3-Qubit CCZ", "Wrap Toffoli's target rail in Hadamards to build the three-qubit phase flip inside Iteration 2's Diffuser."),
    ]),
    LabVideoSpec(17, "Quantum Fourier Transform", "Act III", "3-Qubit QFT Rainbow Spiral", [
        ("Time to Phase Frequency", "QFT maps computational basis integers into harmonic phase spirals using Hadamards and binary-fraction controlled phases."),
        ("Bit-Reversal SWAP", "Finish with SWAP between outer rails to restore MSB-to-LSB frequency ordering."),
    ]),
    LabVideoSpec(18, "Shor's Algorithm Core", "Act III", "Modular Eigenphase & Inverse QFT+", [
        ("Periodic Phase Imprinting", "Modular exponentiation kicks hidden eigenphase three-eighths onto our three-qubit counting register."),
        ("Unwinding with QFT+", "Running Inverse QFT in reverse order with conjugated CS-plus and CT-plus gates collapses the wave onto ket 011!"),
    ]),
    LabVideoSpec(19, "Broken Couplers & SWAP Routing", "Act IV", "Heavy-Hex & Linear Chip Topology", [
        ("Nearest-Neighbor Hardware", "Real superconducting chips only wire couplers between adjacent neighbors—outer rails cannot CNOT directly."),
        ("SWAP Shuttle & Uncompute", "Shuttle rail zero across the middle bus rail with SWAP, entangle, and SWAP back to leave the bus clean."),
    ]),
    LabVideoSpec(20, "Native Transmon Compilation", "Act IV", "CZ + Hadamard Basis Synthesis", [
        ("Hardware-Native Entanglers", "Many transmon and neutral-atom QPUs execute symmetric Controlled-Z natively rather than CNOT."),
        ("Basis Conjugation", "Wrap the target rail in Hadamards to turn CZ into directed CNOTs and transfer arbitrary quantum states."),
    ]),
    LabVideoSpec(21, "Leakage & ZZ Crosstalk", "Act IV", "DRAG Shaping & Coupler Isolation", [
        ("Transmon Anharmonicity", "Fast microwave drives risk leaking amplitude into the second excited transmon level without DRAG calibration."),
        ("Cancelling ZZ Crosstalk", "Arm both DRAG and Tunable Coupler Isolation upstream to deliver a pristine Phi-minus Bell state."),
    ]),
    LabVideoSpec(22, "The Quantum SWAP Test", "Act IV", "Nondestructive State Fingerprinting", [
        ("Comparing Unknown States", "Tomography is expensive—the SWAP Test measures state overlap using a single ancilla interferometer!"),
        ("Fredkin CSWAP Interference", "Identical states yield 100 percent zero on the ancilla, while orthogonal states split fifty-fifty."),
    ]),
    LabVideoSpec(23, "3-Qubit Bit-Flip QEC Code", "Act IV", "Syndrome Extraction & Toffoli Recovery", [
        ("Spreading Logical Information", "No-cloning forbids copying ket psi, so we entangle it into alpha ket 000 plus beta ket 111."),
        ("Parity Syndromes", "Downstream CNOTs isolate the two-bit error syndrome onto rails one and two so Toffoli restores 100 percent fidelity!"),
    ]),
    LabVideoSpec(24, "Phase-Flip Fault-Tolerant Finale", "Act IV", "Hadamard-Conjugated Shor QEC", [
        ("Converting Z Faults into X Faults", "Conjugating the 3-qubit code with Hadamard walls maps phase flips in the plus-minus basis into correctable bit flips!"),
        ("Full Cryo Protection", "Combine Spin-Echo drift refocusing with stabilizer syndrome recovery to master fault-tolerant quantum computing!"),
    ]),
]


def parse_range(spec: str) -> List[int]:
    out = []
    for part in spec.split(","):
        part = part.strip()
        if "-" in part:
            a, b = part.split("-", 1)
            out.extend(range(int(a), int(b) + 1))
        elif part:
            out.append(int(part))
    return sorted(set(x for x in out if 1 <= x <= 24))


async def render_level_video(lab: LabVideoSpec, out_dir: Path, voice: str) -> None:
    import edge_tts
    from PIL import Image, ImageDraw, ImageFont

    out_dir.mkdir(parents=True, exist_ok=True)
    slug = f"level{lab.num:02d}"
    mp4_path = out_dir / f"{slug}.mp4"
    srt_path = out_dir / f"{slug}.srt"

    with tempfile.TemporaryDirectory(prefix="qc_vid_") as tmp:
        tmp_p = Path(tmp)
        seg_files = []
        srt_lines = []
        t_cursor = 0.0

        for idx, (heading, text) in enumerate(lab.scenes, start=1):
            mp3_f = tmp_p / f"s{idx}.mp3"
            png_f = tmp_p / f"s{idx}.png"
            seg_f = tmp_p / f"s{idx}.mp4"

            comm = edge_tts.Communicate(text, voice)
            await comm.save(str(mp3_f))

            probe = subprocess.run(
                ["ffprobe", "-v", "error", "-show_entries", "format=duration",
                 "-of", "default=noprint_wrappers=1:nokey=1", str(mp3_f)],
                capture_output=True, text=True, check=True,
            )
            dur = float(probe.stdout.strip()) + 0.4

            img = Image.new("RGB", (W, H), BG_DARK)
            d = ImageDraw.Draw(img)
            font_lg = ImageFont.load_default()
            d.rounded_rectangle([120, 110, W - 120, H - 110], radius=24, fill=CARD_BG, outline=CYAN, width=3)
            d.text((180, 170), f"QC BENCH  |  {lab.act.upper()}  |  LEVEL {lab.num}: {lab.title.upper()}", fill=GOLD, font=font_lg)
            d.text((180, 230), lab.concept, fill=CYAN, font=font_lg)
            d.text((180, 340), heading, fill=GREEN, font=font_lg)
            wrapped = "\n".join(textwrap.wrap(text, width=78))
            d.text((180, 420), wrapped, fill=WHITE, font=font_lg)
            img.save(png_f)

            subprocess.run(
                ["ffmpeg", "-y", "-loop", "1", "-i", str(png_f), "-i", str(mp3_f),
                 "-t", f"{dur:.2f}", "-r", str(FPS), "-c:v", "libx264", "-pix_fmt", "yuv420p",
                 "-c:a", "aac", "-shortest", str(seg_f)],
                check=True, stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL,
            )
            seg_files.append(seg_f)

            def fmt_ts(sec: float) -> str:
                ms = int(round((sec % 1.0) * 1000))
                s = int(sec)
                return f"{s // 3600:02d}:{(s % 3600) // 60:02d}:{s % 60:02d},{ms:03d}"

            srt_lines.append(f"{idx}\n{fmt_ts(t_cursor)} --> {fmt_ts(t_cursor + dur)}\n{text}\n")
            t_cursor += dur

        concat_txt = tmp_p / "concat.txt"
        concat_txt.write_text("".join(f"file '{f}'\n" for f in seg_files), encoding="utf-8")
        subprocess.run(
            ["ffmpeg", "-y", "-f", "concat", "-safe", "0", "-i", str(concat_txt), "-c", "copy", str(mp4_path)],
            check=True, stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL,
        )
        srt_path.write_text("\n".join(srt_lines), encoding="utf-8")
        print(f"Generated {mp4_path} and {srt_path}")


def main() -> None:
    ap = argparse.ArgumentParser(description="Generate QC Bench 1080p Conceptual Lab Guide videos.")
    ap.add_argument("--levels", default="1", help="Level range, e.g. '1' or '1-24'")
    ap.add_argument("--voice", default="en-US-AndrewNeural", help="Edge Neural TTS voice")
    ap.add_argument("--out", default="videos", help="Output directory")
    args = ap.parse_args()

    wanted = set(parse_range(args.levels))
    out_dir = Path(args.out)
    for spec in LAB_SPECS:
        if spec.num in wanted:
            asyncio.run(render_level_video(spec, out_dir, args.voice))


if __name__ == "__main__":
    main()
