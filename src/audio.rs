//! Procedural 44.1 kHz PCM audio synthesizer for QC Bench.
//! Zero external audio assets: synthesizes 15 cryogenic & microwave waveforms in pure Rust
//! and plays them via rodio (native desktop) or Safari-safe Web Audio API (WebAssembly).

use crate::sim::SfxEvent;
use rand::rngs::StdRng;
use rand::{Rng, SeedableRng};
use std::collections::HashMap;
use std::f32::consts::TAU;

const SAMPLE_RATE: u32 = 44_100;

fn envelope(t: f32, dur: f32, attack: f32, release: f32) -> f32 {
    if t < attack && attack > 0.0 {
        return t / attack;
    }
    let rem = dur - t;
    if rem < release && release > 0.0 {
        return (rem / release).max(0.0);
    }
    1.0
}

fn synth(duration_s: f32, volume: f32, f: impl Fn(f32, f32) -> f32) -> Vec<f32> {
    let n = ((duration_s * SAMPLE_RATE as f32) as usize).max(1);
    let mut out = Vec::with_capacity(n);
    for i in 0..n {
        let t = i as f32 / SAMPLE_RATE as f32;
        out.push((f(t, duration_s) * volume).clamp(-1.0, 1.0));
    }
    out
}

fn build_all_waveforms() -> HashMap<SfxEvent, Vec<f32>> {
    let mut rng = StdRng::seed_from_u64(4096);
    let noise_len = (0.16 * SAMPLE_RATE as f32) as usize + 4;
    let noise_table: Vec<f32> = (0..noise_len).map(|_| rng.gen_range(-1.0..1.0)).collect();

    let mut m = HashMap::new();
    m.insert(
        SfxEvent::Place,
        synth(0.055, 0.27, |t, d| {
            let env = (-t * 68.0).exp() * envelope(t, d, 0.002, 0.015);
            env * (0.72 * (TAU * 840.0 * t).sin() + 0.28 * (TAU * 1680.0 * t).sin())
        }),
    );
    m.insert(
        SfxEvent::Remove,
        synth(0.060, 0.24, |t, d| {
            let env = (-t * 55.0).exp() * envelope(t, d, 0.002, 0.02);
            let freq = 520.0 - 180.0 * (t / d);
            env * (TAU * freq * t).sin()
        }),
    );
    m.insert(
        SfxEvent::Select,
        synth(0.032, 0.16, |t, d| {
            let env = (-t * 95.0).exp() * envelope(t, d, 0.001, 0.01);
            env * (TAU * 1180.0 * t).sin()
        }),
    );
    m.insert(
        SfxEvent::Fire,
        synth(0.145, 0.26, |t, d| {
            let env = (-t * 14.0).exp() * envelope(t, d, 0.003, 0.04);
            let phase = TAU * (440.0 * t + (960.0 / 18.0) * (1.0 - (-18.0 * t).exp()));
            env * (0.8 * phase.sin() + 0.2 * (phase * 2.0).sin())
        }),
    );
    m.insert(
        SfxEvent::Gate1Q,
        synth(0.075, 0.22, |t, d| {
            let env = (-t * 36.0).exp() * envelope(t, d, 0.002, 0.02);
            env * (0.75 * (TAU * 660.0 * t).sin() + 0.25 * (TAU * 990.0 * t).sin())
        }),
    );
    m.insert(
        SfxEvent::Entangle,
        synth(0.190, 0.25, |t, d| {
            let env = envelope(t, d, 0.008, 0.08) * (-t * 6.5).exp();
            let p = t / d;
            env * (0.52 * (TAU * (440.0 + 220.0 * p) * t).sin()
                + 0.48 * (TAU * (659.25 + 330.0 * p) * t).sin())
        }),
    );
    m.insert(
        SfxEvent::Phase,
        synth(0.090, 0.21, |t, d| {
            let env = (-t * 30.0).exp() * envelope(t, d, 0.002, 0.025);
            let f = 1320.0 + 440.0 * (t / d);
            env * (TAU * f * t).sin()
        }),
    );
    m.insert(
        SfxEvent::Swap,
        synth(0.110, 0.22, |t, d| {
            let p1 = (-((t - 0.025) / 0.014).powi(2)).exp();
            let p2 = (-((t - 0.070) / 0.014).powi(2)).exp();
            let _ = d;
            p1 * (TAU * 720.0 * t).sin() + p2 * (TAU * 1080.0 * t).sin()
        }),
    );
    m.insert(
        SfxEvent::Echo,
        synth(0.160, 0.24, |t, d| {
            let env = envelope(t, d, 0.006, 0.06) * (-t * 9.0).exp();
            env * (0.6 * (TAU * 784.0 * t).sin() + 0.4 * (TAU * 1568.0 * t).sin())
        }),
    );
    m.insert(
        SfxEvent::Readout,
        synth(0.130, 0.23, |t, d| {
            let click = (-t * 130.0).exp() * (TAU * 2400.0 * t).sin() * 0.45;
            let env = envelope(t, d, 0.004, 0.05) * (-t * 12.0).exp();
            click + env * 0.55 * (TAU * 880.0 * t).sin()
        }),
    );
    m.insert(
        SfxEvent::Oracle,
        synth(0.200, 0.25, |t, d| {
            let env = envelope(t, d, 0.01, 0.08) * (-t * 6.0).exp();
            env * (0.45 * (TAU * 392.0 * t).sin()
                + 0.35 * (TAU * 587.33 * t).sin()
                + 0.20 * (TAU * 1174.66 * t).sin())
        }),
    );
    m.insert(
        SfxEvent::Hazard,
        synth(0.115, 0.22, |t, d| {
            let env = envelope(t, d, 0.004, 0.04) * (-t * 18.0).exp();
            let idx = ((t * SAMPLE_RATE as f32) as usize).min(noise_table.len() - 1);
            let f = 240.0 + 75.0 * (TAU * 42.0 * t).sin();
            env * (0.7 * (TAU * f * t).sin() + 0.3 * noise_table[idx])
        }),
    );
    m.insert(
        SfxEvent::Success,
        synth(0.390, 0.29, |t, d| {
            let env = envelope(t, d, 0.01, 0.16) * (-t * 4.2).exp();
            env * (0.40 * (TAU * 523.25 * t).sin()
                + 0.32 * (TAU * 659.25 * t).sin()
                + 0.28 * (TAU * 783.99 * t).sin())
        }),
    );
    m.insert(
        SfxEvent::ThreeStar,
        synth(0.500, 0.30, |t, d| {
            let env = envelope(t, d, 0.012, 0.22) * (-t * 3.3).exp();
            let shimmer = 1.0 + 0.08 * (TAU * 8.0 * t).sin();
            let chord = 0.32 * (TAU * 523.25 * t).sin()
                + 0.26 * (TAU * 659.25 * t).sin()
                + 0.24 * (TAU * 783.99 * t).sin()
                + 0.18 * (TAU * 1046.50 * t).sin();
            env * shimmer * chord
        }),
    );
    m.insert(
        SfxEvent::Fail,
        synth(0.240, 0.28, |t, d| {
            let env = envelope(t, d, 0.006, 0.08) * (-t * 5.0).exp();
            let s1 = (TAU * 148.0 * t).sin() + 0.35 * (TAU * 444.0 * t).sin();
            let s2 = (TAU * 156.0 * t).sin() + 0.25 * (TAU * 468.0 * t).sin();
            env * 0.45 * (s1 + s2)
        }),
    );
    m
}

#[cfg(not(target_arch = "wasm32"))]
pub struct SoundEngine {
    _stream: Option<rodio::OutputStream>,
    handle: Option<rodio::OutputStreamHandle>,
    sounds: HashMap<SfxEvent, Vec<f32>>,
    pub muted: bool,
}

#[cfg(not(target_arch = "wasm32"))]
impl SoundEngine {
    pub fn new(muted: bool) -> Self {
        let (stream, handle) = match rodio::OutputStream::try_default() {
            Ok((s, h)) => (Some(s), Some(h)),
            Err(_) => (None, None),
        };
        Self {
            _stream: stream,
            handle,
            sounds: build_all_waveforms(),
            muted,
        }
    }

    pub fn is_active(&self) -> bool {
        self.handle.is_some() && !self.muted
    }

    pub fn toggle_mute(&mut self) {
        self.muted = !self.muted;
        if !self.muted {
            self.play(SfxEvent::Select);
        }
    }

    pub fn play(&mut self, ev: SfxEvent) {
        if self.muted {
            return;
        }
        if let (Some(h), Some(samples)) = (&self.handle, self.sounds.get(&ev)) {
            let src = rodio::buffer::SamplesBuffer::new(1, SAMPLE_RATE, samples.clone());
            let _ = h.play_raw(src);
        }
    }
}

#[cfg(target_arch = "wasm32")]
mod wasm_audio_bridge {
    use wasm_bindgen::prelude::*;

    #[wasm_bindgen(inline_js = r#"
let audioCtx = null;
let masterGain = null;
const bufferCache = new Map();
let listenersInstalled = false;

function ensureCtx() {
    if (!audioCtx) {
        const Ctor = window.AudioContext || window.webkitAudioContext;
        if (!Ctor) return null;
        try {
            audioCtx = new Ctor();
            masterGain = audioCtx.createGain();
            masterGain.gain.value = 1.0;
            masterGain.connect(audioCtx.destination);
        } catch (e) {
            console.warn("QC Bench Web Audio init failed:", e);
            return null;
        }
    }
    return audioCtx;
}

function unlockFromGesture() {
    const ctx = ensureCtx();
    if (!ctx) return;
    if (ctx.state !== "running") {
        try {
            const p = ctx.resume();
            if (p && typeof p.catch === "function") p.catch(() => {});
        } catch (_) {}
        try {
            const silent = ctx.createBuffer(1, 1, 22050);
            const src = ctx.createBufferSource();
            src.buffer = silent;
            src.connect(masterGain || ctx.destination);
            src.start(0);
        } catch (_) {}
    }
}

export function qc_audio_install_unlock() {
    if (listenersInstalled || typeof window === "undefined") return;
    listenersInstalled = true;
    const events = [
        "pointerdown",
        "pointerup",
        "mousedown",
        "mouseup",
        "click",
        "touchstart",
        "touchend",
        "keydown",
    ];
    for (const ev of events) {
        window.addEventListener(ev, unlockFromGesture, { capture: true, passive: true });
    }
}

export function qc_audio_play_pcm(id, samples, sampleRate) {
    const ctx = ensureCtx();
    if (!ctx) return;

    let buf = bufferCache.get(id);
    if (!buf) {
        try {
            const pcm = new Float32Array(samples);
            buf = ctx.createBuffer(1, pcm.length, sampleRate);
            buf.getChannelData(0).set(pcm);
            bufferCache.set(id, buf);
        } catch (e) {
            console.warn("QC Bench AudioBuffer creation failed:", e);
            return;
        }
    }

    const trigger = () => {
        try {
            const src = ctx.createBufferSource();
            src.buffer = buf;
            src.connect(masterGain || ctx.destination);
            src.start(0);
        } catch (_) {}
    };

    if (ctx.state === "running") {
        trigger();
    } else {
        try {
            const p = ctx.resume();
            if (p && typeof p.then === "function") {
                p.then(trigger).catch(() => {});
            } else {
                trigger();
            }
        } catch (_) {}
    }
}
"#)]
    extern "C" {
        pub fn qc_audio_install_unlock();
        pub fn qc_audio_play_pcm(id: u8, samples: &[f32], sample_rate: f32);
    }
}

#[cfg(target_arch = "wasm32")]
pub struct SoundEngine {
    sounds: HashMap<SfxEvent, Vec<f32>>,
    pub muted: bool,
}

#[cfg(target_arch = "wasm32")]
impl SoundEngine {
    pub fn new(muted: bool) -> Self {
        wasm_audio_bridge::qc_audio_install_unlock();
        Self {
            sounds: build_all_waveforms(),
            muted,
        }
    }

    pub fn is_active(&self) -> bool {
        !self.muted
    }

    pub fn toggle_mute(&mut self) {
        self.muted = !self.muted;
        if !self.muted {
            self.play(SfxEvent::Select);
        }
    }

    pub fn play(&mut self, ev: SfxEvent) {
        if self.muted {
            return;
        }
        if let Some(samples) = self.sounds.get(&ev) {
            wasm_audio_bridge::qc_audio_play_pcm(ev as u8, samples, SAMPLE_RATE as f32);
        }
    }
}
