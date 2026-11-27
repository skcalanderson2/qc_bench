#!/usr/bin/env python3
"""
QC Bench — Automated 1080p YouTube Lab Guide Video & Neural Voiceover Generator.

Generates 5-scene animated Conceptual Lab Guide videos (1920x1080, 30fps H.264 + AAC)
with studio-quality Microsoft Edge Neural TTS narration (`edge-tts`), -16 LUFS loudness
normalization, synced `.srt` closed captions, and YouTube upload metadata for all 25
QC Bench labs (Lab 0 Symbols Primer + Campaign Levels 1–24).

Usage:
    # Generate Lab 0 & Level 1 preview videos:
    .venv/bin/python scripts/generate_lab_videos.py --levels 0,1

    # Generate all 25 lab videos (Lab 0 through Level 24):
    .venv/bin/python scripts/generate_lab_videos.py --levels 0-24 --skip-existing

    # Try an alternate neural voice:
    .venv/bin/python scripts/generate_lab_videos.py --levels 0 --voice en-US-AvaNeural
"""

from __future__ import annotations

import argparse
import asyncio
import math
import os
import subprocess
import sys
import tempfile
import textwrap
from dataclasses import dataclass, field
from pathlib import Path
from typing import List, Optional, Tuple

import edge_tts
from PIL import Image, ImageDraw, ImageFont

# --- Video & Cryogenic QPU Palette (matches src/model.rs) ---
W, H = 1920, 1080
FPS = 30
SCENE_GAP_SEC = 0.45

BG_DARK = (11, 15, 24)
CHIP_BG = (16, 22, 34)
GRID_BG = (20, 27, 40)
GRID_LINE = (36, 48, 68)
CARD_BG = (16, 23, 36)
TEXT_WHITE = (238, 244, 252)
TEXT_MUTED = (148, 166, 192)

GOLD = (214, 172, 76)      # Superconducting waveguide rails
AMBER = (251, 191, 36)     # Pulse / Drift / Feedforward
CYAN = (56, 189, 248)      # Hadamard / +1 Phase (0 deg)
GREEN = (52, 211, 153)     # +i Phase / Success / Spin-Echo
RED = (244, 63, 94)        # Pauli-X / -1 Phase / Fault Alert
PURPLE = (167, 139, 250)   # Entanglement / CNOT / Oracles
TEAL = (45, 212, 191)      # Couplers / SWAP / Shor
ORANGE = (251, 146, 60)    # Ry Rotations / Anharmonicity
SILVER = (196, 212, 234)   # Clamped / Neutral


@dataclass
class HardwareCard:
    tag: str
    title: str
    accent: Tuple[int, int, int]
    spec: str
    detail: str


@dataclass
class PipelineStage:
    label: str
    sub: str
    color: Tuple[int, int, int]


@dataclass
class LabScript:
    num: int
    slug: str
    title: str
    subtitle: str
    act_label: str
    concept_tag: str
    # Scene 2 QPU chip preview & Bloch globe configuration
    num_qubits: int
    inits: List[str]
    fixed_items: List[Tuple[int, int, int, str, Tuple[int, int, int]]] = field(default_factory=list)
    # (col 0..5, q_top, q_bot, label, color)
    broken_couplers: List[int] = field(default_factory=list)
    # bloch_mode: "pole0", "pole1", "equator", "phase270", "wobble", "climb", "entangled", "rainbow"
    bloch_mode: str = "pole0"
    goal_badge: str = "GOAL: |0>"
    fail_banner: str = "UNSOLVED WITHOUT YOUR QUANTUM GATES!"
    fail_color: Tuple[int, int, int] = AMBER
    # Scene 3 plain-English gate & hardware cards (3 cards)
    cards: List[HardwareCard] = field(default_factory=list)
    # Scene 4 conceptual signal-flow stages & 3-point checklist
    pipeline: List[PipelineStage] = field(default_factory=list)
    strategy_bullets: List[str] = field(default_factory=list)
    # 5 spoken plain-English voiceover paragraphs (no raw ASCII ket symbols!)
    narration: List[str] = field(default_factory=list)


def build_lab_scripts() -> List[LabScript]:
    """Plain-English 5-scene video scripts for Lab 0 + Levels 1–24 (25 videos total)."""
    return [
        # ---------------- LAB 0 ----------------
        LabScript(
            num=0,
            slug="quantum_symbols_primer",
            title="Quantum Symbols & First Steps",
            subtitle="Plain-English Guide to |0>, |1>, |+>, and the 3D Bloch Globe",
            act_label="STARTER PRIMER",
            concept_tag="EVERYDAY LANGUAGE • SYMBOLS & FIRST GATE",
            num_qubits=1,
            inits=["|0>"],
            fixed_items=[(1, 0, 0, "X", RED)],
            bloch_mode="pole1",
            goal_badge="GOAL: |0> (OFF)",
            fail_banner="FACTORY X SWITCH FLIPS |0> TO |1> — FLIP IT BACK!",
            fail_color=AMBER,
            cards=[
                HardwareCard("|0> & |1>", "Ket Name-Tags", CYAN,
                             "|0> = OFF (Up)  |  |1> = ON (Down)",
                             "The angled bracket symbol is called a ket. Think of it as a simple name-tag showing what state a quantum bit is in."),
                HardwareCard("sqrt(2)", "Why Square Root of 2?", GREEN,
                             "(1 / sqrt(2))^2 = 1/2 = 50% Chance",
                             "Quantum states act like waves, and measurement odds equal wave height squared—so dividing by root 2 gives a 50/50 split!"),
                HardwareCard("3D GLOBE", "The Bloch Compass", PURPLE,
                             "Up = |0>  |  Down = |1>  |  Sideways = 50/50",
                             "The 3D globe at the bottom center shows your qubit like a compass needle pointing up, down, or sideways on the equator."),
            ],
            pipeline=[
                PipelineStage("START |0>", "Switch OFF (Up)", CYAN),
                PipelineStage("FIXED X", "Flips ON to |1>", RED),
                PipelineStage("YOUR X GATE", "Flips Back to |0>", GREEN),
                PipelineStage("READOUT", "100% Match!", GREEN),
            ],
            strategy_bullets=[
                "Read the gold wire left-to-right like sheet music as the pulse sweeps across.",
                "Just like flipping a wall light switch twice, a second X gate turns |1> right back into |0>.",
                "Try pressing period (STEP) to watch the 3D globe needle flip in slow motion!",
            ],
            narration=[
                "Welcome to QC Bench, Lab Zero: Quantum Symbols and First Steps! You do not need a physics degree to master quantum computing—in this quick starter lab, we translate every symbol on screen into plain everyday language.",
                "First, those angled brackets around zero, one, or psi are called kets—think of them as simple name tags for a quantum bit, or qubit. Ket zero means completely off, pointing straight up on the 3D globe, while ket one means completely on, pointing straight down. On our wire, a factory X switch flips our qubit on to ket one.",
                "Why do quantum formulas often divide by the square root of two? Because qubits behave like waves, and the chance of measuring zero or one equals the wave height squared. One over root two, squared, equals one half—a clean fifty-fifty blend! Meanwhile, the 3D Bloch globe acts like a compass needle showing whether your qubit points up, down, or sideways.",
                "Reading a quantum circuit is just like reading music from left to right. Since the factory X switch already flipped ket zero to ket one, placing your own X switch afterward flips it right back off to ket zero.",
                "Place your X gate on an open square, press Space to fire the microwave pulse, or tap the period key to step one column at a time. Welcome aboard the quantum bench!",
            ],
        ),

        # ---------------- LEVEL 1 ----------------
        LabScript(
            num=1,
            slug="flipping_a_quantum_bit",
            title="Flipping a Quantum Bit",
            subtitle="Turning |0> into |1> with a Microwave X Gate",
            act_label="ACT I • BASICS",
            concept_tag="SINGLE-QUBIT NOT SWITCH • PAULI-X",
            num_qubits=1,
            inits=["|0>"],
            fixed_items=[],
            bloch_mode="pole0",
            goal_badge="GOAL: |1> (ON)",
            fail_banner="IDLE WIRE STAYS IN |0> (0% MATCH WITH |1>)",
            fail_color=RED,
            cards=[
                HardwareCard("15mK RAIL", "Cooled Starting Wire", GOLD,
                             "Starts calm and OFF in |0> (North Pole)",
                             "Real superconducting chips are chilled colder than deep space so every qubit starts cleanly in ket zero."),
                HardwareCard("PAULI-X", "Quantum NOT Switch", RED,
                             "Flips |0> <-> |1> (180 deg top-to-bottom)",
                             "A timed microwave pulse flips the 3D globe needle straight from the North Pole down to the South Pole."),
                HardwareCard("SPECTRUM", "Live Outcome Bars", CYAN,
                             "Left bar = 0  |  Right bar = 1",
                             "Watch the bottom-left bar chart jump from 100 percent on zero over to 100 percent on one!"),
            ],
            pipeline=[
                PipelineStage("INPUT |0>", "North Pole (OFF)", CYAN),
                PipelineStage("X PULSE", "180 deg Flip", RED),
                PipelineStage("SOUTH POLE", "Needle Down", GREEN),
                PipelineStage("OUTPUT |1>", "100% ON!", GREEN),
            ],
            strategy_bullets=[
                "Your qubit enters on the left in |0> with its 3D globe needle pointing straight UP.",
                "Place a single Pauli-X gate on the gold rail to flip the needle straight DOWN to |1>.",
                "Notice how only 1 gate is needed to earn all 3 efficiency stars!",
            ],
            narration=[
                "Welcome to Level 1: Flipping a Quantum Bit. Now let's control a fresh superconducting qubit from scratch.",
                "Every gold wire on a quantum chip starts cooled near absolute zero so the qubit rests calmly in ket zero—completely off, with its compass needle pointing straight up to the North Pole. If we fire a pulse across an empty wire, nothing flips and our match score stays at zero.",
                "To flip a qubit from off to on, engineers send a short, tuned burst of microwaves called a Pauli X gate. Think of the X gate as the quantum version of a classic NOT switch: it rotates the globe needle 180 degrees from the North Pole straight down to the South Pole, ket one.",
                "Select the Pauli X gate from the right sidebar and place it on any open square along rail zero. As soon as the pulse crosses your gate, the outcome bar jumps to one hundred percent on ket one.",
                "Press Space to run your pulse and lock in three optimal stars!",
            ],
        ),

        # ---------------- LEVEL 2 ----------------
        LabScript(
            num=2,
            slug="the_50_50_quantum_coin",
            title="The 50/50 Quantum Coin",
            subtitle="Superposition & the Hadamard (H) Gate",
            act_label="ACT I • BASICS",
            concept_tag="SUPERPOSITION • SPINNING COIN |+>",
            num_qubits=1,
            inits=["|0>"],
            fixed_items=[],
            bloch_mode="equator",
            goal_badge="GOAL: |+> (50/50)",
            fail_banner="STUCK IN DEFINITE |0> — NEED 50/50 BLEND |+>",
            fail_color=AMBER,
            cards=[
                HardwareCard("HADAMARD (H)", "50/50 Coin Spinner", CYAN,
                             "Turns |0> -> |+>  (and |1> -> |->)",
                             "Tilts the qubit needle 90 degrees from the North Pole onto the middle equator, creating an equal blend of 0 and 1."),
                HardwareCard("STATE |+>", "Balanced Plus Wave", GREEN,
                             "50% |0> and 50% |1> with '+' sign",
                             "Like a coin spinning in mid-air: until a detector checks it, the qubit genuinely carries both 0 and 1 together."),
                HardwareCard("EQUATOR", "Sideways Needle", PURPLE,
                             "Horizontal needle = 50/50 Superposition",
                             "Whenever a qubit needle lies flat on the globe's middle ring, zero and one have equal 50 percent bars."),
            ],
            pipeline=[
                PipelineStage("INPUT |0>", "Definite OFF", CYAN),
                PipelineStage("H GATE", "90 deg Tilt", CYAN),
                PipelineStage("EQUATOR |+>", "50% 0 + 50% 1", GREEN),
                PipelineStage("VERIFIED", "Balanced Blend!", GREEN),
            ],
            strategy_bullets=[
                "Unlike an X gate (which flips 180 degrees to |1>), the H gate stops halfway at 90 degrees!",
                "Check the bottom-left chart: both the 0 bar and the 1 bar rise to 50% in cyan.",
                "Open the Quantum Inspector with K anytime to test 1,024 simulated coin tosses!",
            ],
            narration=[
                "Welcome to Level 2: The Fifty-Fifty Quantum Coin. Here we take our first step beyond ordinary computer bits into superposition.",
                "A normal bit in your phone or laptop must be either zero or one. A qubit can sit halfway between them—like a coin spinning in mid-air—holding an equal fifty-fifty blend of zero and one at the exact same time.",
                "The tool that spins a quantum coin is the Hadamard gate, labeled H. Instead of flipping the needle all the way from up to down, Hadamard tilts it ninety degrees onto the globe's middle equator, creating the balanced state called ket plus.",
                "Place a single Hadamard gate on rail zero. Watch how both the zero bar and the one bar rise to fifty percent in bright cyan while the 3D needle points cleanly sideways.",
                "Fire your pulse with Space, and try opening the Inspector with K to watch one thousand twenty-four simulated measurements split roughly half and half!",
            ],
        ),

        # ---------------- LEVEL 3 ----------------
        LabScript(
            num=3,
            slug="waves_that_cancel_and_add",
            title="Waves That Cancel & Add",
            subtitle="Wave Sign (Phase) & Quantum Interference",
            act_label="ACT I • BASICS",
            concept_tag="WAVE INTERFERENCE • H -> Z -> H",
            num_qubits=1,
            inits=["|0>"],
            fixed_items=[(1, 0, 0, "H", CYAN), (4, 0, 0, "H", CYAN)],
            bloch_mode="equator",
            goal_badge="GOAL: |1> (100%)",
            fail_banner="TWO H GATES ALONE CANCEL BACK TO |0>!",
            fail_color=RED,
            cards=[
                HardwareCard("H + H", "Two Coins Undo Each Other", CYAN,
                             "H(|0>) -> |+>  then  H(|+>) -> |0>",
                             "Because quantum waves remember their direction, a second H gate merges a plus wave right back into ket zero!"),
                HardwareCard("PAULI-Z", "Wave Sign Flipper", GREEN,
                             "Leaves |0> alone; flips |1> to -|1>",
                             "Turns a plus wave |+> into a minus wave |-> (180 degrees across the equator) in zero nanoseconds!"),
                HardwareCard("INTERFERENCE", "Steering 100% to |1>", RED,
                             "H -> Z -> H  equals  Pauli-X!",
                             "When the minus wave hits the second H gate, the zero parts cancel out and the one parts add up to 100 percent!"),
            ],
            pipeline=[
                PipelineStage("FIRST H", "Splits into |+>", CYAN),
                PipelineStage("Z IN MIDDLE", "Flips to |->", GREEN),
                PipelineStage("SECOND H", "Zero Cancels Out", CYAN),
                PipelineStage("OUTPUT |1>", "100% Steered!", GREEN),
            ],
            strategy_bullets=[
                "Placement order matters: Z before the first H or after the last H won't steer the wave!",
                "Place Z right BETWEEN the two fixed H gates while the qubit is a 50/50 wave.",
                "Tap STEP [.] to watch the right-hand bar turn red (-1 sign) in the middle!",
            ],
            narration=[
                "Welcome to Level 3: Waves That Cancel and Add. Why is a fifty-fifty qubit any better than just flipping a plastic coin? Because quantum states are waves—they can cancel out wrong answers and add up right ones!",
                "Look at rail zero: two factory Hadamard gates are already locked in place. If you fire a pulse right now, the first H splits ket zero into a plus wave, and the second H merges that plus wave right back into ket zero—missing our goal of ket one.",
                "To steer the wave, we use the Pauli Z gate. Z does nothing to ket zero, but it flips the sign of ket one negative—turning a plus wave into a minus wave on the opposite side of the equator.",
                "Place your Z gate in the middle between the two Hadamard gates. When that flipped minus wave hits the second Hadamard, the zero pieces cancel to nothing while the one pieces add up to one hundred percent!",
                "Try stepping column by column with the period key to see the wave bar turn red in the middle before recombining into ket one!",
            ],
        ),

        # ---------------- LEVEL 4 ----------------
        LabScript(
            num=4,
            slug="spinning_the_equator_compass",
            title="Spinning the Equator Compass",
            subtitle="Adding Wave Angles with T (+45 deg) and Z (+180 deg)",
            act_label="ACT I • BASICS",
            concept_tag="EQUATOR COMPASS • PHASE DIALS",
            num_qubits=1,
            inits=["|0>"],
            fixed_items=[],
            bloch_mode="phase270",
            goal_badge="GOAL: |-i> (270 deg)",
            fail_banner="NEED EQUATOR TILT FIRST, THEN +270 DEG SPIN!",
            fail_color=AMBER,
            cards=[
                HardwareCard("STEP 1: H", "Drop Onto the Equator", CYAN,
                             "Starts compass needle at 0 deg (|+>)",
                             "Phase gates spin around the North-South pole—so if you don't tilt onto the equator first, spinning does nothing!"),
                HardwareCard("MAGIC T", "+45 deg Eighth-Turn", AMBER,
                             "Two T gates = +90 deg quarter-turn",
                             "Each T gate nudges the equator compass angle forward by 45 degrees—essential for universal quantum computing."),
                HardwareCard("PAULI-Z", "+180 deg Half-Turn", GREEN,
                             "45 + 45 + 180 = 270 deg (|-i>)",
                             "Adding two T gates and one Z gate spins the equator needle to 270 degrees, shown in gold as ket minus i!"),
            ],
            pipeline=[
                PipelineStage("H GATE", "0 deg Equator", CYAN),
                PipelineStage("T + T", "+90 deg Turn", AMBER),
                PipelineStage("Z GATE", "+180 deg Turn", GREEN),
                PipelineStage("270 deg |-i>", "Gold Phase!", AMBER),
            ],
            strategy_bullets=[
                "Always place H first so the needle is sitting sideways on the equator at 0 degrees.",
                "After H, two T gates (+45 each) plus one Z gate (+180) total 270 degrees!",
                "Any order of T, T, and Z after H adds up to the exact same 270-degree angle.",
            ],
            narration=[
                "Welcome to Level 4: Spinning the Equator Compass. Picture the middle ring of our 3D Bloch globe like a 360-degree compass dial.",
                "Right now, our qubit needle points straight up at the North Pole. Spinning around the pole while pointing straight up doesn't move the needle at all—you have to tilt it sideways onto the equator first!",
                "Once a Hadamard gate puts the needle on the equator at zero degrees, phase gates spin it smoothly around the circle. Each T gate adds 45 degrees, and a Z gate adds 180 degrees.",
                "Our target state, ket minus i, sits at 270 degrees around the equator. Start with Hadamard first, then combine two 45-degree T gates with one 180-degree Z gate: 45 plus 45 plus 180 lands right on 270 degrees!",
                "Run your pulse and watch the right-hand bar glow gold as the compass needle locks onto 270 degrees!",
            ],
        ),

        # ---------------- LEVEL 5 ----------------
        LabScript(
            num=5,
            slug="fixing_a_wobbly_compass",
            title="Fixing a Wobbly Compass",
            subtitle="Magnetic Drift (T2*) & Spin-Echo Refocusing",
            act_label="ACT I • BASICS",
            concept_tag="CHIP NOISE • SPIN-ECHO SHIELD",
            num_qubits=1,
            inits=["|0>"],
            fixed_items=[(2, 0, 0, "DRIFT", AMBER), (3, 0, 0, "DRIFT", AMBER), (5, 0, 0, "CLAMP", SILVER)],
            bloch_mode="wobble",
            goal_badge="GOAL: |+> STEADY",
            fail_banner="T2* MAGNETIC DRIFT TWISTS |+> OFF COURSE!",
            fail_color=AMBER,
            cards=[
                HardwareCard("T2* DRIFT", "Magnetic Wobble Zone", AMBER,
                             "Twists equator angle +90 deg per square",
                             "Tiny magnetic fluctuations on a real chip twist a sideways qubit's timing angle as it travels."),
                HardwareCard("CLAMPED", "Covered Wire Zone", SILVER,
                             "Qubit glides through; no gates placed here",
                             "Grey squares cover the end of the wire, forcing your qubit to fly across the amber drift zone first!"),
                HardwareCard("SPIN-ECHO", "Wobble Undo Pulse", GREEN,
                             "1 ECH cancels up to 2 T2* DRIFT squares",
                             "Like telling runners to turn around halfway so fast and slow runners finish tied, Spin-Echo unwinds magnetic drift!"),
            ],
            pipeline=[
                PipelineStage("H GATE", "Create |+>", CYAN),
                PipelineStage("T2* DRIFT", "Wobble Zone", AMBER),
                PipelineStage("SPIN-ECHO", "Unwinds Wobble", GREEN),
                PipelineStage("STEADY |+>", "100% Refocused!", GREEN),
            ],
            strategy_bullets=[
                "Grey CLAMPED squares at the end mean you cannot wait until the last column to place H!",
                "Put q[0] into |+> early, and place one Spin-Echo (ECH) anywhere open on the same rail.",
                "A single ECH cancels both amber drift squares so |+> arrives spotless!",
            ],
            narration=[
                "Welcome to Level 5: Fixing a Wobbly Compass. Up to now our wires were spotless, but real quantum chips live inside noisy magnetic environments.",
                "Notice two new features on rail zero: grey clamped squares on the right where you can't place gates, and two amber drift squares in the middle. Because the end is clamped, you must create ket plus early—and flying through two drift squares twists your compass angle 180 degrees off course!",
                "Real hardware engineers fix slow magnetic drift with a clever trick from MRI machines called a Hahn Spin Echo. Imagine runners moving at slightly different speeds: if you tell everyone to flip around halfway, the faster runners now have farther to run back, so everyone crosses the start line together!",
                "On our bench, placing a single Spin-Echo module on the same rail automatically unwinds up to two amber drift squares.",
                "Combine your Hadamard gate with one Spin-Echo module, fire the pulse, and deliver a rock-steady ket plus!",
            ],
        ),

        # ---------------- LEVEL 6 ----------------
        LabScript(
            num=6,
            slug="four_gentle_steps_to_one",
            title="Four Gentle Steps to |1>",
            subtitle="Stepping 45 Degrees at a Time with Ry(+45)",
            act_label="ACT I • BASICS",
            concept_tag="FRACTIONAL ROTATIONS • 4 x 45 = 180 DEG",
            num_qubits=1,
            inits=["|0>"],
            fixed_items=[(2, 0, 0, "DRIFT", AMBER), (3, 0, 0, "DRIFT", AMBER)],
            bloch_mode="climb",
            goal_badge="GOAL: |1> (100%)",
            fail_banner="DRIFT TWISTS YOUR NEEDLE MID-CLIMB WITHOUT ECHO!",
            fail_color=ORANGE,
            cards=[
                HardwareCard("Ry(+45)", "Quarter-Flip Nudge", ORANGE,
                             "Tilts needle +45 deg down toward |1>",
                             "Shorter microwave pulses rotate the needle in gentle 45-degree steps instead of one sudden 180-degree jump."),
                HardwareCard("4 STEPS", "Adding Angles Together", CYAN,
                             "45 + 45 + 45 + 45 = 180 deg (|0> -> |1>)",
                             "Four matching Ry(+45) nudges smoothly walk the qubit from the North Pole all the way to the South Pole!"),
                HardwareCard("MID-DRIFT", "Keep Your Aim Straight", GREEN,
                             "Add ECH so drift doesn't knock Ry sideways",
                             "Halfway down the globe, magnetic drift twists your heading—Spin-Echo keeps all four steps lined up!"),
            ],
            pipeline=[
                PipelineStage("START |0>", "0 deg (Up)", CYAN),
                PipelineStage("Ry STEPS", "4 x +45 deg", ORANGE),
                PipelineStage("SPIN-ECHO", "Cancels Drift", GREEN),
                PipelineStage("GOAL |1>", "180 deg (Down)!", GREEN),
            ],
            strategy_bullets=[
                "You don't have an X gate here—stack all four Ry(+45) gates to reach 180 degrees.",
                "Without Spin-Echo, the two amber drift squares twist your halfway state backward!",
                "Add Spin-Echo on the rail and use STEP [.] to watch the needle step down 45 degrees at a time!",
            ],
            narration=[
                "Welcome to Level 6: Four Gentle Steps to Ket One—the Act One Finale!",
                "In Level 1 we flipped ket zero to ket one with a single 180-degree X gate. This time there's no X gate in your toolkit. Instead, you have four smaller R-y plus-45 gates, plus two amber magnetic drift squares waiting in the middle of the wire.",
                "Each R-y plus-45 pulse tilts the compass needle 45 degrees downward from North toward South. Four steps of 45 degrees add up to a full 180-degree flip—as long as every step pushes in the same direction!",
                "Here's the catch: halfway through those four steps, your needle sits sideways on the equator, right where the amber drift squares twist its direction! Include your Spin-Echo shield so all four 45-degree pushes add up cleanly.",
                "Step through with the period key to watch your needle walk smoothly down the globe into ket one!",
            ],
        ),

        # ---------------- LEVEL 7 ----------------
        LabScript(
            num=7,
            slug="quantum_twins_bell_pair",
            title="Quantum Twins (Bell Pair)",
            subtitle="Linking Two Qubits into Entanglement (|00> + |11>)",
            act_label="ACT II • ENTANGLEMENT",
            concept_tag="BELL ENTANGLEMENT • H + CNOT",
            num_qubits=2,
            inits=["|0>", "|0>"],
            fixed_items=[],
            bloch_mode="entangled",
            goal_badge="TWINS |00> + |11>",
            fail_banner="RAILS ARE SEPARATE — LINK THEM INTO TWINS!",
            fail_color=PURPLE,
            cards=[
                HardwareCard("2 RAILS", "Reading |00> to |11>", CYAN,
                             "Top rail = 1st digit  |  Bottom = 2nd digit",
                             "With two wires, |00> means both OFF, and |11> means both ON."),
                HardwareCard("CNOT (CX)", "2-Click If-Then Bridge", PURPLE,
                             "IF Control (*) is 1 -> flip Target (+)",
                             "Click the Control rail first, then click the Target rail in the same column to bridge them!"),
                HardwareCard("ENTANGLED", "Matching Quantum Twins", GREEN,
                             "H(q0) -> CNOT(q0,q1) = |00> + |11>",
                             "When Control is 50/50 |+>, CNOT links both rails so they ALWAYS land together as 00 or 11!"),
            ],
            pipeline=[
                PipelineStage("START |00>", "Two Quiet Rails", CYAN),
                PipelineStage("H ON q[0]", "|00> + |10>", CYAN),
                PipelineStage("CNOT 0->1", "Flips |10> to |11>", PURPLE),
                PipelineStage("BELL TWINS", "|00> + |11>!", GREEN),
            ],
            strategy_bullets=[
                "Put top rail q[0] into a 50/50 blend with H BEFORE connecting CNOT!",
                "To place CNOT, click q[0] first (Control dot), then click q[1] (Target plus).",
                "Watch both 3D globe needles shrink to the center as a violet entanglement arc lights up!",
            ],
            narration=[
                "Welcome to Act Two, Level 7: Quantum Twins! Now we bring two superconducting rails together to create the most famous phenomenon in physics: quantum entanglement.",
                "Meet the two-qubit C-NOT gate, short for Controlled NOT. You place it with two clicks: first the control rail, then the target rail. Its rule is simple: if the control rail is one, flip the target rail; if the control is zero, do nothing.",
                "Now watch what happens when we feed a fifty-fifty superposition into that if-then rule! First, a Hadamard gate puts top rail zero into fifty percent zero and fifty percent one. Then C-NOT flips bottom rail one only in the branch where top rail zero is one—locking both qubits into fifty percent zero-zero and fifty percent one-one!",
                "Neither qubit has its own separate compass needle anymore—yet the instant you measure them, even miles apart, they always match as identical twins!",
                "Place H on rail zero followed by C-NOT down to rail one, press Space, and watch the glowing violet entanglement arc ignite!",
            ],
        ),

        # ---------------- LEVEL 8 ----------------
        LabScript(
            num=8,
            slug="opposite_twins",
            title="Opposite Twins",
            subtitle="Steering Both Entangled Qubits by Touching Just One",
            act_label="ACT II • ENTANGLEMENT",
            concept_tag="LOCAL STEERING • |01> - |10>",
            num_qubits=2,
            inits=["|0>", "|0>"],
            fixed_items=[(0, 0, 0, "H", CYAN), (1, 0, 1, "CX", PURPLE), (3, 1, 1, "CLAMP", SILVER), (4, 1, 1, "CLAMP", SILVER)],
            bloch_mode="entangled",
            goal_badge="OPPOSITES |01>-|10>",
            fail_banner="BOB'S BOTTOM RAIL IS CLAMPED — STEER FROM q[0]!",
            fail_color=PURPLE,
            cards=[
                HardwareCard("PRE-LINKED", "Starts as |00> + |11>", PURPLE,
                             "Columns t0-t1 already link the twins",
                             "After t1, Bob's bottom rail q[1] is covered in grey clamps—only Alice's top rail q[0] is reachable!"),
                HardwareCard("X ON q[0]", "Swap Matching -> Opposite", RED,
                             "|00> + |11>  becomes  |10> + |01>",
                             "Flipping Alice's bit turns matching twins (00, 11) into opposite-bit twins (01, 10)!"),
                HardwareCard("Z ON q[0]", "Flip the |10> Wave Sign", GREEN,
                             "Turns +|10> negative -> |01> - |10>",
                             "Because Z flips the sign whenever q[0] is 1, the 10 bar turns red (-) while 01 stays cyan (+)!"),
            ],
            pipeline=[
                PipelineStage("TWINS", "|00> + |11>", PURPLE),
                PipelineStage("X ON q[0]", "Opposite Bits", RED),
                PipelineStage("Z ON q[0]", "Opposite Sign", GREEN),
                PipelineStage("|01> - |10>", "Steered Remotely!", GREEN),
            ],
            strategy_bullets=[
                "You never need to touch Bob's clamped bottom rail q[1] at all!",
                "Place X on top rail q[0] to turn matching bits (00, 11) into opposite bits (01, 10).",
                "Add Z on top rail q[0] to flip the 10 bar negative, creating |01> - |10>!",
            ],
            narration=[
                "Welcome to Level 8: Opposite Twins. Once two qubits are entangled, nudging just one partner reshapes the entire pair!",
                "At the left edge of the chip, Hadamard and C-NOT already link rails zero and one into matching twins: zero-zero plus one-one. Right after that, Bob's bottom wire is completely covered in grey clamps—you can only place gates on Alice's top wire!",
                "Our goal is the opposite-twin state: zero-one minus one-zero. Notice two differences from zero-zero plus one-one: the two qubits now hold opposite bits instead of matching bits, and the one-zero branch carries a minus sign.",
                "Both changes can be done on Alice's top rail alone! An X gate on rail zero flips Alice's bit, turning zero-zero plus one-one into one-zero plus zero-one. And a Z gate on rail zero flips the sign whenever rail zero is one!",
                "Place X and Z on the top rail, fire the pulse, and watch the cyan zero-one bar and red one-zero bar lock in!",
            ],
        ),

        # ---------------- LEVEL 9 ----------------
        LabScript(
            num=9,
            slug="packing_2_bits_in_1_qubit",
            title="Packing 2 Bits in 1 Qubit",
            subtitle="Superdense Coding Across Pre-Shared Twins",
            act_label="ACT II • ENTANGLEMENT",
            concept_tag="SUPERDENSE CODING • 2 BITS IN 1 QUBIT",
            num_qubits=2,
            inits=["|0>", "|0>"],
            fixed_items=[(0, 0, 0, "H", CYAN), (1, 0, 1, "CX", PURPLE), (2, 1, 1, "CLAMP", SILVER)],
            bloch_mode="entangled",
            goal_badge="UNPACKED |11>",
            fail_banner="STAMP '11' ON q[0], THEN UNPACK BOTH RAILS!",
            fail_color=CYAN,
            cards=[
                HardwareCard("4 STAMPS", "Alice's 2-Bit Message", AMBER,
                             "00=None | 01=Z | 10=X | 11=X+Z",
                             "While Bob's rail is clamped far away, Alice stamps two bits ('11') onto her single qubit q[0] using X and Z."),
                HardwareCard("MAIL q[0]", "One Qubit Travels", PURPLE,
                             "Only q[0] was touched, yet pair holds '11'",
                             "There are four distinct twin states, so steering between them stores four messages—two full bits!"),
                HardwareCard("UNPACKER", "CNOT + H in Reverse", CYAN,
                             "CNOT(q0->q1) then H(q0) -> |11>",
                             "Running the twin-maker completely backward unlocks both hidden bits onto Bob's detectors!"),
            ],
            pipeline=[
                PipelineStage("SHARED TWINS", "|00> + |11>", PURPLE),
                PipelineStage("ALICE X + Z", "Stamps '11'", AMBER),
                PipelineStage("BOB CNOT", "Unlinks Pair", PURPLE),
                PipelineStage("BOB H(q0)", "Reads |11>!", GREEN),
            ],
            strategy_bullets=[
                "Part 1 (while q[1] is clamped): Alice stamps '11' onto q[0] using X and Z, just like Level 8.",
                "Part 2 (once q[1] opens up): Bob undoes the Bell link in reverse order—CNOT first, then H on q[0]!",
                "Watch the spectrum collapse cleanly onto a single 100% bar at |11>!",
            ],
            narration=[
                "Welcome to Level 9: Packing Two Bits in One Qubit, known as Superdense Coding!",
                "In everyday life, mailing someone a single coin—heads or tails—can only send one bit of news. Yet if Alice and Bob already share entangled quantum twins, mailing just Alice's single qubit can deliver two full bits!",
                "Here's why: in Level 8 you saw that Alice can steer shared twins into four distinct partner states using nothing, Z, X, or both X and Z on her single wire. Four choices equals two bits of information! In the clamped zone, stamp message one-one onto Alice's top wire.",
                "Then, once Alice's qubit arrives at Bob's open zone on the right, Bob unpacks both bits by running the twin-maker in reverse: C-NOT from rail zero to rail one first, followed by Hadamard on rail zero.",
                "Build Alice's encoder and Bob's decoder, press Space, and watch both bits emerge at one hundred percent on one-one!",
            ],
        ),

        # ---------------- LEVEL 10 ----------------
        LabScript(
            num=10,
            slug="quantum_triplets_ghz",
            title="Quantum Triplets (GHZ)",
            subtitle="Linking Three Qubits into All-or-Nothing Harmony",
            act_label="ACT II • ENTANGLEMENT",
            concept_tag="3-QUBIT GHZ • |000> + |111>",
            num_qubits=3,
            inits=["|0>", "|0>", "|0>"],
            fixed_items=[],
            bloch_mode="entangled",
            goal_badge="GHZ |000> + |111>",
            fail_banner="CHAIN TWO CNOTS TO LOCK ALL THREE RAILS!",
            fail_color=PURPLE,
            cards=[
                HardwareCard("GHZ STATE", "All-OFF or All-ON", PURPLE,
                             "50% |000> + 50% |111> (0% mixed!)",
                             "Named after Greenberger, Horne, and Zeilinger—all three qubits lock into one shared wave."),
                HardwareCard("DOMINO CHAIN", "Cascading CNOTs", CYAN,
                             "H(q0) -> CNOT(0->1) -> CNOT(1->2)",
                             "First link q[0] and q[1] into twins, then copy that link down to q[2] like dominoes!"),
                HardwareCard("CHIP WIRING", "Neighbor Bridges", TEAL,
                             "Teal bars connect (0,1) and (1,2)",
                             "Chaining through middle rail q[1] respects the chip's nearest-neighbor wiring naturally."),
            ],
            pipeline=[
                PipelineStage("H ON q[0]", "50/50 Seed", CYAN),
                PipelineStage("CNOT 0->1", "2-Qubit Twins", PURPLE),
                PipelineStage("CNOT 1->2", "3-Qubit Chain", PURPLE),
                PipelineStage("TRIPLETS", "|000> + |111>!", GREEN),
            ],
            strategy_bullets=[
                "Start with H on top rail q[0] to create the 50/50 superposition seed.",
                "Bridge q[0] -> q[1] with your first CNOT, then q[1] -> q[2] with your second CNOT.",
                "Notice all three 3D globes shrink to purple EPR cores while only bars 000 and 111 light up!",
            ],
            narration=[
                "Welcome to Level 10: Quantum Triplets! Having linked two qubits into twins, let's link three rails at once into a famous state called G-H-Z.",
                "In a three-qubit G-H-Z state, there is a fifty percent chance all three rails read zero-zero-zero, and a fifty percent chance all three read one-one-one—with zero chance of mixed outcomes like zero-one-zero!",
                "Building triplets works just like tipping dominoes down the chip. First, spin top rail zero into a fifty-fifty blend with Hadamard. Second, link rail zero down to middle rail one with C-NOT. Third, link middle rail one down to bottom rail two with a second C-NOT!",
                "Notice on the left edge that teal coupler bridges connect neighbors zero-to-one and one-to-two, so chaining through the middle rail fits real chip wiring seamlessly.",
                "Fire your pulse and watch violet entanglement arcs connect the entire three-rail register!",
            ],
        ),

        # ---------------- LEVEL 11 ----------------
        LabScript(
            num=11,
            slug="quantum_teleportation",
            title="Quantum Teleportation",
            subtitle="Beaming an Unknown State |psi> Across a Dead Zone",
            act_label="ACT II • ENTANGLEMENT",
            concept_tag="MID-CIRCUIT READOUT • CLASSICAL FEEDFORWARD",
            num_qubits=3,
            inits=["|psi>", "|0>", "|0>"],
            fixed_items=[(4, 0, 0, "CLAMP", SILVER), (4, 1, 1, "CLAMP", SILVER), (5, 0, 0, "CLAMP", SILVER), (5, 1, 1, "CLAMP", SILVER)],
            bloch_mode="equator",
            goal_badge="TELEPORT q0 -> q2",
            fail_banner="q[0] & q[1] ARE BLOCKED — BEAM |psi> TO q[2]!",
            fail_color=AMBER,
            cards=[
                HardwareCard("STEP 1: TWINS", "Bridge q[1] & q[2] First", PURPLE,
                             "H(q1) -> CNOT(q1 -> q2)",
                             "Create an entangled twin pair shared between middle helper q[1] and Bob's bottom rail q[2]."),
                HardwareCard("STEP 2: MCM", "Unpack & Check q[0], q[1]", AMBER,
                             "CNOT(q0->q1) -> H(q0) -> MCM on both",
                             "Mid-Readout (MCM) checks q[0] and q[1] mid-flight, saving two normal 0/1 bits into classical wires."),
                HardwareCard("STEP 3: FIX", "Feedforward c->X & c->Z", GREEN,
                             "c->X (q1->q2)  and  c->Z (q0->q2)",
                             "Classical wires jump right across the clamped dead zone to apply the exact X and Z fix on Bob's q[2]!"),
            ],
            pipeline=[
                PipelineStage("TWINS 1-2", "Entangle Bridge", PURPLE),
                PipelineStage("UNPACK 0-1", "CNOT + H", CYAN),
                PipelineStage("MID-CHECK", "MCM q[0] & q[1]", AMBER),
                PipelineStage("WIRE FIXES", "|psi> on q[2]!", GREEN),
            ],
            strategy_bullets=[
                "Never measure q[2]—only put Mid-Readout (MCM) on top rails q[0] and q[1]!",
                "Connect Feedforward X from q[1] down to q[2], and Feedforward Z from q[0] down to q[2].",
                "Our verifier tests 4 different mystery states automatically to prove your teleporter works for ANY |psi>!",
            ],
            narration=[
                "Welcome to Level 11: Quantum Teleportation—one of the crown jewels of quantum information science!",
                "Top rail zero holds a fragile mystery state, ket psi, that needs to reach bottom rail two. You can't copy ket psi—quantum physics forbids cloning—and the right half of rails zero and one is completely blocked off!",
                "Instead, we beam ket psi across in three clear stages. First, link middle rail one and bottom rail two into entangled twins using H and C-NOT. Second, mix ket psi on rail zero with rail one using C-NOT and H, then check both top rails mid-flight with Mid-Readout.",
                "Measuring those two rails produces four possible two-bit outcomes—and fast classical wires carry those two bits across the blocked zone! Wire Feedforward X from rail one to rail two, and Feedforward Z from rail zero to rail two, unscrambling ket psi with 100 percent accuracy.",
                "Press Space and watch ket psi materialize intact on bottom rail two!",
            ],
        ),

        # ---------------- LEVEL 12 ----------------
        LabScript(
            num=12,
            slug="beating_classical_odds_chsh",
            title="Beating Classical Odds (Bell Game)",
            subtitle="Winning 85.4% Where Normal Strategies Cap at 75%",
            act_label="ACT II • ENTANGLEMENT",
            concept_tag="BELL'S THEOREM • CHSH WIN RATE 85.4%",
            num_qubits=2,
            inits=["|0>", "|0>"],
            fixed_items=[],
            bloch_mode="entangled",
            goal_badge="WIN RATE >= 84%",
            fail_banner="PLAIN TWINS TIE 75% — ADD A 45 DEG TILT!",
            fail_color=RED,
            cards=[
                HardwareCard("75% LIMIT", "Best Normal Strategy", RED,
                             "Any pre-agreed list wins at most 3 of 4 (75%)",
                             "Without quantum entanglement, math proves separated players can never beat a 75 percent win rate."),
                HardwareCard("BELL TWINS", "Share |00> + |11> First", PURPLE,
                             "H(q0) -> CNOT(q0 -> q1)",
                             "Entangling Alice and Bob's rails links their outcomes—still 75% until Bob tilts his angle!"),
                HardwareCard("45 deg TILT", "Rotate Ry(+45) on q[1]", ORANGE,
                             "Boosts win rate to 85.4% (S = 2.828)!",
                             "Tilting Bob's qubit halfway between up-down and sideways unlocks the maximum quantum advantage!"),
            ],
            pipeline=[
                PipelineStage("H ON q[0]", "50/50 Seed", CYAN),
                PipelineStage("CNOT 0->1", "Linked Twins", PURPLE),
                PipelineStage("Ry(+45) q[1]", "45 deg Angle Tilt", ORANGE),
                PipelineStage("85.4% WIN!", "Beats 75% Cap!", GREEN),
            ],
            strategy_bullets=[
                "First link q[0] and q[1] into Bell twins (H on q[0], then CNOT from q[0] to q[1]).",
                "Try running just the twins first—you'll see the meter hit exactly 75.0%!",
                "Add Ry(+45) (or Ry(-45)) on q[1] after CNOT to vault past the red 75% line to 85.4%!",
            ],
            narration=[
                "Welcome to Level 12: Beating Classical Odds—the Act Two Finale, celebrating the Nobel Prize-winning Bell inequality experiments!",
                "Imagine Alice and Bob are locked in separate rooms playing a four-question coordination game. Even if they memorize a giant cheat sheet beforehand, ordinary logic proves they can win at most three out of four rounds—seventy-five percent.",
                "Can quantum entanglement break through that 75 percent ceiling? Yes—with one crucial twist! If Alice and Bob simply share a plain Bell pair without tilting their measurement angle, they still tie 75 percent.",
                "To unlock the quantum edge, first link rails zero and one into Bell twins with H and C-NOT, and then tilt Bob's rail one by 45 degrees using an R-y gate. That halfway angle lets quantum wave correlations surge all the way to 85.4 percent!",
                "Run your circuit and watch the bottom-right CHSH meter smash right past the red classical limit!",
            ],
        ),

        # ---------------- LEVEL 13 ----------------
        LabScript(
            num=13,
            slug="one_look_mystery_box_deutsch",
            title="One-Look Mystery Box (Deutsch)",
            subtitle="Testing Two Inputs at Once with Wave Bounce-Back",
            act_label="ACT III • ALGORITHMS",
            concept_tag="PHASE KICKBACK • DEUTSCH'S ALGORITHM",
            num_qubits=2,
            inits=["|0>", "|1>"],
            fixed_items=[(2, 0, 1, "ORACLE U_f", PURPLE)],
            bloch_mode="equator",
            goal_badge="q[0] READS |1>",
            fail_banner="NORMAL CHECKING TAKES 2 RUNS — SOLVE IN 1!",
            fail_color=PURPLE,
            cards=[
                HardwareCard("MYSTERY U_f", "Sealed Rule Box", PURPLE,
                             "Same outputs (constant) vs Different (balanced)",
                             "Classically you must test 0 and 1 separately—two runs. Quantum waves compare both in ONE pass!"),
                HardwareCard("HELPER |1>", "Create |-> on Bottom Rail", RED,
                             "q[1] starts in |1> -> H turns it into |->",
                             "When an oracle flips a helper rail sitting in the minus wave |->, a '-' sign bounces UP onto q[0]!"),
                HardwareCard("3 H GATES", "Split -> Bounce -> Read", CYAN,
                             "H on both before box; H on q[0] after",
                             "The final H on top rail q[0] turns that bounced minus sign into a 100% readout of |1>!"),
            ],
            pipeline=[
                PipelineStage("H ON BOTH", "Top |+>, Bot |->", CYAN),
                PipelineStage("ORACLE U_f", "Sign Bounces Up", PURPLE),
                PipelineStage("H ON q[0]", "Interference!", CYAN),
                PipelineStage("q[0] = |1>", "Solved in 1 Look!", GREEN),
            ],
            strategy_bullets=[
                "Notice bottom helper rail q[1] already starts in |1>!",
                "Put H on BOTH rails before the purple box so q[0] is |+> and q[1] becomes |->.",
                "Put your 3rd H gate on top rail q[0] AFTER the box to read out the answer in 1 shot!",
            ],
            narration=[
                "Welcome to Act Three, Level 13: One-Look Mystery Box—your first true quantum algorithm, invented by David Deutsch!",
                "In the middle of the chip sits a sealed purple mystery box. On a normal computer, checking whether the box gives matching answers or opposite answers for zero and one requires opening it twice. We're going to find out in a single pass!",
                "The secret weapon is called phase kickback, or wave bounce-back. Notice that bottom helper rail one starts in ket one. When you place Hadamard on both rails before the box, top rail zero becomes a plus wave and bottom rail one becomes a minus wave!",
                "As both waves pass through the box together, that bottom minus wave bounces the box's secret difference straight onto top rail zero's wave sign. One final Hadamard on top rail zero turns that sign into a guaranteed ket one!",
                "Place your three Hadamard gates around the mystery box and witness quantum parallelism in action!",
            ],
        ),

        # ---------------- LEVEL 14 ----------------
        LabScript(
            num=14,
            slug="instant_3_digit_combination",
            title="Instant 3-Digit Combination",
            subtitle="Revealing a Secret Bit Code in One Pulse (Bernstein-Vazirani)",
            act_label="ACT III • ALGORITHMS",
            concept_tag="PARALLEL KICKBACK • SECRET CODE 101",
            num_qubits=4,
            inits=["|0>", "|0>", "|0>", "|1>"],
            fixed_items=[(2, 0, 3, "BV ORACLE", PURPLE)],
            bloch_mode="equator",
            goal_badge="CODE |101> (100%)",
            fail_banner="REVEAL ALL 3 SECRET DIGITS IN A SINGLE RUN!",
            fail_color=PURPLE,
            cards=[
                HardwareCard("SECRET LOCK", "Hidden 3-Bit Combination", PURPLE,
                             "Wired inside BV ORACLE across q[0..2]",
                             "Testing one wire at a time on a classical computer takes 3 tries (or 1,000 tries for 1,000 bits!)."),
                HardwareCard("HELPER q[3]", "Bottom Rail Starts in |1>", RED,
                             "Put H on q[3] -> creates |-> bounce pad",
                             "Every secret '1' wire inside the box bounces a minus sign onto its matching top rail simultaneously!"),
                HardwareCard("H WALLS", "All 4 Before, Top 3 After", CYAN,
                             "Turns bounced '-' signs into 1s!",
                             "After the second wall of H gates on q[0..2], every secret 1 lights up as |1> and every 0 stays |0>!"),
            ],
            pipeline=[
                PipelineStage("H ON ALL 4", "3x |+> and 1x |->", CYAN),
                PipelineStage("BV ORACLE", "Bounces Secret 1s", PURPLE),
                PipelineStage("H ON q[0..2]", "Unlocks Digits", CYAN),
                PipelineStage("CODE |101>", "All 3 in 1 Shot!", GREEN),
            ],
            strategy_bullets=[
                "Scale up your Level 13 trick from 1 top rail to 3 top rails (q[0], q[1], q[2])!",
                "Before the purple box: place H on ALL FOUR rails (including bottom helper q[3]).",
                "After the box: place H on the TOP THREE rails (q[0..2]) to read the entire combination at once!",
            ],
            narration=[
                "Welcome to Level 14: Instant Three-Digit Combination, featuring the Bernstein-Vazirani algorithm!",
                "Inside the tall purple box is a hidden three-digit binary lock code. A normal computer testing one switch at a time needs three separate runs—and for a million-digit lock, it would need a million runs!",
                "Quantum wave bounce-back cracks the entire combination in a single run, no matter how wide! Bottom rail three starts in ket one, acting as our minus-wave bounce pad just like Level 13, while top rails zero, one, and two test every digit at once.",
                "Place a wall of Hadamard gates across all four rails before the box. Every wire carrying a secret one bounces a minus sign onto its top rail simultaneously—and placing Hadamards on the top three rails afterward turns those minus signs straight into ones!",
                "Fire a single pulse and watch the secret code one-zero-one pop out on the very first try!",
            ],
        ),

        # ---------------- LEVEL 15 ----------------
        LabScript(
            num=15,
            slug="needle_in_a_haystack_grover_1",
            title="Needle in a Haystack I (Grover)",
            subtitle="Finding 1 Winner Out of 4 with a Wave Magnifier",
            act_label="ACT III • ALGORITHMS",
            concept_tag="GROVER SEARCH • WAVE MAGNIFIER",
            num_qubits=2,
            inits=["|0>", "|0>"],
            fixed_items=[(0, 0, 0, "H", CYAN), (0, 1, 1, "H", CYAN), (1, 0, 1, "GROVER U_w", PURPLE)],
            bloch_mode="equator",
            goal_badge="WINNER |10> (100%)",
            fail_banner="TAGGED BAR IS STILL 25% — MAGNIFY IT TO 100%!",
            fail_color=PURPLE,
            cards=[
                HardwareCard("GROVER U_w", "Quiet Upside-Down Tag", PURPLE,
                             "Flips winner's wave sign (-) at 25% height",
                             "After the box tags the secret winner negative, all 4 bars STILL have 25% height if measured early!"),
                HardwareCard("MAGNIFIER", "Flip Around the Average", CYAN,
                             "H -> X -> CZ -> X -> H on both rails",
                             "Reflects every wave height across their average—making the upside-down winner tower to 100%!"),
                HardwareCard("CZ CENTER", "Shared Sign-Flip Core", GREEN,
                             "Controlled-Z links q[0] and q[1] in middle",
                             "Sandwiched inside H and X walls, CZ flips the average so the 3 wrong bars cancel right down to zero!"),
            ],
            pipeline=[
                PipelineStage("GROVER TAG", "Winner Flipped (-)", PURPLE),
                PipelineStage("H -> X", "Shift to Zero", CYAN),
                PipelineStage("CZ LINK", "Core Sign Flip", GREEN),
                PipelineStage("X -> H", "100% Winner!", GREEN),
            ],
            strategy_bullets=[
                "Look at the spectrum before building: one bar at |10> is red (-), yet still only 25% tall!",
                "Build the symmetric 5-layer sandwich across BOTH rails: H -> X -> CZ -> X -> H.",
                "Step through with [.] to watch the 3 wrong bars shrink to 0% as the winner shoots to 100%!",
            ],
            narration=[
                "Welcome to Level 15: Needle in a Haystack Part One—Lov Grover's famous quantum search algorithm!",
                "Imagine four closed boxes where only one hides a prize. Opening boxes at random takes two or three tries on average. On our chip, factory Hadamards check all four boxes at 25 percent each, and the Grover box quietly tags the secret winner by flipping its wave upside down.",
                "Wait—flipping a wave upside down doesn't change its height squared! Right after the box, all four bars are still 25 percent tall, with one glowing red. To make that tagged bar tower above the rest, we build Grover's Wave Magnifier!",
                "The Wave Magnifier is a symmetric five-layer sandwich across both rails: Hadamards on both, X gates on both, a Controlled-Z gate linking both in the middle, then X on both and Hadamards on both. Together, they reflect every wave across the group average!",
                "Build the five-layer magnifier, press Space, and watch the hidden winner surge to a full one hundred percent!",
            ],
        ),

        # ---------------- LEVEL 16 ----------------
        LabScript(
            num=16,
            slug="needle_in_a_haystack_grover_2",
            title="Needle in a Haystack II (8 Boxes)",
            subtitle="Two-Round Grover Boost on 3 Qubits (94.5% Peak)",
            act_label="ACT III • ALGORITHMS",
            concept_tag="3-QUBIT GROVER • TOFFOLI MAGNIFIER",
            num_qubits=3,
            inits=["|0>", "|0>", "|0>"],
            fixed_items=[(0, 0, 2, "ROUND 1 (78%)", CYAN), (3, 0, 2, "GROVER U_w", PURPLE)],
            bloch_mode="pole1",
            goal_badge="WINNER |101> (92%+)",
            fail_banner="1 ROUND REACHES 78% — ADD ROUND 2 FOR 94.5%!",
            fail_color=PURPLE,
            cards=[
                HardwareCard("WHY 2 ROUNDS?", "Bigger Haystack, Smooth Climb", CYAN,
                             "8 boxes: Start 12.5% -> Rd 1: 78% -> Rd 2: 94.5%",
                             "For N items, Grover needs roughly sqrt(N) rounds—so a million boxes takes ~1,000 steps instead of a million!"),
                HardwareCard("TOFFOLI CCX", "3-Click And-Flip Gate", PURPLE,
                             "Clicks: Control 1 -> Control 2 -> Target",
                             "Flips the 3rd rail ONLY when both control rails are 1."),
                HardwareCard("3-RAIL SIGN", "H(q2) -> CCX -> H(q2)", GREEN,
                             "Turns Toffoli into a 3-rail CZ sign flip!",
                             "Look at Round 1 already on the board—copy that exact 7-column Wave Magnifier after the second box!"),
            ],
            pipeline=[
                PipelineStage("ROUND 1", "Reaches 78.1%", CYAN),
                PipelineStage("2ND TAG U_w", "Marks |101> Again", PURPLE),
                PipelineStage("H-X-CCZ-X-H", "Round 2 Magnifier", PURPLE),
                PipelineStage("94.5% PEAK!", "|101> Towers!", GREEN),
            ],
            strategy_bullets=[
                "Round 1 is already built on the left side of the chip—use it as your visual blueprint!",
                "In the middle of your Round 2 sandwich, wrap Toffoli's target rail q[2] with H before and H after.",
                "Finish with X on all 3 rails and H on all 3 rails to push |101> to 94.5%!",
            ],
            narration=[
                "Welcome to Level 16: Needle in a Haystack Part Two! Now our haystack doubles to eight boxes across three qubits.",
                "With eight boxes, every answer starts at just 12.5 percent. Round One of Grover's search is already wired onto the left half of your chip—boosting the hidden needle up to 78 percent, just shy of our 92 percent target! A second Grover box then tags the needle again.",
                "Notice how Grover's speedup scales: for N boxes, you only need roughly the square root of N rounds—meaning a million-item database takes about a thousand quantum steps instead of half a million!",
                "To complete Round Two, copy the exact seven-column Wave Magnifier pattern shown in Round One: Hadamards on all three rails, X on all three, a Toffoli gate whose bottom target rail is wrapped in Hadamards to act as a three-rail sign flip, then X on all three and Hadamards on all three.",
                "Fire your pulse and watch box one-zero-one tower above the spectrum at 94.5 percent!",
            ],
        ),

        # ---------------- LEVEL 17 ----------------
        LabScript(
            num=17,
            slug="the_rainbow_prism_qft",
            title="The Rainbow Prism (QFT)",
            subtitle="Spreading a Number into an 8-Color Wave Spiral",
            act_label="ACT III • ALGORITHMS",
            concept_tag="QUANTUM FOURIER TRANSFORM • RAINBOW SPIRAL",
            num_qubits=3,
            inits=["|0>", "|0>", "|1>"],
            fixed_items=[],
            bloch_mode="rainbow",
            goal_badge="8-BAR RAINBOW",
            fail_banner="SPREAD |001> INTO AN 8-ANGLE RAINBOW SPIRAL!",
            fail_color=CYAN,
            cards=[
                HardwareCard("PRISM IDEA", "Number -> Wave Rhythm", CYAN,
                             "Turns |001> into 8 equal bars winding 45 deg/step",
                             "Just like a glass prism splits white light into rainbow colors, QFT turns numbers into wave frequencies!"),
                HardwareCard("CS & CT", "+90 deg & +45 deg Twists", GREEN,
                             "CS = +90 deg  |  CT = +45 deg (if both 1)",
                             "Controlled phase dials nudge a rail's compass angle by finer fractions depending on lower rails."),
                HardwareCard("END SWAP", "Trade Outer Rails q[0]<->q[2]", TEAL,
                             "SWAP(q0, q2) puts wave order right-side up",
                             "Work top-to-bottom (q0, then q1, then q2), and finish with one SWAP between q[0] and q[2]!"),
            ],
            pipeline=[
                PipelineStage("TOP q[0]", "H -> CS -> CT", CYAN),
                PipelineStage("MID q[1]", "H -> CS", GREEN),
                PipelineStage("BOT q[2]", "H Gate", AMBER),
                PipelineStage("SWAP 0<->2", "8-Color Rainbow!", PURPLE),
            ],
            strategy_bullets=[
                "Build top rail q[0] first: H(q0), then CS from q[1]->q[0], then CT from q[2]->q[0].",
                "Next do middle rail q[1]: H(q1) then CS from q[2]->q[1]; then bottom rail q[2]: just H(q2)!",
                "Finish with SWAP(q[0], q[2]) and watch all 8 bars light up in a smooth rainbow!",
            ],
            narration=[
                "Welcome to Level 17: The Rainbow Prism—building the Three-Qubit Quantum Fourier Transform, or Q-F-T!",
                "Just like a glass prism spreads a single beam of light into a rainbow of frequencies, the Quantum Fourier Transform turns a single binary number—here ket zero-zero-one—into a smooth, eight-bar rainbow wave spiral where each bar advances by 45 degrees.",
                "Building a three-rail Q-F-T follows a clean staircase from top to bottom. On top rail zero, place Hadamard, then a 90-degree C-S turn from rail one, and a 45-degree C-T turn from rail two. On middle rail one, place Hadamard and a 90-degree C-S turn from rail two. On bottom rail two, place Hadamard.",
                "Finally, because the staircase reverses bit order from top to bottom, trade outer rails zero and two with a single SWAP gate!",
                "Press Space and enjoy the eight-color phase rainbow across your spectrum analyzer!",
            ],
        ),

        # ---------------- LEVEL 18 ----------------
        LabScript(
            num=18,
            slug="cracking_repeating_patterns_shor",
            title="Cracking Repeating Patterns (Shor)",
            subtitle="Unscrambling Hidden Rhythms with Reverse QFT+",
            act_label="ACT III • ALGORITHMS",
            concept_tag="SHOR'S CORE • REVERSE QFT+ PRISM",
            num_qubits=4,
            inits=["|0>", "|0>", "|0>", "|1>"],
            fixed_items=[(0, 0, 2, "H x3", CYAN), (1, 0, 3, "SHOR U_mod", TEAL)],
            bloch_mode="rainbow",
            goal_badge="PATTERN |011> (100%)",
            fail_banner="WAVE RHYTHM IS SPREAD OUT — FOCUS IT WITH QFT+!",
            fail_color=TEAL,
            cards=[
                HardwareCard("SHOR'S SECRET", "Factoring = Finding Rhythm", TEAL,
                             "Repeating wave rhythm reveals giant factors!",
                             "Shor's code-breaking algorithm stamps a number's repeating rhythm onto quantum waves—here pattern 3/8 (011)."),
                HardwareCard("MINUS DIALS", "CS+ (-90) & CT+ (-45)", AMBER,
                             "Unwinds the clockwise twists from Level 17",
                             "Plus-sign labels CS+ and CT+ spin the opposite way (-90 and -45 degrees) to undo forward QFT!"),
                HardwareCard("REVERSE ORDER", "Run Level 17 Backward!", CYAN,
                             "Start with SWAP(0,2) -> work q[2] up to q[0]",
                             "Running the prism backward focuses all 8 scattered bars into ONE razor-sharp peak at |011>!"),
            ],
            pipeline=[
                PipelineStage("SHOR U_mod", "Stamps 3/8 Wave", TEAL),
                PipelineStage("SWAP 0<->2", "Flip Outer Rails", TEAL),
                PipelineStage("q[2] -> q[1]", "H & CS+ (-90)", AMBER),
                PipelineStage("TOP q[0]", "100% Peak |011>!", GREEN),
            ],
            strategy_bullets=[
                "Only operate on the top 3 counting rails q[0..2]—leave bottom work rail q[3] alone!",
                "Do Level 17 completely backward: start with SWAP(q0, q2), then H(q2), then CS+(q2,q1) -> H(q1).",
                "Finish on q[0] with CT+(q2,q0) -> CS+(q1,q0) -> H(q0) to focus 100% onto |011>!",
            ],
            narration=[
                "Welcome to Level 18: Cracking Repeating Patterns—the quantum engine at the heart of Shor's famous code-breaking algorithm, and our Act Three Finale!",
                "How can a quantum computer factor giant encryption numbers? Number theory turns factoring into spotting how fast a sequence repeats! On the left, Shor's pattern box has already stamped a hidden three-eighths rhythm across our top three counting rails—leaving all eight bars flat.",
                "To read out that hidden rhythm, we shine the scattered wave backward through our Level 17 prism—an Inverse Quantum Fourier Transform using minus-angle C-S-plus and C-T-plus gates!",
                "Run every step of Level 17 in exact reverse order on rails zero through two: start with SWAP between rails zero and two, apply Hadamard on rail two, unwind rail one with C-S-plus and Hadamard, and unwind rail zero with C-T-plus, C-S-plus, and Hadamard.",
                "Press Space and watch all eight scattered waves focus like a laser onto binary zero-one-one—three eighths!",
            ],
        ),

        # ---------------- LEVEL 19 ----------------
        LabScript(
            num=19,
            slug="railroad_switching_swap_routing",
            title="Railroad Switching (SWAP Routing)",
            subtitle="Connecting Distant Rails Across Missing Chip Couplers",
            act_label="ACT IV • REAL HARDWARE",
            concept_tag="CHIP TOPOLOGY • SWAP SHUTTLE",
            num_qubits=3,
            inits=["|0>", "|0>", "|0>"],
            fixed_items=[],
            broken_couplers=[2],
            bloch_mode="entangled",
            goal_badge="OUTER |000>+|101>",
            fail_banner="NO DIRECT WIRE BETWEEN q[0] AND q[2]!",
            fail_color=TEAL,
            cards=[
                HardwareCard("REAL WIRING", "Neighbors Only!", RED,
                             "q[0]-q[1] wired  |  q[1]-q[2] wired  |  NO q[0]-q[2]!",
                             "On real superconducting chips, physical wires only bridge side-by-side neighbors—distant CNOTs are blocked!"),
                HardwareCard("SWAP SWITCH", "Railroad Track Switcher", TEAL,
                             "Trades the quantum states of 2 neighbor rails",
                             "Hops q[0]'s state onto middle rail q[1] so it sits right next to q[2]!"),
                HardwareCard("SWAP BACK", "Leave Middle Rail Clean", GREEN,
                             "H(0) -> SWAP(0,1) -> CNOT(1,2) -> SWAP(0,1)",
                             "After linking with q[2], a second SWAP puts the qubit back on q[0] and returns q[1] cleanly to 0!"),
            ],
            pipeline=[
                PipelineStage("H ON q[0]", "50/50 Seed", CYAN),
                PipelineStage("SWAP 0<->1", "Hop to Middle", TEAL),
                PipelineStage("CNOT 1->2", "Link Neighbor q[2]", PURPLE),
                PipelineStage("SWAP 0<->1", "Outer Twins |101>!", GREEN),
            ],
            strategy_bullets=[
                "Try clicking CNOT from q[0] to q[2]—the chip refuses because they don't share a coupler!",
                "Put q[0] into |+> with H, then SWAP(q[0], q[1]) to hop onto the middle rail.",
                "Link q[1] -> q[2] with CNOT, then SWAP(q[0], q[1]) back so middle rail q[1] returns to 0!",
            ],
            narration=[
                "Welcome to Act Four, Level 19: Railroad Switching! Now we step onto real superconducting processor hardware, where chip layout rules everything.",
                "Our goal is to link outer rails zero and two into twins while leaving middle rail one cleanly at zero. Try placing a C-NOT straight from rail zero to rail two—it's blocked! Real chips only wire couplers between side-by-side neighbors.",
                "Quantum compilers solve missing wires just like railroad track switches, using SWAP gates. A SWAP gate trades the quantum states of two neighboring rails without measuring them.",
                "First, spin rail zero into ket plus with Hadamard. Second, SWAP rail zero with middle rail one so your state sits right next to rail two. Third, link rail one down to rail two with C-NOT—and finally SWAP rails zero and one back so the middle rail returns to zero!",
                "Fire your pulse and watch the violet entanglement arc span all the way from rail zero to rail two!",
            ],
        ),

        # ---------------- LEVEL 20 ----------------
        LabScript(
            num=20,
            slug="building_cnot_from_scratch",
            title="Building CNOT from Scratch",
            subtitle="Moving |psi> Using Only Native CZ and H Gates",
            act_label="ACT IV • REAL HARDWARE",
            concept_tag="NATIVE COMPILATION • H + CZ + H = CNOT",
            num_qubits=2,
            inits=["|psi>", "|0>"],
            fixed_items=[],
            bloch_mode="equator",
            goal_badge="MOVE |psi> -> q[1]",
            fail_banner="NO CNOT OR SWAP IN TOOLKIT — BUILD FROM CZ + H!",
            fail_color=GREEN,
            cards=[
                HardwareCard("NATIVE GATES", "What Chips Actually Have", GREEN,
                             "Only symmetric CZ and 1-qubit H available!",
                             "Many real transmon and neutral-atom processors build every circuit out of native CZ and single-qubit gates."),
                HardwareCard("RECIPE", "Homemade CNOT = H-CZ-H", CYAN,
                             "Wrap the TARGET rail in H -> CZ -> H!",
                             "Remember Level 3 (H-Z-H = X)! Wrapping one rail of a Controlled-Z in Hadamards turns it into a directed CNOT!"),
                HardwareCard("2 STEPS", "Move |psi> Cleanly to q[1]", PURPLE,
                             "CNOT(0 -> 1)  followed by  CNOT(1 -> 0)",
                             "Since q[1] starts at |0>, copying into q[1] and then uncomputing q[0] moves any mystery state |psi> cleanly!"),
            ],
            pipeline=[
                PipelineStage("H-CZ-H (q1)", "CNOT q[0]->q[1]", CYAN),
                PipelineStage("SHARED PAIR", "|psi> Spread", GREEN),
                PipelineStage("H-CZ-H (q0)", "CNOT q[1]->q[0]", CYAN),
                PipelineStage("MOVED!", "|psi> on q[1]!", GREEN),
            ],
            strategy_bullets=[
                "To point a homemade CNOT at q[1], wrap q[1] in Hadamards: H(q1) -> CZ -> H(q1).",
                "To point the second CNOT back at q[0], wrap q[0] in Hadamards: H(q0) -> CZ -> H(q0).",
                "Put the middle H(q1) and H(q0) in the SAME column to hit the optimal 5-column depth!",
            ],
            narration=[
                "Welcome to Level 20: Building C-NOT from Scratch! Many real quantum processors don't come with a built-in C-NOT or SWAP button—their native entangler is Controlled-Z.",
                "We need to move a mystery state ket psi from top rail zero down to bottom rail one, which starts at ket zero, using only C-Z and Hadamard gates.",
                "Remember the wave magic from Level 3: wrapping a Z sign-flip inside two Hadamards turned it into an X bit-flip! The exact same recipe works on two rails: wrapping whichever rail you want as the target inside Hadamard, C-Z, Hadamard creates a homemade C-NOT pointing at that rail!",
                "Since rail one starts in ket zero, two C-NOTs move ket psi cleanly: first build a homemade C-NOT targeting rail one, and then build a second homemade C-NOT targeting rail zero to clear the top rail!",
                "Stack both middle Hadamards in the same column for maximum efficiency and press Space!",
            ],
        ),

        # ---------------- LEVEL 21 ----------------
        LabScript(
            num=21,
            slug="taming_chip_gremlins",
            title="Taming Chip Gremlins",
            subtitle="Pulse Smoothing (DRAG) & Neighbor Crosstalk Shields (ISOL)",
            act_label="ACT IV • REAL HARDWARE",
            concept_tag="PULSE CALIBRATION • DRAG & ZZ ISOLATION",
            num_qubits=2,
            inits=["|0>", "|0>"],
            fixed_items=[(1, 0, 0, "ANHARM", ORANGE), (2, 0, 0, "ANHARM", ORANGE), (4, 0, 0, "ZZ X-TALK", PURPLE)],
            bloch_mode="wobble",
            goal_badge="SHIELDED |00>-|11>",
            fail_banner="CHIP GREMLINS SPOIL YOUR PAIR WITHOUT SHIELDS!",
            fail_color=ORANGE,
            cards=[
                HardwareCard("ANHARM", "Energy Spill Hazard", ORANGE,
                             "Fast gates leak energy without DRAG (DRG)",
                             "Superconducting qubits have a hidden 3rd rung |2> close by—DRAG pulse shaping keeps energy safely inside 0 and 1!"),
                HardwareCard("ZZ X-TALK", "Neighbor Bump Hazard", PURPLE,
                             "Twists |11> angle without ISOL (ISO) shield",
                             "Side-by-side rails can accidentally nudge each other's wave angles unless a tunable coupler isolator is armed!"),
                HardwareCard("|00> - |11>", "Minus-Sign Bell Twins", RED,
                             "Shield first -> then H, Z, and CNOT!",
                             "Once DRG and ISO are armed upstream, H + Z + CNOT delivers clean minus-sign twins at 100%!"),
            ],
            pipeline=[
                PipelineStage("DRG + ISO", "Arm Both Shields", GREEN),
                PipelineStage("H + Z", "Create |-> on q[0]", CYAN),
                PipelineStage("CNOT 0->1", "Link Twins", PURPLE),
                PipelineStage("|00> - |11>", "100% Protected!", GREEN),
            ],
            strategy_bullets=[
                "Try building H -> Z -> CNOT without shields first to see how chip noise ruins the score!",
                "Place DRAG (DRG) and ZZ Isolator (ISO) at the left edge BEFORE the orange and purple hazards.",
                "Then build H -> Z -> CNOT to sail right through both hazard zones unharmed!",
            ],
            narration=[
                "Welcome to Level 21: Taming Chip Gremlins! Let's peek under the hood at how hardware physicists calibrate real superconducting qubits.",
                "Our goal is the minus-sign twin state, zero-zero minus one-one, across a noisy hardware corridor. Two real-world gremlins block your path: orange anharmonicity squares that spill energy outside zero and one, and purple Z-Z crosstalk squares where neighboring rails bump each other's wave angles!",
                "Physicists defeat both gremlins with calibrated control pulses. First, a DRAG smoother trims the microwave pulse shape so zero energy spills out of the qubit. Second, an Isolator pulse tunes the bridge between rails to zero out neighbor crosstalk.",
                "Arm both DRAG and Isolator at the very start of rail zero—upstream of the hazard zones—and then build your minus-sign twins with Hadamard, Z, and C-NOT!",
                "Fire your pulse and watch coherence hold at one hundred percent all the way across the chip!",
            ],
        ),

        # ---------------- LEVEL 22 ----------------
        LabScript(
            num=22,
            slug="comparing_without_peeking_swap_test",
            title="Comparing Without Peeking (SWAP Test)",
            subtitle="Quantum Fingerprinting with the Fredkin (CSWAP) Gate",
            act_label="ACT IV • REAL HARDWARE",
            concept_tag="QUANTUM FINGERPRINTING • H -> CSWAP -> H",
            num_qubits=3,
            inits=["|0>", "|+>", "|+>"],
            fixed_items=[],
            bloch_mode="equator",
            goal_badge="FINGERPRINT q[0]",
            fail_banner="COMPARE q[1] & q[2] USING ONLY HELPER RAIL q[0]!",
            fail_color=TEAL,
            cards=[
                HardwareCard("NO PEEKING!", "Why Direct Readout Fails", RED,
                             "Measuring q[1] & q[2] collapses their waves!",
                             "Two '|+>' states could randomly measure 0 and 1 even when identical—measuring them directly ruins them!"),
                HardwareCard("CSWAP", "3-Click Controlled SWAP", TEAL,
                             "IF Control q[0] is 1 -> trade q[1] and q[2]",
                             "Click helper q[0] first, then click q[1] and q[2]. If q[1] and q[2] match, trading them changes nothing!"),
                HardwareCard("FINGERPRINT", "H(q0) -> CSWAP -> H(q0)", CYAN,
                             "Identical = 100% |0>  |  Opposite = 50/50",
                             "When q[1] and q[2] are identical, the two H gates on q[0] recombine to 100% |0> without harming them!"),
            ],
            pipeline=[
                PipelineStage("H ON q[0]", "Helper in |+>", CYAN),
                PipelineStage("CSWAP 0:1,2", "Trade if q[0]==1", TEAL),
                PipelineStage("H ON q[0]", "Wave Comparison", CYAN),
                PipelineStage("READ q[0]", "100% Match Check!", GREEN),
            ],
            strategy_bullets=[
                "Never touch data rails q[1] and q[2] with single-qubit gates!",
                "Sandwich CSWAP between two H gates on top helper rail q[0].",
                "Click CSWAP in order: Control q[0], Swap A q[1], Swap B q[2]!",
            ],
            narration=[
                "Welcome to Level 22: Comparing Without Peeking—the Quantum SWAP Test, used in quantum machine learning and state verification!",
                "Suppose rails one and two hold two unknown quantum states and you want to check whether they match. If you measure them directly, you destroy both states—and even two identical fifty-fifty qubits will randomly disagree half the time!",
                "The SWAP Test compares their quantum fingerprints non-destructively using top helper rail zero and a three-click Fredkin Controlled-SWAP gate. When rail zero is one, Controlled-SWAP trades rails one and two.",
                "Think about what happens when we sandwich Controlled-SWAP between two Hadamards on rail zero: if rails one and two are identical, swapping them leaves everything unchanged, so rail zero's two Hadamards merge cleanly back to 100 percent zero! If they're opposite, rail zero splits fifty-fifty.",
                "Build the H, Controlled-SWAP, H interferometer and verify all three test cases in one run!",
            ],
        ),

        # ---------------- LEVEL 23 ----------------
        LabScript(
            num=23,
            slug="fixing_bit_flip_glitches_qec",
            title="Fixing Bit-Flip Glitches (QEC)",
            subtitle="2-Out-of-3 Majority Voting Without Measuring |psi>",
            act_label="ACT IV • ERROR CORRECTION",
            concept_tag="3-QUBIT ERROR CORRECTION • MAJORITY VOTE",
            num_qubits=3,
            inits=["|psi>", "|0>", "|0>"],
            fixed_items=[(3, 0, 2, "X-FAULT", RED)],
            bloch_mode="equator",
            goal_badge="HEAL ALL X-GLITCHES",
            fail_banner="RANDOM X-GLITCH CORRUPTS UNPROTECTED |psi>!",
            fail_color=RED,
            cards=[
                HardwareCard("NO CLONING", "Entangle Instead of Copy", PURPLE,
                             "CNOT(0->1) & CNOT(0->2) before red box",
                             "You can't photocopy |psi>, so two CNOTs spread a|0> + b|1> across 3 rails into a|000> + b|111>!"),
                HardwareCard("SPOT GLITCH", "Parity Check After Fault", CYAN,
                             "CNOT(0->1) & CNOT(0->2) spot which rail flipped",
                             "Without measuring |psi> itself, those two CNOTs light up BOTH helper rails (11) if and only if q[0] flipped!"),
                HardwareCard("MAJORITY FIX", "Toffoli CCX(q1, q2 -> q0)", GREEN,
                             "IF both helpers say 1 -> flip q[0] back!",
                             "Automatic 2-out-of-3 vote heals q[0] across all 4 fault cases (none, q0, q1, or q2)!"),
            ],
            pipeline=[
                PipelineStage("2x CNOT", "Spread Across 3", PURPLE),
                PipelineStage("X-FAULT", "1 Random Flip!", RED),
                PipelineStage("2x CNOT", "Spot Disagreement", CYAN),
                PipelineStage("CCX 1,2->0", "100% Healed!", GREEN),
            ],
            strategy_bullets=[
                "Before the red X-FAULT box: spread q[0] onto q[1] and q[2] using two CNOTs from q[0].",
                "After the red box: run those same two CNOTs (q0->q1 and q0->q2) to compare neighbors!",
                "Finish with Toffoli CCX clicking Control q[1], Control q[2], and Target q[0]!",
            ],
            narration=[
                "Welcome to Level 23: Fixing Bit-Flip Glitches—entering the world of Quantum Error Correction!",
                "Halfway across the chip sits a red X-Fault channel that randomly flips one of our three rails—just like a cosmic ray striking a real processor! Normal computers protect bits by making three copies and taking a majority vote, but quantum physics forbids copying an unknown ket psi.",
                "How do we vote without copying or peeking? Before the red box, use two C-NOTs from rail zero to spread ket psi into entangled triplets: alpha zero-zero-zero plus beta one-one-one.",
                "After the random glitch hits, run those exact same two C-NOTs again! Think about the vote: if helper rail one or two got flipped, rail zero is already fine; if rail zero itself got flipped, both helper rails spot the disagreement and turn to one—triggering a Toffoli gate from rails one and two onto rail zero to heal it automatically!",
                "Wire your encoder and majority-vote decoder, press Space, and pass all sixteen verification checks at one hundred percent!",
            ],
        ),

        # ---------------- LEVEL 24 ----------------
        LabScript(
            num=24,
            slug="grand_finale_full_shield_qec",
            title="Grand Finale — Full Shield QEC",
            subtitle="Catching Wave-Sign Glitches & Magnetic Wobble Together",
            act_label="ACT IV • GRAND FINALE",
            concept_tag="PHASE-FLIP QEC + SPIN-ECHO • GRAND FINALE",
            num_qubits=3,
            inits=["|psi>", "|0>", "|0>"],
            fixed_items=[(2, 0, 0, "DRIFT", AMBER), (3, 0, 2, "Z-FAULT", RED), (4, 0, 0, "DRIFT", AMBER)],
            bloch_mode="equator",
            goal_badge="100% FAULT-TOLERANT",
            fail_banner="Z SIGN-GLITCHES SLIP PAST PLAIN BIT-FLIP QEC!",
            fail_color=RED,
            cards=[
                HardwareCard("Z-FAULT", "Invisible Sign Glitch", RED,
                             "Flips '+' wave to '-' on one random rail!",
                             "Plain CNOT checks only spot 0/1 flips—a Z sign flip sneaks right past unless converted first!"),
                HardwareCard("H WALLS", "Turn Z Glitches into X Flips!", CYAN,
                             "Wall of H on all 3 rails before & after!",
                             "Remember H -> Z -> H = X! Wrapping the danger zone in Hadamard walls turns any Z glitch into an X flip!"),
                HardwareCard("FULL SHIELD", "Level 23 QEC + Spin-Echo", GREEN,
                             "2 CNOTs -> Hx3 + ECH -> [Zone] -> Hx3 -> Fix",
                             "Add Spin-Echo on q[0] for the amber drift squares, and your Level 23 voter heals every single branch!"),
            ],
            pipeline=[
                PipelineStage("SPREAD + Hx3", "Encode in |+>/|->", CYAN),
                PipelineStage("ECH + ZONE", "Drift & Z-Fault", RED),
                PipelineStage("Hx3 WALL", "Z Becomes X Flip!", CYAN),
                PipelineStage("CCX VOTER", "Grand Finale Won!", GREEN),
            ],
            strategy_bullets=[
                "Combine EVERY big idea from Acts I–IV into one fault-tolerant shield!",
                "Spread q[0] with 2 CNOTs -> place H on all 3 rails + ECH on q[0] BEFORE the danger zone.",
                "After the danger zone: place H on all 3 rails -> 2 CNOTs -> Toffoli CCX(q1, q2 -> q0)!",
            ],
            narration=[
                "Welcome to Level 24: The Grand Finale—Full Shield Quantum Error Correction!",
                "In the center of the chip waits the ultimate hardware gauntlet: a random Z-Fault channel that flips one rail's wave sign negative, flanked by two amber magnetic drift squares on rail zero! Plain bit-flip checks from Level 23 only spot zero-to-one flips—a sneaky wave-sign flip would slip right past.",
                "Yet you already know the exact secret to unmask a sign flip, all the way back from Level 3! When you sandwich a Z sign-flip between two Hadamard gates, H-Z-H turns it directly into an ordinary X bit-flip!",
                "Put everything you've learned together: spread ket psi across all three rails with two C-NOTs, place a wall of Hadamards across all three rails plus Spin-Echo on rail zero before the danger zone, then place a second wall of Hadamards afterward—turning any Z glitch into an X glitch that your two C-NOTs and Toffoli voter heal completely!",
                "Press Space to conquer all twenty-five labs and earn your Quantum Computing Mastery Certificate. Congratulations!",
            ],
        ),

        # ---------------- LEVEL 25 ----------------
        LabScript(
            num=25,
            slug="molecule_energy_tuner_vqe",
            title="Molecule Energy Tuner (VQE)",
            subtitle="Variational Quantum Eigensolver for Hydrogen (H2)",
            act_label="ACT V • NISQ FRONTIER",
            concept_tag="QUANTUM CHEMISTRY • RY(-45) + CNOT ANSATZ",
            num_qubits=2,
            inits=["|0>", "|0>"],
            fixed_items=[],
            bloch_mode="climb",
            goal_badge="GOAL: H2 GROUND",
            fail_banner="SINGLE-ORBITAL GUESS |01> ONLY REACHES 85%!",
            fail_color=AMBER,
            cards=[
                HardwareCard("STARTING |01>", "1-Electron Orbital Guess", CYAN,
                             "X on q[1] -> |01> (85.4% Match)",
                             "Placing one electron in the lower orbital gives chemistry's classic starting approximation, called Hartree-Fock."),
                HardwareCard("RY(-45) DIAL", "Variational Mixing Knob", ORANGE,
                             "Tilts q[0] into 0.924|0> - 0.383|1>",
                             "In VQE, a classical optimizer turns smooth angle dials until the molecule's measured energy hits bottom!"),
                HardwareCard("CNOT BOND", "Correlated Electron Link", PURPLE,
                             "0.924|01> - 0.383|10> (100% Ground State)",
                             "Linking q[0] to q[1] lets the electron pair avoid each other with a minus-sign wave, unlocking true minimum energy."),
            ],
            pipeline=[
                PipelineStage("X ON q[1]", "Prepare |01> Guess", RED),
                PipelineStage("RY(-45) q[0]", "Tune Mixing Dial", ORANGE),
                PipelineStage("CNOT 0->1", "Entangle Orbitals", PURPLE),
                PipelineStage("GROUND STATE", "100% Min Energy!", GREEN),
            ],
            strategy_bullets=[
                "Start by placing an X gate on q[1] to prepare the basic one-electron state |01>.",
                "Try comparing Ry(+45) versus Ry(-45) on q[0] with Live Preview ON to see why wave sign matters for bonding!",
                "Follow with CNOT from q[0] to q[1] to lock into 100% ground-state accuracy.",
            ],
            narration=[
                "Welcome to Act Five, Level 25: Molecule Energy Tuner—the Variational Quantum Eigensolver, or VQE!",
                "Simulating molecules for new medicines, catalysts, and batteries is one of the biggest real-world jobs for near-term quantum computers. Here, rails zero and one represent two electron orbitals in a hydrogen molecule. Placing an X gate on rail one puts the electron in the lower slot, ket zero-one, reaching eighty-five percent of the true answer.",
                "Because electrons repel each other, nature lowers the molecule's energy even further by mixing ket zero-one with a small minus-sign splash of ket one-zero! In VQE, a quantum processor prepares a trial wave using a tunable rotation dial like R-Y, while a classical computer adjusts the angle until energy hits rock bottom.",
                "Place X on rail one, dial rail zero to minus forty-five degrees with R-Y minus, and link rail zero to rail one with C-NOT—watching your live match score climb all the way to one hundred percent!",
                "Press Space to verify the hydrogen ground state in just three optimal gates!",
            ],
        ),

        # ---------------- LEVEL 26 ----------------
        LabScript(
            num=26,
            slug="linking_strangers_entanglement_swap",
            title="Linking Strangers (Entanglement Swap)",
            subtitle="Entangling Outer Rails That Never Touch",
            act_label="ACT V • NISQ FRONTIER",
            concept_tag="QUANTUM REPEATERS • BELL CHECK + FEEDFORWARD",
            num_qubits=4,
            inits=["|0>", "|0>", "|0>", "|0>"],
            fixed_items=[(0, 0, 1, "EPR 1", PURPLE), (0, 2, 3, "EPR 2", PURPLE), (3, 0, 0, "CLAMP", SILVER)],
            bloch_mode="entangled",
            goal_badge="q0-q3 |Phi+>",
            fail_banner="OUTER RAILS q[0] & q[3] START UNLINKED!",
            fail_color=AMBER,
            cards=[
                HardwareCard("TWO BELL PAIRS", "Separate Twin Halves", PURPLE,
                             "(q0, q1) linked  &  (q2, q3) linked",
                             "Top rail q[0] is sealed under clamped covers and never touches bottom rail q[3] at any point!"),
                HardwareCard("MIDDLE CHECK", "CNOT(1->2) + H(1) + MCM", CYAN,
                             "Joint Bell readout on partners q[1] & q[2]",
                             "Measuring the two middle partners projects outer strangers q[0] and q[3] into one of four twin states."),
                HardwareCard("FEEDFORWARD", "c->X (2->3) & c->Z (1->3)", AMBER,
                             "Unscrambles all 4 branches into |Phi+>",
                             "Sending both mid-readout bits down fast wires to q[3] locks q[0] and q[3] into 100% pure |Phi+> twins!"),
            ],
            pipeline=[
                PipelineStage("2 EPR PAIRS", "(0,1) & (2,3)", PURPLE),
                PipelineStage("BELL CHECK", "CNOT + H on (1,2)", CYAN),
                PipelineStage("MID-READOUT", "MCM on q1 & q2", AMBER),
                PipelineStage("c->X & c->Z", "Outer Twins q0-q3!", GREEN),
            ],
            strategy_bullets=[
                "Notice that top rail q[0] is clamped—you cannot move it with SWAP gates!",
                "Link middle partners q[1] -> q[2] with CNOT, place H on q[1], and measure both q[1] and q[2] with MCM.",
                "Wire Feedforward X from q[2] to q[3] and Feedforward Z from q[1] to q[3] to complete the swap!",
            ],
            narration=[
                "Welcome to Level 26: Linking Strangers—On-Chip Entanglement Swapping!",
                "How can future quantum networks entangle qubits across continents, or link separate quantum chips, when the outer qubits never meet? Look at our four-rail processor: factory gates entangle top pair zero-and-one, and separately entangle bottom pair two-and-three, while rail zero is sealed under clamped covers.",
                "The magic happens in the middle! When you perform a joint Bell measurement on the two middle partners—rail one and rail two—their separate links splice together, instantly projecting outer strangers zero and three into an entangled state!",
                "Just like quantum teleportation, you must send both mid-circuit measurement bits forward to unscramble the four outcomes: place C-NOT from one to two, Hadamard on one, Mid-Readout on both one and two, then wire Feedforward X from two to three and Feedforward Z from one to three.",
                "Fire your pulse and watch a glowing purple entanglement arc span all the way from rail zero to rail three!",
            ],
        ),

        # ---------------- LEVEL 27 ----------------
        LabScript(
            num=27,
            slug="dual_qubit_alarm_422_code",
            title="Dual-Qubit Alarm ([[4,2,2]] Code)",
            subtitle="Protecting Two Logical Qubits & Catching X or Z Glitches",
            act_label="ACT V • FAULT TOLERANCE",
            concept_tag="STABILIZER CODES • [[4,2,2]] SYNDROME ALARMS",
            num_qubits=4,
            inits=["|+>", "|1>", "|0>", "|0>"],
            fixed_items=[(1, 0, 3, "ENCODE", PURPLE), (3, 0, 3, "X/Z GLITCH", RED)],
            bloch_mode="entangled",
            goal_badge="9/9 CHECKS OK",
            fail_banner="UNPACK [[4,2,2]] TO RING X & Z SMOKE ALARMS!",
            fail_color=RED,
            cards=[
                HardwareCard("[[4,2,2]] BLOCK", "Two Data Qubits in Four Rails", PURPLE,
                             "Packs q[0] & q[1] with 2 helper rails",
                             "Instead of needing 3 rails per qubit, modern codes share helper rails across multiple data qubits!"),
                HardwareCard("Z-ALARM q[3]", "CNOT(3->2,1,0) + H(3)", CYAN,
                             "Rings q[3] = 1 on ANY single Z sign-flip",
                             "Any Z glitch on rails 0, 1, 2, or 3 bounces backward onto q[3] and flips q[3] to 1 after Hadamard!"),
                HardwareCard("X-ALARM q[2]", "CNOT(1->2) + CNOT(0->2)", GREEN,
                             "Rings q[2] = 1 on ANY single X bit-flip",
                             "Recomputing even parity into q[2] catches a single bit-flip on ANY of the four rails 100% of the time!"),
            ],
            pipeline=[
                PipelineStage("ENCODED 4Q", "Pre-Wired Left", PURPLE),
                PipelineStage("X/Z GLITCH", "9 Hardware Tests", RED),
                PipelineStage("UNDO q[3] FAN", "3 CNOTs + H(q3)", CYAN),
                PipelineStage("UNDO PARITY", "2 CNOTs -> Alarm!", GREEN),
            ],
            strategy_bullets=[
                "Look at the pre-wired 6-gate encoder on t0-t4: your job is to build its exact mirror image after t5!",
                "First peel off q[3]'s fan-out with CNOT(3->2), CNOT(3->1), CNOT(3->0), and H(q3) to arm the Z-glitch alarm.",
                "Finish with CNOT(1->2) and CNOT(0->2) so q[2] catches every single X glitch while clean data emerges intact!",
            ],
            narration=[
                "Welcome to Level 27: Dual-Qubit Alarm—the Four-Two-Two Error-Detecting Code!",
                "In Levels 23 and 24, protecting just one qubit took three physical rails. Real fault-tolerant architectures pack multiple logical qubits together so they share helper rails! On the left side of the chip, six factory gates encode two data qubits—rails zero and one—across all four rails right before a red glitch box tests nine cases: clean flight, an X flip on any rail, or a Z sign-flip on any rail!",
                "In a Four-Two-Two stabilizer code, rails two and three act like dedicated smoke alarms. Unpacking the block in exact reverse order routes any wave-sign Z glitch onto rail three, and routes any bit-flip X glitch onto rail two!",
                "Mirror the left-hand encoder step for step after column five: apply C-NOT from three to two, three to one, and three to zero, place Hadamard on rail three, then finish with C-NOT from one to two and zero to two.",
                "Press Space to watch your six-gate unpacker pass all nine hardware fault tests!",
            ],
        ),

        # ---------------- LEVEL 28 ----------------
        LabScript(
            num=28,
            slug="the_quantum_protractor_qpe",
            title="The Quantum Protractor (QPE)",
            subtitle="Quantum Phase Estimation of a Mystery Gate Angle",
            act_label="ACT V • GRAND FINALE",
            concept_tag="PHASE ESTIMATION • EIGENSTATE + ECHO + QFT+",
            num_qubits=4,
            inits=["|0>", "|0>", "|0>", "|0>"],
            fixed_items=[(2, 0, 0, "DRIFT", AMBER), (3, 0, 3, "CTRL-U", TEAL), (4, 0, 0, "DRIFT", AMBER)],
            bloch_mode="rainbow",
            goal_badge="ANGLE |101> (5/8)",
            fail_banner="PREPARE |1> ON q[3], SHIELD DRIFT & UNSCRAMBLE!",
            fail_color=TEAL,
            cards=[
                HardwareCard("TARGET |1>", "Flip q[3] ON First!", RED,
                             "X on q[3] activates CTRL-U^(4,2,1)",
                             "The mystery gate only stamps its turn angle when target rail q[3] is in its active eigenstate |1>!"),
                HardwareCard("DIAL + ECHO", "H on q[0..2] + ECH(q[0])", GREEN,
                             "Spins 3-bit dial & cancels amber drift",
                             "Drag H across dial rails q[0..2] and place Spin-Echo on q[0] so magnetic wobble doesn't corrupt the top bit."),
                HardwareCard("REVERSE QFT+", "7-Gate Wave Unscrambler", TEAL,
                             "Focuses wave spiral -> |101> (225 deg)",
                             "Running SWAP, H, CS+, and CT+ converts the kicked-back wave angles into the exact 3-bit reading 1-0-1!"),
            ],
            pipeline=[
                PipelineStage("PREP RAILS", "H(0..2) + X(3) + ECH", CYAN),
                PipelineStage("CTRL-U^4,2,1", "Phase Kickback", TEAL),
                PipelineStage("REVERSE QFT+", "SWAP + H + CS+/CT+", PURPLE),
                PipelineStage("DIAL |101>", "Exact 5/8 Angle!", GREEN),
            ],
            strategy_bullets=[
                "Flip bottom target rail q[3] to |1> with X before t3—otherwise CTRL-U never fires!",
                "Put dial rails q[0..2] into |+> with H and shield q[0]'s two amber drift squares using Spin-Echo (ECH).",
                "Unscramble q[0..2] after t4 with Reverse QFT+ to read out binary 101 (5/8 of a circle = 225 degrees)!",
            ],
            narration=[
                "Welcome to Level 28: The Quantum Protractor—Quantum Phase Estimation, our Act Five Grand Finale!",
                "Quantum Phase Estimation, or QPE, is the master engine behind quantum chemistry and Shor's algorithm: it measures the exact turn angle of an unknown quantum gate onto a multi-qubit digital dial! At column three sits a Controlled-U ladder that fires four-times, two-times, and one-time powers of a mystery gate—flanked by two magnetic drift squares on rail zero.",
                "First, remember that a controlled gate only kicks back phase when its target rail holds an active eigenstate—so flip bottom rail three from ket zero to ket one with an X gate, sweep Hadamards across dial rails zero, one, and two, and arm Spin-Echo on rail zero to cancel the magnetic drift.",
                "After the mystery ladder stamps its wave spiral across your three dial rails, run the seven-gate Reverse Quantum Fourier Transform from rail two up to rail zero—converting those hidden phase twists into one crystal-clear binary reading: one-zero-one, or five-eighths of a full circle!",
                "Press Space to complete all twenty-nine QC Bench labs and claim your updated Mastery Certificate!",
            ],
        ),

        # ---------------- LEVEL 29 ----------------
        LabScript(
            num=29,
            slug="seeing_in_the_dark_bomb_tester",
            title="Seeing in the Dark (Bomb Tester)",
            subtitle="Elitzur-Vaidman & Quantum Zeno Effect",
            act_label="ACT VI • QUANTUM COUNTERFACTUALS",
            concept_tag="QUANTUM ZENO • +30 DEG DIAL RY NUDGES",
            num_qubits=1,
            inits=["|0>"],
            fixed_items=[(1, 0, 0, "BOMB", RED), (3, 0, 0, "BOMB", RED), (5, 0, 0, "BOMB", RED)],
            bloch_mode="climb",
            goal_badge="SAFE >= 64%",
            fail_banner="COARSE 45 DEG STEPS EXPLODE 47% OF THE TIME!",
            fail_color=RED,
            cards=[
                HardwareCard("BOMB SENSOR", "Hair-Trigger |1> Detector", RED,
                             "Explodes on |1>; snaps surviving |0> back!",
                             "Any energy in |1> triggers the bomb, while the surviving |0> fraction resets cleanly to pure |0>!"),
                HardwareCard("DUD CRATE", "Empty Path Adds to 180 deg", CYAN,
                             "6 x Ry(+30 deg) = 180 deg -> 100% |1>",
                             "With no bomb in the way, six gentle 30-degree nudges add coherently all the way down to |1>!"),
                HardwareCard("QUANTUM ZENO", "Small Nudges Stay Safe!", GREEN,
                             "cos^2(15 deg)^6 = 66.0% unexploded |0>!",
                             "Smaller tilts keep sin^2(theta/2) tiny at each check—beating coarse 45-degree steps!"),
            ],
            pipeline=[
                PipelineStage("DIAL +30 DEG", "Select Dial Ry", ORANGE),
                PipelineStage("6 NUDGES", "t0,t2,t4,t6,t8,t10", CYAN),
                PipelineStage("ZENO RESET", "Bomb Snaps to |0>", RED),
                PipelineStage("66% SAFE!", "Seen in the Dark!", GREEN),
            ],
            strategy_bullets=[
                "Keep the sidebar ANGLE DIAL set to +30.0 deg and select Dial Ry(deg).",
                "Drag Dial Ry(+30 deg) across all 6 open slots before each red BOMB square.",
                "Empty dud crates reach 100% |1>, while live bombs stay unexploded on |0> 66% of the time!",
            ],
            narration=[
                "Welcome to Act Six, Level 29: Seeing in the Dark—the Elitzur-Vaidman Bomb Tester!",
                "Imagine a sealed crate holding a hair-trigger light-sensitive bomb: if even a single full quantum of energy hits ket one, boom! Yet quantum waves let you tell whether the bomb is live without ever setting it off!",
                "If you tilt rail zero in four coarse forty-five-degree steps, nearly half the live bombs explode. Instead, dial your tunable R-Y rotation down to plus thirty degrees across all six open slots!",
                "When the crate is an empty dud, six thirty-degree tilts add smoothly to one hundred eighty degrees, flipping ket zero all the way to ket one. When a live bomb sits inside, each check only risks six point seven percent while snapping the surviving ninety-three percent right back to ket zero—the Quantum Zeno Effect!",
                "Sweep six thirty-degree Dial R-Y gates across rail zero and watch the breadcrumb trail on the Bloch globe!",
            ],
        ),

        # ---------------- LEVEL 30 ----------------
        LabScript(
            num=30,
            slug="graph_puzzle_optimizer_qaoa",
            title="Graph Puzzle Optimizer (QAOA)",
            subtitle="MaxCut Team-Splitting on a 3-Node Chain",
            act_label="ACT VI • QUANTUM OPTIMIZATION",
            concept_tag="QAOA MAXCUT • PHASE COST + RX(+60) MIXER",
            num_qubits=3,
            inits=["|0>", "|0>", "|0>"],
            fixed_items=[(0, 0, 2, "H x 3", CYAN), (2, 0, 1, "COST 01", TEAL), (4, 1, 2, "COST 12", TEAL)],
            bloch_mode="equator",
            goal_badge="MAXCUT >= 64%",
            fail_banner="PHASE TAGS ALONE LEAVE ALL 8 BARS AT 12.5%!",
            fail_color=ORANGE,
            cards=[
                HardwareCard("MAXCUT GOAL", "Split Neighbors Opposite!", PURPLE,
                             "Winners on 0-1-2: |010> and |101>",
                             "Placing middle friend q[1] opposite both outer friends cuts BOTH links at once—the maximum possible!"),
                HardwareCard("COST LAYER", "Pre-Wired -90 deg ZZ Tags", TEAL,
                             "CNOT -> Rz(-90) -> CNOT on (0,1) & (1,2)",
                             "Stamps distinct wave angles on 0-cut, 1-cut, and 2-cut team assignments across all 8 states."),
                HardwareCard("RX(+60) MIXER", "Turn Angles into Height!", ORANGE,
                             "Dial Rx(+60 deg) on q[0], q[1], q[2]",
                             "Tilting around the X axis makes bad splits cancel and optimal splits |010> + |101> surge above 65%!"),
            ],
            pipeline=[
                PipelineStage("ALL TEAMS", "H on q[0..2]", CYAN),
                PipelineStage("COST TAGS", "ZZ Phase Layer", TEAL),
                PipelineStage("RX(+60) x 3", "Tunable Mixer", ORANGE),
                PipelineStage("|010>+|101>", "65.4% MaxCut!", GREEN),
            ],
            strategy_bullets=[
                "Columns t0-t6 already apply the Hadamard start and both neighbor Cost phase layers.",
                "Select Dial Rx(deg) at +60.0 deg in the right sidebar.",
                "Drag Dial Rx(+60 deg) across all three rails q[0], q[1], and q[2] in column t7!",
            ],
            narration=[
                "Welcome to Level 30: Graph Puzzle Optimizer—the Quantum Approximate Optimization Algorithm, or QAOA!",
                "Suppose three friends stand in a line—zero connected to one, and one connected to two—and we want connected neighbors on opposite teams. Out of eight possible team lineups, two solve the puzzle cleanly: zero-one-zero and one-zero-one.",
                "QAOA finds great answers in two alternating layers. On the left side of the chip, factory gates already put all three rails into superposition and stamp minus-ninety-degree phase tags across both links—leaving all eight probability bars flat at twelve point five percent.",
                "Your job is the QAOA Mixer layer! Select Dial R-X set to plus sixty degrees and sweep it across all three rails at column seven—turning those invisible phase tags into constructive interference that boosts zero-one-zero and one-zero-one past sixty-five percent!",
                "Fire your pulse to solve your first quantum combinatorial optimization circuit!",
            ],
        ),

        # ---------------- LEVEL 31 ----------------
        LabScript(
            num=31,
            slug="teleporting_a_gate_magic_state",
            title="Teleporting a Gate (Magic |T>)",
            subtitle="Fault-Tolerant T-Gate Injection Without a T Button",
            act_label="ACT VI • FAULT TOLERANCE",
            concept_tag="MAGIC STATE |T> • CNOT + MCM + c->S FIX",
            num_qubits=2,
            inits=["|psi>", "|0>"],
            fixed_items=[(0, 1, 1, "H", CYAN), (1, 1, 1, "T", AMBER)],
            bloch_mode="equator",
            goal_badge="T|psi> INJECTED",
            fail_banner="NO T GATES IN INVENTORY — TELEPORT IT FROM |T>!",
            fail_color=AMBER,
            cards=[
                HardwareCard("MAGIC |T>", "Pre-Brewed Helper on q[1]", AMBER,
                             "|T> = (|0> + e^(i*pi/4)|1>) / sqrt(2)",
                             "Fault-tolerant chips distill clean |T> helper qubits in a side factory instead of risking raw T pulses on data!"),
                HardwareCard("LINK & READ", "CNOT(q0->q1) + MCM(q1)", PURPLE,
                             "c[1]==0 gives +45 deg; c[1]==1 gives -45 deg!",
                             "Measuring helper q[1] kicks the +45 deg angle onto q[0] half the time, and -45 deg the other half!"),
                HardwareCard("c->S FIX", "Conditional +90 deg S Turn", GREEN,
                             "-45 deg + 90 deg = +45 deg (100% Exact!)",
                             "Because S is an easy Clifford gate, firing c->S whenever c[1]==1 turns -45 deg cleanly into +45 deg!"),
            ],
            pipeline=[
                PipelineStage("HELPER |T>", "Pre-Wired q[1]", AMBER),
                PipelineStage("CNOT 0->1", "Entangle Data", PURPLE),
                PipelineStage("MCM ON q[1]", "Read Helper Bit", AMBER),
                PipelineStage("c->S 1->0", "Exact T|psi>!", GREEN),
            ],
            strategy_bullets=[
                "Notice there is NO T gate in your inventory—only Clifford gates CNOT, MCM, and c->S!",
                "Place CNOT from data rail q[0] (Control) down to Magic rail q[1] (Target), then MCM on q[1].",
                "Wire Feedforward S (c->S) from q[1] up to q[0] to lock in 100% T|psi> across both branches!",
            ],
            narration=[
                "Welcome to Level 31: Teleporting a Gate—Magic State Injection!",
                "Here is one of the deepest secrets of fault-tolerant quantum computing: error-correcting codes can easily run ninety-degree Clifford gates like Hadamard, C-NOT, and S, yet they cannot directly run a forty-five-degree Magic T gate without breaking their protective shield!",
                "How do real fault-tolerant processors solve that? Instead of applying T directly to fragile data, they brew a helper Magic State ket T on rail one—already pre-wired at the left—and teleport the forty-five-degree rotation onto ket psi!",
                "Link data rail zero down to helper rail one with C-NOT, then measure rail one mid-circuit. Half the time rail one reads zero and rail zero already holds plus forty-five degrees; the other half it reads one and holds minus forty-five degrees—so wiring Feedforward S adds plus ninety degrees to turn minus forty-five cleanly into plus forty-five!",
                "Press Space to verify exact Magic State Injection across all four tomographic probes!",
            ],
        ),

        # ---------------- LEVEL 32 ----------------
        LabScript(
            num=32,
            slug="protected_logical_gate_422",
            title="Protected Logical Gate ([[4,2,2]])",
            subtitle="Computing Inside an Error-Protected Vault",
            act_label="ACT VI • CURRICULUM FINALE",
            concept_tag="TRANSVERSAL LOGIC • LOGICAL CZ + 0ns VIRTUAL-Z",
            num_qubits=4,
            inits=["|+>", "|+>", "|0>", "|0>"],
            fixed_items=[(1, 0, 3, "ENCODE", PURPLE), (3, 0, 3, "X/Z GLITCH", RED), (4, 0, 3, "DECODE", TEAL)],
            bloch_mode="entangled",
            goal_badge="LOGICAL CZ+Z0",
            fail_banner="UNPAIRED GATES BREAK THE VAULT & TRIP ALARMS!",
            fail_color=RED,
            cards=[
                HardwareCard("SEALED VAULT", "Encoder & Decoder Locked!", PURPLE,
                             "Two |+> logical qubits sealed across 4 rails",
                             "Columns t0-t4 seal the vault and t8-t13 unpack it after the red X/Z glitch channel at t7!"),
                HardwareCard("LOGICAL CZ", "CZ(0,1) + CZ(2,3) Pair", CYAN,
                             "Entangles Logical Q0 & Q1 transversally!",
                             "Pairing separate two-rail CZ gates keeps every codeword inside the [[4,2,2]] vault without spreading errors!"),
                HardwareCard("LOGICAL Z_0", "0ns Virtual-Z on q[0] & q[3]", GREEN,
                             "Flips Logical Data-0 sign in 0 nanoseconds!",
                             "Check the top PULSE HUD: adding Z(0) and Z(3) takes 0ns of hardware time while keeping all 8 alarms intact!"),
            ],
            pipeline=[
                PipelineStage("SEAL VAULT", "[[4,2,2]] Encode", PURPLE),
                PipelineStage("CZ(0,1)+(2,3)", "Logical CZ", CYAN),
                PipelineStage("Z(0) + Z(3)", "0ns Logical Z_0", GREEN),
                PipelineStage("9/9 VERIFIED", "Finale Mastered!", AMBER),
            ],
            strategy_bullets=[
                "Never leave an unpaired gate on just one pair of rails—that leaks out of the [[4,2,2]] codespace!",
                "At t5, place CZ(q0, q1) AND CZ(q2, q3) together to execute a transversal Logical CZ.",
                "At t6, place 0ns Virtual-Z gates on q[0] AND q[3] to execute Logical Z_0 and pass all 9 checks!",
            ],
            narration=[
                "Welcome to Level 32: Protected Logical Gate—the Grand Finale of the entire thirty-three-lab QC Bench curriculum!",
                "In Level 27 you built an error-detecting vault that stores two logical qubits across four physical rails. Now both the encoder on the left and the decoder on the right are factory-locked—your challenge is to compute directly on the two protected qubits inside columns five and six without ever opening the vault!",
                "If you apply a single C-NOT or C-Z carelessly, you kick the quantum state right out of the protected codespace and set off false alarms. Instead, fault-tolerant chips use transversal gates: pair C-Z on zero-and-one with C-Z on two-and-three to entangle both logical qubits cleanly inside the vault!",
                "Follow that at column six with zero-nanosecond Virtual-Z gates on rails zero and three to apply Logical Z-zero—keeping every codeword valid so the glitch detector at column seven still catches all eight single-rail X and Z errors one hundred percent of the time!",
                "Fire your final pulse to earn ninety-nine out of ninety-nine stars and claim your Quantum Computing Mastery Certificate!",
            ],
        ),
    ]


# --- Typography & Drawing Helpers ---

def load_font(size: int, bold: bool = False, mono: bool = False) -> ImageFont.FreeTypeFont:
    if mono:
        candidates = [
            "/System/Library/Fonts/SFNSMono.ttf",
            "/System/Library/Fonts/Menlo.ttc",
        ]
    elif bold:
        candidates = [
            "/System/Library/Fonts/Supplemental/Arial Bold.ttf",
            "/System/Library/Fonts/HelveticaNeue.ttc",
            "/System/Library/Fonts/SFNS.ttf",
        ]
    else:
        candidates = [
            "/System/Library/Fonts/SFNS.ttf",
            "/System/Library/Fonts/HelveticaNeue.ttc",
            "/System/Library/Fonts/Supplemental/Arial.ttf",
        ]
    for path in candidates:
        if os.path.exists(path):
            try:
                return ImageFont.truetype(path, size=size)
            except OSError:
                continue
    return ImageFont.load_default()


FONT_CACHE: dict[Tuple[int, bool, bool], ImageFont.FreeTypeFont] = {}


def get_font(size: int, bold: bool = False, mono: bool = False) -> ImageFont.FreeTypeFont:
    key = (size, bold, mono)
    if key not in FONT_CACHE:
        FONT_CACHE[key] = load_font(size, bold=bold, mono=mono)
    return FONT_CACHE[key]


def lerp(a: float, b: float, t: float) -> float:
    return a + (b - a) * max(0.0, min(1.0, t))


def ease_out(t: float) -> float:
    t = max(0.0, min(1.0, t))
    return 1.0 - (1.0 - t) ** 3


def blend(c1: Tuple[int, int, int], c2: Tuple[int, int, int], t: float) -> Tuple[int, int, int]:
    t = max(0.0, min(1.0, t))
    return (
        int(c1[0] + (c2[0] - c1[0]) * t),
        int(c1[1] + (c2[1] - c1[1]) * t),
        int(c1[2] + (c2[2] - c1[2]) * t),
    )


def draw_glow_circle(
    img: Image.Image,
    cx: float,
    cy: float,
    radius: float,
    color: Tuple[int, int, int],
    intensity: float = 0.65,
):
    overlay = Image.new("RGBA", img.size, (0, 0, 0, 0))
    od = ImageDraw.Draw(overlay)
    for i in range(14, 0, -1):
        frac = i / 14.0
        r = radius * frac
        a = int(255 * intensity * 0.42 * ((1.0 - frac * 0.88) ** 2))
        if a > 0:
            od.ellipse((cx - r, cy - r, cx + r, cy + r), fill=(color[0], color[1], color[2], a))
    img.alpha_composite(overlay)


def draw_cryo_chip_bg(img: Image.Image):
    d = ImageDraw.Draw(img)
    d.rectangle((0, 0, W, H), fill=BG_DARK)
    draw_glow_circle(img, 250, 150, 430, AMBER, 0.13)
    draw_glow_circle(img, W - 260, H - 150, 460, CYAN, 0.14)
    d = ImageDraw.Draw(img)
    step = 80
    for x in range(0, W, step):
        d.line((x, 0, x, H), fill=(17, 23, 34), width=1)
    for y in range(0, H, step):
        d.line((0, y, W, y), fill=(17, 23, 34), width=1)
    for x in range(40, W, step):
        for y in range(40, H, step):
            d.ellipse((x - 2, y - 2, x + 2, y + 2), fill=(24, 33, 48))


def lab_heading_prefix(lab: LabScript) -> str:
    return "Lab 0" if lab.num == 0 else f"Level {lab.num}"


def draw_top_chrome(d: ImageDraw.ImageDraw, lab: LabScript, scene_label: str, progress: float):
    d.rectangle((0, 0, W, 72), fill=(14, 20, 30))
    d.line((0, 72, W, 72), fill=GRID_LINE, width=2)
    left_txt = f"QC BENCH  •  {lab.act_label}  •  {lab_heading_prefix(lab).upper()}: {lab.title.upper()}"
    d.text((48, 22), left_txt, font=get_font(21, bold=True, mono=True), fill=AMBER)
    sf = get_font(20, bold=True, mono=True)
    bbox = d.textbbox((0, 0), scene_label, font=sf)
    sw = bbox[2] - bbox[0]
    d.rounded_rectangle((W - sw - 84, 16, W - 44, 56), radius=8, fill=(22, 34, 52), outline=GRID_LINE, width=2)
    d.text((W - sw - 64, 24), scene_label, font=sf, fill=CYAN)
    d.rectangle((0, H - 6, W, H), fill=(20, 28, 40))
    d.rectangle((0, H - 6, int(W * max(0.0, min(1.0, progress))), H), fill=AMBER)


def draw_wrapped(
    d: ImageDraw.ImageDraw,
    x: int,
    y: int,
    text: str,
    font: ImageFont.FreeTypeFont,
    fill: Tuple[int, int, int],
    max_chars: int,
    line_h: int,
) -> int:
    cur_y = y
    for line in textwrap.wrap(text, width=max_chars):
        d.text((x, cur_y), line, font=font, fill=fill)
        cur_y += line_h
    return cur_y


def draw_animated_bloch_globe(
    img: Image.Image,
    cx: int,
    cy: int,
    r: int,
    mode: str,
    t: float,
):
    """Draws a crisp 3D Bloch globe with animated state needle or entangled EPR core."""
    glow_col = PURPLE if mode == "entangled" else CYAN
    draw_glow_circle(img, cx, cy, int(r * 1.45), glow_col, 0.25)
    d = ImageDraw.Draw(img)

    rim_col = PURPLE if mode == "entangled" else CYAN
    d.ellipse((cx - r, cy - r, cx + r, cy + r), fill=(12, 18, 29), outline=rim_col, width=4)
    # Equator ellipse
    eq_ry = int(r * 0.34)
    d.ellipse((cx - r, cy - eq_ry, cx + r, cy + eq_ry), outline=(66, 86, 120), width=2)
    # North-South axis
    d.line((cx, cy - r + 8, cx, cy + r - 8), fill=(46, 62, 88), width=2)

    f_pole = get_font(18, bold=True, mono=True)
    d.text((cx - 16, cy - r - 28), "|0>", font=f_pole, fill=CYAN)
    d.text((cx - 16, cy + r + 8), "|1>", font=f_pole, fill=RED)

    if mode == "entangled":
        pulse_r = int(14 + 6 * math.sin(t * 4.5))
        d.ellipse((cx - pulse_r * 2, cy - pulse_r * 2, cx + pulse_r * 2, cy + pulse_r * 2),
                  outline=PURPLE, width=3)
        d.ellipse((cx - 10, cy - 10, cx + 10, cy + 10), fill=PURPLE)
        lbl = "ENTANGLED (EPR)"
        lf = get_font(18, bold=True, mono=True)
        lb = d.textbbox((0, 0), lbl, font=lf)
        d.text((cx - (lb[2] - lb[0]) // 2, cy + r + 36), lbl, font=lf, fill=PURPLE)
        return

    # Compute 3D vector (bx, by, bz) where bz=+1 is North Pole |0>, bz=-1 is South Pole |1>
    if mode == "pole0":
        theta, phi, ncol = 0.12 * math.sin(t * 2.0), 0.0, CYAN
    elif mode == "pole1":
        theta, phi, ncol = math.pi - 0.12 * math.sin(t * 2.0), 0.0, RED
    elif mode == "equator":
        theta, phi, ncol = math.pi * 0.5, 0.25 * math.sin(t * 2.2), GREEN
    elif mode == "phase270":
        theta, phi, ncol = math.pi * 0.5, 1.5 * math.pi + 0.2 * math.sin(t * 2.0), AMBER
    elif mode == "wobble":
        theta, phi, ncol = math.pi * 0.5, t * 2.6, AMBER
    elif mode == "climb":
        step_idx = int(t * 1.4) % 5
        theta, phi, ncol = (step_idx / 4.0) * math.pi, 0.0, ORANGE
    else:  # "rainbow"
        theta, phi, ncol = math.pi * 0.5, t * 2.2, PURPLE

    nx = math.sin(theta) * math.cos(phi)
    ny = math.sin(theta) * math.sin(phi)
    nz = math.cos(theta)

    tip_x = int(cx + r * (0.82 * ny + 0.28 * nx))
    tip_y = int(cy - r * (0.88 * nz - 0.18 * nx))

    d.line((cx, cy, tip_x, tip_y), fill=ncol, width=6)
    d.ellipse((tip_x - 9, tip_y - 9, tip_x + 9, tip_y + 9), fill=ncol)
    d.ellipse((tip_x - 4, tip_y - 4, tip_x + 4, tip_y + 4), fill=TEXT_WHITE)


# --- 5 Scene Renderers ---

def render_scene_1_intro(lab: LabScript, t: float, total_prog: float) -> Image.Image:
    img = Image.new("RGBA", (W, H), BG_DARK + (255,))
    draw_cryo_chip_bg(img)
    d = ImageDraw.Draw(img)

    # Top-center animated gold superconducting rails + microwave pulse + 3D Bloch emblem
    cy = 248
    d.line((280, cy - 36, W // 2 - 96, cy - 36), fill=GOLD, width=5)
    d.line((280, cy + 36, W // 2 - 96, cy + 36), fill=GOLD, width=5)
    d.line((W // 2 + 96, cy - 36, W - 280, cy - 36), fill=GOLD, width=5)
    d.line((W // 2 + 96, cy + 36, W - 280, cy + 36), fill=GOLD, width=5)

    pts_l = [(x, cy - 36 + math.sin((x - 280) * 0.045 - t * 6.0) * 18) for x in range(310, W // 2 - 110, 6)]
    pts_r = [(x, cy + 36 + math.sin((x - 960) * 0.045 - t * 6.0) * 18) for x in range(W // 2 + 110, W - 310, 6)]
    if len(pts_l) > 1:
        d.line(pts_l, fill=CYAN, width=4)
    if len(pts_r) > 1:
        d.line(pts_r, fill=PURPLE, width=4)

    draw_animated_bloch_globe(img, W // 2, cy, 74, "equator", t)
    d = ImageDraw.Draw(img)

    kicker = (
        "PLAIN-ENGLISH STARTER GUIDE  •  LAB 00"
        if lab.num == 0
        else f"CONCEPTUAL LAB GUIDE  •  {lab.act_label}  •  LEVEL {lab.num:02d} OF 28"
    )
    kf = get_font(24, bold=True, mono=True)
    kb = d.textbbox((0, 0), kicker, font=kf)
    kw = kb[2] - kb[0]
    d.rounded_rectangle((W // 2 - kw // 2 - 28, 392, W // 2 + kw // 2 + 28, 444),
                        radius=24, fill=(18, 30, 46), outline=AMBER, width=2)
    d.text((W // 2 - kw // 2, 404), kicker, font=kf, fill=AMBER)

    slide = int((1.0 - ease_out(min(1.0, t / 0.8))) * 24)
    title_str = f"{lab_heading_prefix(lab)}: {lab.title}"
    tf = get_font(68 if len(title_str) > 34 else 74, bold=True)
    tb = d.textbbox((0, 0), title_str, font=tf)
    tw = tb[2] - tb[0]
    d.text((W // 2 - tw // 2, 484 + slide), title_str, font=tf, fill=TEXT_WHITE)

    sf = get_font(32)
    sb = d.textbbox((0, 0), lab.subtitle, font=sf)
    sw = sb[2] - sb[0]
    d.text((W // 2 - sw // 2, 590 + slide), lab.subtitle, font=sf, fill=TEXT_MUTED)

    cf = get_font(23, bold=True, mono=True)
    cb = d.textbbox((0, 0), lab.concept_tag, font=cf)
    cw = cb[2] - cb[0]
    d.rounded_rectangle((W // 2 - cw // 2 - 26, 678, W // 2 + cw // 2 + 26, 730),
                        radius=10, fill=(26, 20, 46), outline=CYAN, width=2)
    d.text((W // 2 - cw // 2, 690), lab.concept_tag, font=cf, fill=CYAN)

    ft = "QC Bench — 15 mK Quantum Computing Processor & Circuit Lab  •  Everyday Language Guide"
    ff = get_font(22)
    fb = d.textbbox((0, 0), ft, font=ff)
    d.text((W // 2 - (fb[2] - fb[0]) // 2, 955), ft, font=ff, fill=(104, 124, 152))

    d.rectangle((0, H - 6, int(W * total_prog), H), fill=AMBER)
    return img.convert("RGB")


def render_scene_2_problem(lab: LabScript, t: float, total_prog: float) -> Image.Image:
    img = Image.new("RGBA", (W, H), BG_DARK + (255,))
    draw_cryo_chip_bg(img)
    d = ImageDraw.Draw(img)
    draw_top_chrome(d, lab, "01 / ON THE QUANTUM CHIP", total_prog)

    # Left QPU schematic panel
    px0, py0, px1, py1 = 84, 128, 1270, 848
    d.rounded_rectangle((px0, py0, px1, py1), radius=16, fill=CHIP_BG, outline=GRID_LINE, width=3)
    d.text((px0 + 28, py0 + 20), "15 mK SUPERCONDUCTING WAVEGUIDE RAILS",
           font=get_font(20, bold=True, mono=True), fill=TEXT_MUTED)

    nq = max(1, lab.num_qubits)
    rail_top = py0 + 135
    rail_bot = py1 - 115
    if nq == 1:
        rail_ys = [(rail_top + rail_bot) // 2]
    else:
        rail_ys = [int(lerp(rail_top, rail_bot, i / (nq - 1))) for i in range(nq)]

    rx0, rx1 = px0 + 195, px1 - 190
    cols = 6
    col_xs = [int(lerp(rx0 + 55, rx1 - 55, c / (cols - 1))) for c in range(cols)]

    # Coupler bridges on left edge
    for q in range(nq - 1):
        y_a, y_b = rail_ys[q], rail_ys[q + 1]
        d.line((rx0 - 18, y_a, rx0 - 18, y_b), fill=TEAL, width=4)
    if 2 in lab.broken_couplers and nq >= 3:
        # Highlight missing outer coupler (q0 <-> q2)
        my = (rail_ys[0] + rail_ys[-1]) // 2
        d.text((px0 + 30, my - 12), "NO 0-2 WIRE", font=get_font(16, bold=True, mono=True), fill=RED)

    # Column slot boxes + gold waveguide rails + input/goal badges
    for c, cx in enumerate(col_xs):
        d.text((cx - 14, py0 + 68), f"t{c}", font=get_font(17, bold=True, mono=True), fill=(96, 114, 140))
        for ry in rail_ys:
            d.rounded_rectangle((cx - 44, ry - 40, cx + 44, ry + 40),
                                radius=8, fill=GRID_BG, outline=(30, 42, 60), width=2)

    for q, ry in enumerate(rail_ys):
        d.line((rx0, ry, rx1, ry), fill=GOLD, width=5)
        init_lbl = lab.inits[q] if q < len(lab.inits) else "|0>"
        icol = PURPLE if "psi" in init_lbl else (RED if "1" in init_lbl else (GREEN if "+" in init_lbl else CYAN))
        d.rounded_rectangle((px0 + 28, ry - 30, rx0 - 28, ry + 30), radius=8, fill=(14, 22, 34), outline=icol, width=2)
        d.text((px0 + 42, ry - 14), f"q[{q}] {init_lbl}", font=get_font(20, bold=True, mono=True), fill=icol)

    # Goal detector box on right of chip
    d.rounded_rectangle((rx1 + 14, rail_ys[0] - 42, px1 - 24, rail_ys[-1] + 42),
                        radius=10, fill=(14, 28, 36), outline=GREEN, width=2)
    gy_mid = (rail_ys[0] + rail_ys[-1]) // 2
    draw_wrapped(d, rx1 + 26, gy_mid - 26, lab.goal_badge, get_font(18, bold=True, mono=True), GREEN, 11, 24)

    # Fixed gates / hazards / oracle blocks
    for (col, qt, qb, lbl, col_rgb) in lab.fixed_items:
        cx = col_xs[min(cols - 1, max(0, col))]
        yt = rail_ys[min(nq - 1, max(0, qt))]
        yb = rail_ys[min(nq - 1, max(0, qb))]
        if qt == qb:
            d.rounded_rectangle((cx - 42, yt - 38, cx + 42, yt + 38),
                                radius=9, fill=(24, 28, 44), outline=col_rgb, width=3)
            lf = get_font(18 if len(lbl) > 4 else 24, bold=True, mono=True)
            lb = d.textbbox((0, 0), lbl, font=lf)
            d.text((cx - (lb[2] - lb[0]) // 2, yt - (lb[3] - lb[1]) // 2 - 2), lbl, font=lf, fill=col_rgb)
        elif lbl == "CX":
            d.line((cx, yt, cx, yb), fill=col_rgb, width=5)
            d.ellipse((cx - 10, yt - 10, cx + 10, yt + 10), fill=col_rgb)
            d.ellipse((cx - 22, yb - 22, cx + 22, yb + 22), fill=(24, 20, 44), outline=col_rgb, width=3)
            d.line((cx - 11, yb, cx + 11, yb), fill=TEXT_WHITE, width=3)
            d.line((cx, yb - 11, cx, yb + 11), fill=TEXT_WHITE, width=3)
        else:
            d.rounded_rectangle((cx - 52, yt - 44, cx + 52, yb + 44),
                                radius=12, fill=(26, 20, 44), outline=col_rgb, width=3)
            ym = (yt + yb) // 2
            draw_wrapped(d, cx - 40, ym - 22, lbl, get_font(17, bold=True, mono=True), col_rgb, 9, 22)

    # Animated microwave pulse wavefront sweeping left-to-right across the rails
    u = (t % 3.2) / 3.2
    wx = int(lerp(rx0, rx1, min(1.0, u / 0.78)))
    d.line((wx, py0 + 96, wx, py1 - 44), fill=AMBER, width=4)
    for ry in rail_ys:
        draw_glow_circle(img, wx, ry, 26, AMBER, 0.65)
    d = ImageDraw.Draw(img)

    # Right 3D Bloch Compass & Goal Panel
    bx0, by0, bx1, by1 = 1306, 128, W - 84, 848
    d.rounded_rectangle((bx0, by0, bx1, by1), radius=16, fill=CHIP_BG, outline=GRID_LINE, width=3)
    bcx = (bx0 + bx1) // 2
    d.text((bx0 + 32, by0 + 22), "3D BLOCH COMPASS", font=get_font(20, bold=True, mono=True), fill=CYAN)
    draw_animated_bloch_globe(img, bcx, by0 + 262, 132, lab.bloch_mode, t)
    d = ImageDraw.Draw(img)

    d.rounded_rectangle((bx0 + 28, by0 + 474, bx1 - 28, by1 - 24),
                        radius=12, fill=(12, 18, 30), outline=GREEN, width=2)
    d.text((bx0 + 44, by0 + 494), "LAB TARGET", font=get_font(17, bold=True, mono=True), fill=GREEN)
    draw_wrapped(d, bx0 + 44, by0 + 526, lab.goal_badge, get_font(25, bold=True, mono=True), TEXT_WHITE, 20, 32)
    draw_wrapped(d, bx0 + 44, by0 + 584, lab.subtitle, get_font(20), TEXT_MUTED, 30, 27)

    # Bottom Diagnostic Callout Banner
    bf = get_font(27, bold=True, mono=True)
    bb = d.textbbox((0, 0), lab.fail_banner, font=bf)
    bw_txt = bb[2] - bb[0]
    bar_x1 = W // 2 - bw_txt // 2 - 42
    bar_x2 = W // 2 + bw_txt // 2 + 42
    d.rounded_rectangle((bar_x1, 886, bar_x2, 954), radius=12, fill=(38, 20, 28), outline=lab.fail_color, width=3)
    d.text((W // 2 - bw_txt // 2, 904), lab.fail_banner, font=bf, fill=lab.fail_color)

    d.text((84, 982), "Let's look at the quantum gates and chip rules you'll use to solve this lab.",
           font=get_font(23), fill=TEXT_MUTED)
    return img.convert("RGB")


def render_scene_3_hardware(lab: LabScript, t: float, dur: float, total_prog: float) -> Image.Image:
    img = Image.new("RGBA", (W, H), BG_DARK + (255,))
    draw_cryo_chip_bg(img)
    d = ImageDraw.Draw(img)
    draw_top_chrome(d, lab, "02 / GATES & PLAIN-ENGLISH RULES", total_prog)

    d.text((96, 114), "Your Quantum Toolkit for This Lab", font=get_font(44, bold=True), fill=TEXT_WHITE)
    d.text((96, 174), lab.subtitle, font=get_font(26), fill=TEXT_MUTED)

    n = max(1, len(lab.cards))
    active_idx = min(n - 1, int((t / max(0.1, dur)) * n))
    gap = 36
    total_w = W - 192
    card_w = (total_w - gap * (n - 1)) // n
    cy0, cy1 = 246, 882

    for i, card in enumerate(lab.cards):
        cx0 = 96 + i * (card_w + gap)
        cx1 = cx0 + card_w
        is_hi = i == active_idx
        bg = (22, 32, 48) if is_hi else CARD_BG
        bd = card.accent if is_hi else GRID_LINE
        bw = 4 if is_hi else 2
        if is_hi:
            draw_glow_circle(img, (cx0 + cx1) / 2, (cy0 + cy1) / 2, 260, card.accent, 0.15)
            d = ImageDraw.Draw(img)
        d.rounded_rectangle((cx0, cy0, cx1, cy1), radius=18, fill=bg, outline=bd, width=bw)

        tf = get_font(21, bold=True, mono=True)
        tb = d.textbbox((0, 0), card.tag, font=tf)
        d.rounded_rectangle((cx0 + 28, cy0 + 28, cx0 + 56 + (tb[2] - tb[0]), cy0 + 70),
                            radius=8, fill=(12, 18, 30), outline=card.accent, width=2)
        d.text((cx0 + 42, cy0 + 36), card.tag, font=tf, fill=card.accent)

        d.text((cx0 + 28, cy0 + 98), card.title, font=get_font(33, bold=True), fill=TEXT_WHITE)
        d.line((cx0 + 28, cy0 + 154, cx1 - 28, cy0 + 154), fill=GRID_LINE, width=2)

        d.rounded_rectangle((cx0 + 26, cy0 + 178, cx1 - 26, cy0 + 292),
                            radius=12, fill=(11, 17, 27), outline=card.accent, width=2)
        d.text((cx0 + 42, cy0 + 192), "WHAT IT DOES", font=get_font(16, bold=True, mono=True), fill=card.accent)
        draw_wrapped(d, cx0 + 42, cy0 + 220, card.spec, get_font(21, bold=True), TEXT_WHITE, 30, 28)

        d.text((cx0 + 30, cy0 + 322), "IN PLAIN ENGLISH", font=get_font(17, bold=True, mono=True), fill=TEXT_MUTED)
        draw_wrapped(d, cx0 + 30, cy0 + 358, card.detail, get_font(24), TEXT_WHITE, 31, 35)

        if is_hi:
            d.rounded_rectangle((cx0 + 30, cy1 - 24, cx1 - 30, cy1 - 14), radius=5, fill=card.accent)

    d.text((96, 938), "Tip: Click '?' on any gate card or press [T] inside QC Bench to open the Plain-English Glossary.",
           font=get_font(23), fill=TEXT_MUTED)
    return img.convert("RGB")


def render_scene_4_strategy(lab: LabScript, t: float, total_prog: float) -> Image.Image:
    img = Image.new("RGBA", (W, H), BG_DARK + (255,))
    draw_cryo_chip_bg(img)
    d = ImageDraw.Draw(img)
    draw_top_chrome(d, lab, "03 / CONCEPTUAL FLOW (NO SPOILERS)", total_prog)

    d.text((96, 114), "Step-by-Step Game Plan (Left -> Right)", font=get_font(44, bold=True), fill=TEXT_WHITE)
    d.text((96, 170), "Understand the big-picture order — you choose where to place the gates on the chip!",
           font=get_font(25), fill=TEXT_MUTED)

    stages = lab.pipeline
    n = max(1, len(stages))
    pipe_y = 382
    box_w = min(310, (W - 192 - (n - 1) * 54) // n)
    box_h = 152
    total_pw = n * box_w + (n - 1) * 54
    start_x = (W - total_pw) // 2

    pulse_u = (t % 3.8) / 3.8
    pulse_x = lerp(start_x + box_w * 0.5, start_x + total_pw - box_w * 0.5, pulse_u)

    for i in range(n - 1):
        x1 = start_x + i * (box_w + 54) + box_w
        x2 = x1 + 54
        d.line((x1, pipe_y, x2, pipe_y), fill=GOLD, width=6)
        d.polygon([(x2, pipe_y), (x2 - 14, pipe_y - 9), (x2 - 14, pipe_y + 9)], fill=GOLD)

    for i, st in enumerate(stages):
        bx0 = start_x + i * (box_w + 54)
        bx1 = bx0 + box_w
        by0 = pipe_y - box_h // 2
        by1 = pipe_y + box_h // 2
        bcx = (bx0 + bx1) / 2
        lit = abs(pulse_x - bcx) < box_w * 0.65
        if lit:
            draw_glow_circle(img, bcx, pipe_y, 110, st.color, 0.28)
            d = ImageDraw.Draw(img)
        d.rounded_rectangle((bx0, by0, bx1, by1), radius=16,
                            fill=(24, 34, 52) if lit else CARD_BG,
                            outline=st.color, width=4 if lit else 2)
        lf = get_font(24, bold=True, mono=True)
        lb = d.textbbox((0, 0), st.label, font=lf)
        d.text((bcx - (lb[2] - lb[0]) / 2, by0 + 34), st.label, font=lf, fill=st.color)
        sf = get_font(20)
        sb = d.textbbox((0, 0), st.sub, font=sf)
        d.text((bcx - (sb[2] - sb[0]) / 2, by0 + 86), st.sub, font=sf, fill=TEXT_WHITE)

    stage_idx = min(n - 1, int(pulse_u * n))
    p_col = stages[stage_idx].color
    draw_glow_circle(img, pulse_x, pipe_y - box_h // 2 - 28, 28, p_col, 0.78)
    d = ImageDraw.Draw(img)
    d.ellipse((pulse_x - 10, pipe_y - box_h // 2 - 38, pulse_x + 10, pipe_y - box_h // 2 - 18), fill=p_col)
    d.ellipse((pulse_x - 4, pipe_y - box_h // 2 - 32, pulse_x + 4, pipe_y - box_h // 2 - 24), fill=TEXT_WHITE)

    d.rounded_rectangle((96, 535, W - 96, 932), radius=18, fill=CARD_BG, outline=GRID_LINE, width=2)
    d.text((136, 566), "KEY STRATEGY CHECKLIST", font=get_font(22, bold=True, mono=True), fill=GREEN)
    cur_y = 620
    for idx, bullet in enumerate(lab.strategy_bullets):
        reveal = ease_out(min(1.0, max(0.0, (t - idx * 1.1) / 0.6)))
        col = blend(GRID_LINE, TEXT_WHITE, reveal)
        bcol = blend(GRID_LINE, GREEN, reveal)
        d.rounded_rectangle((136, cur_y + 4, 174, cur_y + 42), radius=8, fill=(18, 46, 36), outline=bcol, width=2)
        d.text((149, cur_y + 9), str(idx + 1), font=get_font(24, bold=True, mono=True), fill=bcol)
        draw_wrapped(d, 198, cur_y + 6, bullet, get_font(28), col, 74, 38)
        cur_y += 96

    return img.convert("RGB")


def render_scene_5_outro(lab: LabScript, t: float, total_prog: float) -> Image.Image:
    img = Image.new("RGBA", (W, H), BG_DARK + (255,))
    draw_cryo_chip_bg(img)
    d = ImageDraw.Draw(img)
    draw_top_chrome(d, lab, "04 / YOUR TURN ON THE CHIP", total_prog)

    draw_glow_circle(img, W / 2, 420, 290, GREEN, 0.20)
    d = ImageDraw.Draw(img)

    h1 = "Ready to Wire Your Quantum Circuit?"
    f1 = get_font(64, bold=True)
    b1 = d.textbbox((0, 0), h1, font=f1)
    d.text((W // 2 - (b1[2] - b1[0]) // 2, 226), h1, font=f1, fill=TEXT_WHITE)

    tips = [
        ("PREVIEW [L]", "Watch live bars & 3D globes update", CYAN),
        ("RUN PULSE [SPACE]", "Sweep microwave pulse across rails", AMBER),
        ("STEP +10ns [.]", "Advance 1 column in slow motion", PURPLE),
    ]
    tw_box = 472
    start_x = (W - (tw_box * 3 + 56)) // 2
    for i, (k, desc, col) in enumerate(tips):
        bx0 = start_x + i * (tw_box + 28)
        d.rounded_rectangle((bx0, 370, bx0 + tw_box, 530), radius=16, fill=CARD_BG, outline=col, width=3)
        kf = get_font(28, bold=True, mono=True)
        kb = d.textbbox((0, 0), k, font=kf)
        d.text((bx0 + (tw_box - (kb[2] - kb[0])) // 2, 405), k, font=kf, fill=col)
        df = get_font(23)
        db = d.textbbox((0, 0), desc, font=df)
        d.text((bx0 + (tw_box - (db[2] - db[0])) // 2, 462), desc, font=df, fill=TEXT_MUTED)

    url_txt = "Play Free in Browser or Desktop:  skcalanderson2.github.io/qc_bench/play/"
    uf = get_font(29, bold=True, mono=True)
    ub = d.textbbox((0, 0), url_txt, font=uf)
    uw = ub[2] - ub[0]
    d.rounded_rectangle((W // 2 - uw // 2 - 40, 650, W // 2 + uw // 2 + 40, 730),
                        radius=14, fill=(18, 46, 38), outline=GREEN, width=3)
    d.text((W // 2 - uw // 2, 672), url_txt, font=uf, fill=GREEN)

    sub = f"QC Bench  •  {lab_heading_prefix(lab)}: {lab.title}  •  Aim for 3/3 Optimal Stars!"
    sf = get_font(26)
    sb = d.textbbox((0, 0), sub, font=sf)
    d.text((W // 2 - (sb[2] - sb[0]) // 2, 810), sub, font=sf, fill=TEXT_MUTED)
    return img.convert("RGB")


# --- Audio Synthesis (edge-tts), Loudness Normalization & SRT Captions ---

def fmt_srt_time(sec: float) -> str:
    ms = int(round(max(0.0, sec) * 1000))
    hh = ms // 3_600_000
    ms %= 3_600_000
    mm = ms // 60_000
    ms %= 60_000
    ss = ms // 1000
    ms %= 1000
    return f"{hh:02d}:{mm:02d}:{ss:02d},{ms:03d}"


def probe_duration(path: Path) -> float:
    out = subprocess.check_output(
        [
            "ffprobe", "-v", "error", "-show_entries", "format=duration",
            "-of", "default=noprint_wrappers=1:nokey=1", str(path),
        ],
        text=True,
    ).strip()
    return float(out)


async def synth_scene_audio(text: str, out_mp3: Path, voice: str, rate: str) -> List[Tuple[float, float, str]]:
    """Synthesizes one scene via edge-tts (with automatic retry backoff) and returns caption timings."""
    last_err: Optional[Exception] = None
    for attempt in range(6):
        try:
            comm = edge_tts.Communicate(text, voice=voice, rate=rate)
            sentence_caps: List[Tuple[float, float, str]] = []
            word_caps: List[Tuple[float, float, str]] = []
            with open(out_mp3, "wb") as fh:
                async for chunk in comm.stream():
                    if chunk["type"] == "audio":
                        fh.write(chunk["data"])
                    elif chunk["type"] == "SentenceBoundary":
                        start = chunk["offset"] / 10_000_000.0
                        dur = chunk["duration"] / 10_000_000.0
                        sentence_caps.append((start, start + dur, chunk["text"]))
                    elif chunk["type"] == "WordBoundary":
                        start = chunk["offset"] / 10_000_000.0
                        dur = chunk["duration"] / 10_000_000.0
                        word_caps.append((start, start + dur, chunk["text"]))
            if out_mp3.exists() and out_mp3.stat().st_size > 256:
                break
        except Exception as exc:
            last_err = exc
            await asyncio.sleep(1.8 * (attempt + 1))
    else:
        raise RuntimeError(f"edge-tts failed after 6 attempts: {last_err}")

    if sentence_caps:
        return sentence_caps
    if word_caps:
        # Group word boundaries into clean ~10-word readable caption chunks
        grouped: List[Tuple[float, float, str]] = []
        buf_words: List[str] = []
        chunk_start = word_caps[0][0]
        chunk_end = word_caps[0][1]
        for ws, we, wt in word_caps:
            if not buf_words:
                chunk_start = ws
            buf_words.append(wt)
            chunk_end = we
            if len(buf_words) >= 11 or wt.endswith((".", "!", "?", ";", ":")):
                grouped.append((chunk_start, chunk_end, " ".join(buf_words)))
                buf_words = []
        if buf_words:
            grouped.append((chunk_start, chunk_end, " ".join(buf_words)))
        return grouped

    dur = probe_duration(out_mp3)
    return [(0.0, dur, text)]


def generate_lab_video(lab: LabScript, out_dir: Path, voice: str, rate: str) -> Tuple[Path, Path, float]:
    out_dir.mkdir(parents=True, exist_ok=True)
    stem = f"level_{lab.num:02d}_{lab.slug}"
    out_mp4 = out_dir / f"{stem}.mp4"
    out_srt = out_dir / f"{stem}.srt"

    print(f"\n==> Generating {lab_heading_prefix(lab)}: {lab.title} (voice={voice})...", flush=True)
    with tempfile.TemporaryDirectory(prefix=f"qc_vid_{lab.num:02d}_") as tmp:
        tmp_path = Path(tmp)
        scene_wavs: List[Path] = []
        scene_durs: List[float] = []
        srt_entries: List[Tuple[float, float, str]] = []
        cursor_sec = 0.0

        for idx, line in enumerate(lab.narration):
            mp3_p = tmp_path / f"scene_{idx}.mp3"
            wav_p = tmp_path / f"scene_{idx}.wav"
            caps = asyncio.run(synth_scene_audio(line, mp3_p, voice=voice, rate=rate))
            pad_sec = SCENE_GAP_SEC if idx < len(lab.narration) - 1 else 1.2
            subprocess.run(
                [
                    "ffmpeg", "-y", "-v", "error", "-i", str(mp3_p),
                    "-af", f"apad=pad_dur={pad_sec}",
                    "-ar", "48000", "-ac", "2", str(wav_p),
                ],
                check=True,
            )
            dur = probe_duration(wav_p)
            for cs, ce, ct in caps:
                srt_entries.append((cursor_sec + cs, cursor_sec + ce, ct))
            scene_wavs.append(wav_p)
            scene_durs.append(dur)
            cursor_sec += dur

        concat_list = tmp_path / "concat.txt"
        concat_list.write_text("\n".join(f"file '{p}'" for p in scene_wavs), encoding="utf-8")
        master_wav = tmp_path / "master.wav"
        subprocess.run(
            [
                "ffmpeg", "-y", "-v", "error", "-f", "concat", "-safe", "0", "-i", str(concat_list),
                "-af", "loudnorm=I=-16:TP=-1.5:LRA=11", "-ar", "48000", "-ac", "2", str(master_wav),
            ],
            check=True,
        )
        total_dur = sum(scene_durs)

        srt_lines = [
            f"{idx}\n{fmt_srt_time(st)} --> {fmt_srt_time(en)}\n{txt}\n"
            for idx, (st, en, txt) in enumerate(srt_entries, start=1)
        ]
        out_srt.write_text("\n".join(srt_lines), encoding="utf-8")

        ffmpeg_cmd = [
            "ffmpeg", "-y", "-v", "error",
            "-f", "rawvideo", "-pix_fmt", "rgb24", "-s", f"{W}x{H}", "-r", str(FPS), "-i", "-",
            "-i", str(master_wav),
            "-c:v", "libx264", "-preset", "medium", "-crf", "18", "-pix_fmt", "yuv420p",
            "-c:a", "aac", "-b:a", "192k", "-movflags", "+faststart",
            "-shortest", str(out_mp4),
        ]
        proc = subprocess.Popen(ffmpeg_cmd, stdin=subprocess.PIPE)
        assert proc.stdin is not None

        elapsed = 0.0
        for s_idx, s_dur in enumerate(scene_durs):
            n_frames = max(1, int(round(s_dur * FPS)))
            for f in range(n_frames):
                local_t = f / FPS
                prog = (elapsed + local_t) / max(0.1, total_dur)
                if s_idx == 0:
                    frame_img = render_scene_1_intro(lab, local_t, prog)
                elif s_idx == 1:
                    frame_img = render_scene_2_problem(lab, local_t, prog)
                elif s_idx == 2:
                    frame_img = render_scene_3_hardware(lab, local_t, s_dur, prog)
                elif s_idx == 3:
                    frame_img = render_scene_4_strategy(lab, local_t, prog)
                else:
                    frame_img = render_scene_5_outro(lab, local_t, prog)
                proc.stdin.write(frame_img.tobytes())
            elapsed += s_dur

        proc.stdin.close()
        ret = proc.wait()
        if ret != 0:
            raise RuntimeError(f"ffmpeg exited with status {ret}")

    size_mb = out_mp4.stat().st_size / (1024 * 1024)
    print(f"    Saved {out_mp4.name} ({total_dur:.1f}s, {size_mb:.2f} MB) + {out_srt.name}", flush=True)
    return out_mp4, out_srt, total_dur


def write_youtube_metadata(labs: List[LabScript], out_dir: Path):
    out_dir.mkdir(parents=True, exist_ok=True)
    md_path = out_dir / "youtube_metadata.md"
    lines = [
        "# QC Bench — YouTube Lab Guide Upload Metadata (Lab 0 + Levels 1–32)",
        "",
        "Upload each `.mp4` (and attach its matching `.srt` captions in YouTube Studio), then paste each YouTube URL or 11-character ID into `docs/videos.json` (`\"0\"` through `\"32\"`) and push to `main` — both the hosted WebAssembly app and installed macOS/Windows desktop apps will automatically light up the **Watch Video Guide [V]** button with zero rebuild!",
        "",
    ]
    def yt_safe(text: str) -> str:
        # YouTube forbids literal ASCII '<' and '>' in titles and descriptions
        return text.replace("->", "→").replace("<-", "←").replace("<", "⟨").replace(">", "⟩")

    for lab in labs:
        prefix = lab_heading_prefix(lab)
        yt_title = yt_safe(f"QC Bench {prefix}: {lab.title} — {lab.subtitle}")[:100]
        lines.append(f"## {prefix}: {lab.title}")
        lines.append(f"- **Manifest Key in `docs/videos.json`:** `\"{lab.num}\"`")
        lines.append(f"- **Files:** `level_{lab.num:02d}_{lab.slug}.mp4` + `level_{lab.num:02d}_{lab.slug}.srt`")
        lines.append(f"- **YouTube Title:** `{yt_title}`")
        lines.append("- **Description:**")
        lines.append("```text")
        lines.append(yt_safe(f"Plain-English Quantum Computing Lab Guide for QC Bench {prefix}: {lab.title} (No Exact Spoilers!)."))
        lines.append("")
        lines.append(yt_safe(f"Topic: {lab.concept_tag}"))
        for b in lab.strategy_bullets:
            lines.append(yt_safe(f"• {b}"))
        lines.append("")
        lines.append("▶ Play QC Bench Free in Browser (WebAssembly): https://skcalanderson2.github.io/qc_bench/play/")
        lines.append("⬇ Download macOS Universal & Windows Desktop Apps: https://skcalanderson2.github.io/qc_bench/")
        lines.append("#QuantumComputing #Qubits #QuantumPhysics #OpenQASM #QCBench")
        lines.append("```")
        lines.append("")
    tmp_md = out_dir / f".youtube_metadata_{os.getpid()}.md.tmp"
    tmp_md.write_text("\n".join(lines), encoding="utf-8")
    os.replace(tmp_md, md_path)


def parse_level_range(spec: str) -> List[int]:
    out: List[int] = []
    for part in spec.split(","):
        part = part.strip()
        if "-" in part:
            a, b = part.split("-", 1)
            out.extend(range(int(a), int(b) + 1))
        elif part:
            out.append(int(part))
    return sorted(set(x for x in out if 0 <= x <= 32))


def main() -> int:
    parser = argparse.ArgumentParser(description="Generate QC Bench 1080p YouTube Lab Guide videos (Lab 0 - Level 32).")
    parser.add_argument("--levels", default="0,1", help="Labs to generate, e.g. '0,1', '29-32', or '0-32'")
    parser.add_argument("--voice", default="en-US-AndrewNeural", help="Microsoft Edge Neural TTS voice")
    parser.add_argument("--rate", default="+0%", help="Speech rate adjustment, e.g. '-5%' or '+5%'")
    parser.add_argument("--out", default="videos", help="Output directory (gitignored)")
    parser.add_argument("--skip-existing", action="store_true", help="Skip labs whose .mp4 already exists")
    args = parser.parse_args()

    wanted = parse_level_range(args.levels)
    if not wanted:
        print("No valid labs specified (0-32).", file=sys.stderr)
        return 1

    all_labs = build_lab_scripts()
    selected = [lab for lab in all_labs if lab.num in wanted]
    out_dir = Path(args.out)

    for lab in selected:
        out_mp4 = out_dir / f"level_{lab.num:02d}_{lab.slug}.mp4"
        if args.skip_existing and out_mp4.exists() and out_mp4.stat().st_size > 100_000:
            print(f"==> Skipping {lab_heading_prefix(lab)} (already exists: {out_mp4.name})", flush=True)
            continue
        generate_lab_video(lab, out_dir, voice=args.voice, rate=args.rate)

    write_youtube_metadata(all_labs, out_dir)
    print(f"\nDone! Metadata for all {len(all_labs)} labs written to {out_dir / 'youtube_metadata.md'}")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
