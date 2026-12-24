//! Chiptune synthesizer: renders MML songs and procedural SFX to WAV in memory.
use macroquad::audio::{load_sound_from_bytes, play_sound, set_sound_volume, stop_sound, PlaySoundParams, Sound};
use std::collections::HashMap;

pub const SR: f32 = 44100.0;

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Wave {
    Pulse(f32),
    Triangle,
    Saw,
    Sine,
    Noise,
    /// detuned saw ensemble (pads / strings)
    Ensemble,
    /// sine + filtered saw, plucky (bass guitar)
    Bass,
    /// two detuned saws with a filter swell (brass section)
    Brass,
    /// Karplus-Strong plucked string (harp / guitar)
    Harp,
    /// FM bell / celesta
    Bell,
    /// sine with breath noise (flute / ocarina)
    Flute,
    /// pulse+saw blend (synth lead)
    Lead,
}

#[derive(Clone, Copy, Debug)]
pub struct Inst {
    pub wave: Wave,
    pub attack: f32,
    pub decay: f32,
    pub sustain: f32,
    pub release: f32,
    pub vibrato: f32, // depth in semitones
    pub cutoff: f32,  // low-pass cutoff in Hz (SNES-style soft, band-limited tone)
}

/// Instruments selectable in MML with `@n`. Voiced after SNES-era sample sets:
/// soft filtered tones, plucked harps, FM bells, ensembles — all with master reverb.
pub fn instrument(n: u32) -> Inst {
    let base = Inst { wave: Wave::Pulse(0.5), attack: 0.006, decay: 0.12, sustain: 0.7, release: 0.08, vibrato: 0.0, cutoff: 3200.0 };
    match n {
        0 => Inst { wave: Wave::Pulse(0.125), cutoff: 3600.0, ..base },
        1 => Inst { wave: Wave::Pulse(0.25), cutoff: 3800.0, ..base },
        2 => Inst { wave: Wave::Pulse(0.5), cutoff: 2600.0, ..base }, // clarinet-ish
        3 => Inst { wave: Wave::Bass, attack: 0.004, decay: 0.25, sustain: 0.55, release: 0.06, cutoff: 1100.0, ..base },
        4 => Inst { wave: Wave::Noise, cutoff: 8000.0, ..base },
        5 => Inst { wave: Wave::Brass, attack: 0.03, decay: 0.2, sustain: 0.75, release: 0.12, cutoff: 2600.0, vibrato: 0.05 },
        6 => Inst { wave: Wave::Ensemble, attack: 0.25, decay: 0.4, sustain: 0.85, release: 0.5, cutoff: 1500.0, vibrato: 0.0 },
        7 => Inst { wave: Wave::Lead, attack: 0.012, decay: 0.2, sustain: 0.7, release: 0.15, vibrato: 0.2, cutoff: 3000.0 },
        8 => Inst { wave: Wave::Bell, attack: 0.001, decay: 1.2, sustain: 0.0, release: 0.4, vibrato: 0.0, cutoff: 7000.0 },
        9 => Inst { wave: Wave::Harp, attack: 0.001, decay: 0.9, sustain: 0.0, release: 0.25, vibrato: 0.0, cutoff: 5000.0 },
        10 => Inst { wave: Wave::Flute, attack: 0.06, decay: 0.2, sustain: 0.85, release: 0.15, vibrato: 0.15, cutoff: 4000.0 },
        11 => Inst { wave: Wave::Ensemble, attack: 0.12, decay: 0.3, sustain: 0.85, release: 0.35, vibrato: 0.1, cutoff: 2300.0 },
        _ => base,
    }
}

struct Rng(u32);
impl Rng {
    fn next(&mut self) -> f32 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 17;
        self.0 ^= self.0 << 5;
        (self.0 as f32 / u32::MAX as f32) * 2.0 - 1.0
    }
}

/// Polyblep-free but cheap oscillator (the per-voice low-pass tames aliasing).
fn osc(w: Wave, phase: f32, rng: &mut Rng) -> f32 {
    let p = phase.fract();
    match w {
        Wave::Pulse(d) => {
            if p < d {
                1.0
            } else {
                -1.0
            }
        }
        Wave::Triangle => {
            if p < 0.5 {
                p * 4.0 - 1.0
            } else {
                3.0 - p * 4.0
            }
        }
        Wave::Saw => p * 2.0 - 1.0,
        Wave::Sine => (p * std::f32::consts::TAU).sin(),
        Wave::Noise => rng.next(),
        _ => (p * std::f32::consts::TAU).sin(),
    }
}

fn env(inst: &Inst, t: f32, dur: f32) -> f32 {
    let a = inst.attack.max(0.0005);
    let lvl_at = |t: f32| -> f32 {
        if t < a {
            t / a
        } else if inst.sustain <= 0.0 {
            // percussive: exponential decay
            (-(t - a) / inst.decay.max(0.001) * 3.0).exp()
        } else if t < a + inst.decay {
            1.0 - (1.0 - inst.sustain) * ((t - a) / inst.decay.max(0.0001))
        } else {
            inst.sustain
        }
    };
    if t > dur {
        let r = (t - dur) / inst.release.max(0.001);
        if r >= 1.0 {
            0.0
        } else {
            lvl_at(dur) * (1.0 - r) * (1.0 - r)
        }
    } else {
        lvl_at(t)
    }
}

/// Two cascaded one-pole low-pass filters (12 dB/oct) — the soft SNES DSP tone.
struct Lp {
    a: f32,
    s1: f32,
    s2: f32,
}
impl Lp {
    fn new(cut: f32) -> Self {
        let a = 1.0 - (-std::f32::consts::TAU * cut.min(SR * 0.45) / SR).exp();
        Lp { a, s1: 0.0, s2: 0.0 }
    }
    fn set(&mut self, cut: f32) {
        self.a = 1.0 - (-std::f32::consts::TAU * cut.clamp(20.0, SR * 0.45) / SR).exp();
    }
    fn run(&mut self, x: f32) -> f32 {
        self.s1 += (x - self.s1) * self.a;
        self.s2 += (self.s1 - self.s2) * self.a;
        self.s2
    }
}

/// Render one note into the buffer.
fn render_note(buf: &mut Vec<f32>, start: usize, freq: f32, dur: f32, vol: f32, inst: &Inst, rng: &mut Rng) {
    let total = ((dur + inst.release) * SR) as usize;
    if buf.len() < start + total {
        buf.resize(start + total, 0.0);
    }
    let tau = std::f32::consts::TAU;
    let mut lp = Lp::new(inst.cutoff);
    let mut ph = [0.0f32; 3];
    let det = [1.0f32, 1.0058, 0.9945];
    // Karplus-Strong state
    let mut ks: Vec<f32> = vec![];
    let mut ks_i = 0usize;
    if inst.wave == Wave::Harp {
        let n = ((SR / freq) as usize).max(2);
        let mut prev = 0.0;
        ks = (0..n)
            .map(|_| {
                let v = rng.next();
                prev = prev * 0.5 + v * 0.5; // slightly softened excitation
                prev
            })
            .collect();
    }
    let mut breath_lp = Lp::new(1800.0);
    for i in 0..total {
        let t = i as f32 / SR;
        let vib = if inst.vibrato > 0.0 && t > 0.15 { (t * 5.5 * tau).sin() * inst.vibrato * ((t - 0.15) * 3.0).min(1.0) } else { 0.0 };
        let f = freq * 2f32.powf(vib / 12.0);
        let e = env(inst, t, dur);
        if e <= 0.0 && t > dur {
            break;
        }
        let raw = match inst.wave {
            Wave::Ensemble => {
                let mut s = 0.0;
                for k in 0..3 {
                    ph[k] += f * det[k] / SR;
                    s += ph[k].fract() * 2.0 - 1.0;
                }
                s * 0.45
            }
            Wave::Brass => {
                // filter swells open with the attack
                let open = (t / 0.08).min(1.0);
                lp.set(inst.cutoff * (0.35 + 0.65 * open) * (0.8 + 0.2 * e));
                let mut s = 0.0;
                for k in 0..2 {
                    ph[k] += f * det[k] / SR;
                    s += ph[k].fract() * 2.0 - 1.0;
                }
                s * 0.6
            }
            Wave::Bass => {
                ph[0] += f / SR;
                let p = ph[0].fract();
                let pluck = (-t * 9.0).exp();
                lp.set(inst.cutoff * (0.5 + 1.5 * pluck));
                (p * tau).sin() * 0.8 + (p * 2.0 - 1.0) * 0.45
            }
            Wave::Bell => {
                ph[0] += f / SR;
                ph[1] += f * 3.5 / SR;
                let idx = 2.6 * (-t * 3.5).exp() + 0.3;
                ((ph[0] * tau) + idx * (ph[1] * tau).sin()).sin() * 0.9 + (ph[0] * 2.0 * tau).sin() * 0.15 * (-t * 2.0).exp()
            }
            Wave::Harp => {
                let n = ks.len();
                let a = ks[ks_i];
                let b2 = ks[(ks_i + 1) % n];
                let out = a;
                ks[ks_i] = (a + b2) * 0.5 * 0.996;
                ks_i = (ks_i + 1) % n;
                out * 1.4
            }
            Wave::Flute => {
                ph[0] += f / SR;
                let p = ph[0];
                let breath = breath_lp.run(rng.next()) * 0.25 * (0.4 + 0.6 * (-t * 6.0).exp());
                (p * tau).sin() * 0.85 + (p * 2.0 * tau).sin() * 0.12 + breath
            }
            Wave::Lead => {
                ph[0] += f / SR;
                ph[1] += f * 1.003 / SR;
                let pul = if ph[0].fract() < 0.25 { 1.0 } else { -1.0 };
                pul * 0.55 + (ph[1].fract() * 2.0 - 1.0) * 0.4
            }
            w => {
                ph[0] += f / SR;
                osc(w, ph[0], rng)
            }
        };
        let s = lp.run(raw) * e * vol;
        buf[start + i] += s;
    }
}

fn render_drum(buf: &mut Vec<f32>, start: usize, kind: char, vol: f32, rng: &mut Rng) {
    let len = match kind {
        'k' => 0.18,
        's' => 0.16,
        _ => 0.05,
    };
    let total = (len * SR) as usize;
    if buf.len() < start + total {
        buf.resize(start + total, 0.0);
    }
    let mut phase = 0.0f32;
    let mut lp = 0.0f32;
    for i in 0..total {
        let t = i as f32 / SR;
        let e = (1.0 - t / len).max(0.0);
        let s = match kind {
            'k' => {
                let f = 120.0 * (1.0 - t / len).powf(3.0) + 40.0;
                phase += f / SR;
                (phase * std::f32::consts::TAU).sin() * e * e * 1.4
            }
            's' => {
                phase += 180.0 / SR;
                let n = rng.next();
                (n * 0.8 + (phase * std::f32::consts::TAU).sin() * 0.4 * e) * e * e
            }
            _ => {
                let n = rng.next();
                // crude high-pass
                let hp = n - lp;
                lp += (n - lp) * 0.3;
                hp * e * e * e * 0.6
            }
        };
        buf[start + i] += s * vol;
    }
}

fn note_semitone(c: char) -> Option<i32> {
    Some(match c {
        'c' => 0,
        'd' => 2,
        'e' => 4,
        'f' => 5,
        'g' => 7,
        'a' => 9,
        'b' => 11,
        _ => return None,
    })
}

/// Expand `[ ... ]n` repeats.
fn expand_repeats(s: &str) -> String {
    let chars: Vec<char> = s.chars().collect();
    fn go(chars: &[char], i: &mut usize, out: &mut String) {
        while *i < chars.len() {
            let c = chars[*i];
            if c == '[' {
                *i += 1;
                let mut inner = String::new();
                go(chars, i, &mut inner);
                // after ']' read count
                let mut num = String::new();
                while *i < chars.len() && chars[*i].is_ascii_digit() {
                    num.push(chars[*i]);
                    *i += 1;
                }
                let n: usize = num.parse().unwrap_or(2);
                for _ in 0..n {
                    out.push_str(&inner);
                    out.push(' ');
                }
            } else if c == ']' {
                *i += 1;
                return;
            } else {
                out.push(c);
                *i += 1;
            }
        }
    }
    let mut out = String::new();
    let mut i = 0;
    go(&chars, &mut i, &mut out);
    out
}

/// Render a single MML channel. Returns the buffer.
/// Commands: t<bpm> o<oct> < > l<len> v<0-15> @<inst> q<1-8> notes a-g (+,#,-) len dots, r rest, k/s/h drums,
/// [..]n repeats, ';' comments until end of line ignored.
pub fn render_mml(mml: &str, bpm_default: f32, chan_vol: f32, seed: u32) -> Vec<f32> {
    let cleaned: String = mml.lines().map(|l| l.split(';').next().unwrap_or("")).collect::<Vec<_>>().join(" ");
    let src = expand_repeats(&cleaned);
    let chars: Vec<char> = src.chars().collect();
    let mut buf: Vec<f32> = Vec::new();
    let mut rng = Rng(0x9e3779b9 ^ seed.wrapping_mul(7919).max(1));
    let mut i = 0;
    let mut bpm = bpm_default;
    let mut oct: i32 = 4;
    let mut deflen: f32 = 8.0;
    let mut vol: f32 = 10.0;
    let mut inst = instrument(2);
    let mut gate: f32 = 7.0;
    let mut t: f64 = 0.0; // seconds
    let read_num = |chars: &[char], i: &mut usize| -> Option<f32> {
        let mut s = String::new();
        while *i < chars.len() && (chars[*i].is_ascii_digit() || chars[*i] == '.' && s.is_empty() && false) {
            s.push(chars[*i]);
            *i += 1;
        }
        s.parse().ok()
    };
    while i < chars.len() {
        let c = chars[i].to_ascii_lowercase();
        i += 1;
        match c {
            't' => bpm = read_num(&chars, &mut i).unwrap_or(bpm),
            'o' => oct = read_num(&chars, &mut i).unwrap_or(4.0) as i32,
            '>' => oct += 1,
            '<' => oct -= 1,
            'l' => deflen = read_num(&chars, &mut i).unwrap_or(8.0),
            'v' => vol = read_num(&chars, &mut i).unwrap_or(10.0),
            '@' => inst = instrument(read_num(&chars, &mut i).unwrap_or(2.0) as u32),
            'q' => gate = read_num(&chars, &mut i).unwrap_or(7.0),
            'a'..='g' | 'r' | 'k' | 's' | 'h' => {
                let mut semi = note_semitone(c);
                // accidentals
                while i < chars.len() && (chars[i] == '+' || chars[i] == '#' || chars[i] == '-') {
                    if let Some(s) = semi.as_mut() {
                        *s += if chars[i] == '-' { -1 } else { 1 };
                    }
                    i += 1;
                }
                let len = read_num(&chars, &mut i).unwrap_or(deflen);
                let mut dur_beats = 4.0 / len;
                let mut dot = 0.5;
                while i < chars.len() && chars[i] == '.' {
                    dur_beats += 4.0 / len * dot;
                    dot *= 0.5;
                    i += 1;
                }
                // ties: '&' followed by length extends
                while i < chars.len() && chars[i] == '&' {
                    i += 1;
                    let l2 = read_num(&chars, &mut i).unwrap_or(deflen);
                    dur_beats += 4.0 / l2;
                }
                let secs = dur_beats * 60.0 / bpm;
                let start = (t * SR as f64) as usize;
                let v = vol / 15.0 * chan_vol;
                match c {
                    'r' => {}
                    'k' | 's' | 'h' => render_drum(&mut buf, start, c, v, &mut rng),
                    _ => {
                        let midi = (oct + 1) * 12 + semi.unwrap();
                        let freq = 440.0 * 2f32.powf((midi as f32 - 69.0) / 12.0);
                        render_note(&mut buf, start, freq, secs * gate / 8.0, v, &inst, &mut rng);
                    }
                }
                t += secs as f64;
            }
            _ => {}
        }
    }
    let end = (t * SR as f64) as usize;
    buf.resize(end.max(1), 0.0); // trim release tails past song end (loop point)
    buf
}

pub struct SongDef {
    pub name: &'static str,
    pub bpm: f32,
    /// (mml, volume)
    pub channels: Vec<(&'static str, f32)>,
    pub echo: f32,
}

pub fn render_song(song: &SongDef) -> Vec<f32> {
    let bufs: Vec<Vec<f32>> = song
        .channels
        .iter()
        .enumerate()
        .map(|(n, (m, v))| render_mml(m, song.bpm, *v, n as u32 + 1))
        .collect();
    let len = bufs.iter().map(|b| b.len()).max().unwrap_or(1);
    let mut out = vec![0.0f32; len];
    for b in &bufs {
        for (i, s) in b.iter().enumerate() {
            out[i] += s;
        }
    }
    // SNES-style master reverb; processed circularly so the loop point stays seamless
    let wet = 0.16 + song.echo * 0.6;
    reverb_circular(&mut out, wet);
    soft_limit(&mut out, 0.32);
    out
}

/// Schroeder/Freeverb-style mono reverb (4 damped combs + 2 allpasses).
fn reverb_circular(buf: &mut [f32], wet: f32) {
    let len = buf.len();
    if len < 4000 {
        return;
    }
    let combs = [1557usize, 1617, 1491, 1422];
    let mut cbuf: Vec<Vec<f32>> = combs.iter().map(|&n| vec![0.0; n]).collect();
    let mut cidx = [0usize; 4];
    let mut cdamp = [0.0f32; 4];
    let aps = [556usize, 441];
    let mut abuf: Vec<Vec<f32>> = aps.iter().map(|&n| vec![0.0; n]).collect();
    let mut aidx = [0usize; 2];
    let (fb, damp) = (0.80f32, 0.3f32);
    let mut out = vec![0.0f32; len];
    // two passes over the loop: first warms the tail, second is kept
    for pass in 0..2 {
        for i in 0..len {
            let x = buf[i] * 0.25;
            let mut acc = 0.0;
            for k in 0..4 {
                let y = cbuf[k][cidx[k]];
                cdamp[k] = y * (1.0 - damp) + cdamp[k] * damp;
                cbuf[k][cidx[k]] = x + cdamp[k] * fb;
                cidx[k] = (cidx[k] + 1) % combs[k];
                acc += y;
            }
            for k in 0..2 {
                let bv = abuf[k][aidx[k]];
                let y = -acc + bv;
                abuf[k][aidx[k]] = acc + bv * 0.5;
                aidx[k] = (aidx[k] + 1) % aps[k];
                acc = y;
            }
            if pass == 1 {
                out[i] = acc;
            }
        }
    }
    for i in 0..len {
        buf[i] += out[i] * wet * 2.2;
    }
}

fn soft_limit(buf: &mut [f32], gain: f32) {
    for s in buf.iter_mut() {
        *s = (*s * gain).tanh() * 0.9;
    }
}

pub fn to_wav(samples: &[f32]) -> Vec<u8> {
    let n = samples.len();
    let mut v = Vec::with_capacity(44 + n * 2);
    let data_len = (n * 2) as u32;
    v.extend_from_slice(b"RIFF");
    v.extend_from_slice(&(36 + data_len).to_le_bytes());
    v.extend_from_slice(b"WAVEfmt ");
    v.extend_from_slice(&16u32.to_le_bytes());
    v.extend_from_slice(&1u16.to_le_bytes());
    v.extend_from_slice(&1u16.to_le_bytes());
    v.extend_from_slice(&(SR as u32).to_le_bytes());
    v.extend_from_slice(&((SR as u32) * 2).to_le_bytes());
    v.extend_from_slice(&2u16.to_le_bytes());
    v.extend_from_slice(&16u16.to_le_bytes());
    v.extend_from_slice(b"data");
    v.extend_from_slice(&data_len.to_le_bytes());
    for s in samples {
        let x = (s.clamp(-1.0, 1.0) * 32767.0) as i16;
        v.extend_from_slice(&x.to_le_bytes());
    }
    v
}

// ---------------------------------------------------------------- SFX

fn sweep(f0: f32, f1: f32, dur: f32, wave: Wave, vol: f32) -> Vec<f32> {
    let n = (dur * SR) as usize;
    let mut out = vec![0.0; n];
    let mut ph = 0.0;
    let mut rng = Rng(12345);
    for (i, o) in out.iter_mut().enumerate() {
        let t = i as f32 / n as f32;
        let f = f0 * (f1 / f0).powf(t);
        ph += f / SR;
        *o = osc(wave, ph, &mut rng) * (1.0 - t).powf(1.5) * vol;
    }
    out
}

fn concat(parts: Vec<Vec<f32>>) -> Vec<f32> {
    parts.into_iter().flatten().collect()
}

fn overlay(a: Vec<f32>, b: Vec<f32>) -> Vec<f32> {
    let n = a.len().max(b.len());
    (0..n).map(|i| a.get(i).copied().unwrap_or(0.0) + b.get(i).copied().unwrap_or(0.0)).collect()
}

fn notes(seq: &[(f32, f32)], wave: Wave, vol: f32) -> Vec<f32> {
    let mut out = Vec::new();
    let inst = Inst { wave, attack: 0.002, decay: 0.05, sustain: 0.6, release: 0.04, vibrato: 0.0, cutoff: 6000.0 };
    let mut rng = Rng(777);
    let mut t = 0usize;
    for &(midi, d) in seq {
        if midi > 0.0 {
            let f = 440.0 * 2f32.powf((midi - 69.0) / 12.0);
            render_note(&mut out, t, f, d, vol, &inst, &mut rng);
        }
        t += (d * SR) as usize;
    }
    out.resize(t + (0.05 * SR) as usize, 0.0);
    out
}

fn noise_burst(dur: f32, vol: f32, lowpass: f32) -> Vec<f32> {
    let n = (dur * SR) as usize;
    let mut rng = Rng(4242);
    let mut lp = 0.0;
    (0..n)
        .map(|i| {
            let t = i as f32 / n as f32;
            lp += (rng.next() - lp) * lowpass;
            lp * (1.0 - t).powf(2.0) * vol
        })
        .collect()
}

pub fn make_sfx() -> Vec<(&'static str, Vec<f32>)> {
    vec![
        ("cursor", sweep(1400.0, 1500.0, 0.035, Wave::Pulse(0.25), 0.25)),
        ("confirm", notes(&[(84.0, 0.04), (91.0, 0.07)], Wave::Pulse(0.25), 0.25)),
        ("cancel", notes(&[(79.0, 0.04), (72.0, 0.07)], Wave::Pulse(0.25), 0.22)),
        ("buzz", sweep(140.0, 110.0, 0.15, Wave::Pulse(0.5), 0.2)),
        ("talk", sweep(900.0, 950.0, 0.02, Wave::Pulse(0.5), 0.08)),
        ("hit", overlay(noise_burst(0.14, 0.9, 0.5), sweep(300.0, 80.0, 0.12, Wave::Pulse(0.5), 0.35))),
        ("slash", overlay(noise_burst(0.18, 0.6, 0.9), sweep(2000.0, 500.0, 0.12, Wave::Saw, 0.15))),
        ("crit", concat(vec![noise_burst(0.08, 1.0, 0.7), overlay(noise_burst(0.2, 0.8, 0.4), sweep(500.0, 60.0, 0.2, Wave::Pulse(0.5), 0.4))])),
        ("miss", sweep(800.0, 1600.0, 0.12, Wave::Sine, 0.2)),
        ("shot", overlay(sweep(1800.0, 300.0, 0.15, Wave::Pulse(0.125), 0.3), noise_burst(0.08, 0.4, 0.95))),
        ("heal", notes(&[(72.0, 0.06), (76.0, 0.06), (79.0, 0.06), (84.0, 0.06), (88.0, 0.2)], Wave::Sine, 0.3)),
        ("magic", overlay(sweep(300.0, 1200.0, 0.4, Wave::Triangle, 0.35), sweep(450.0, 1800.0, 0.4, Wave::Sine, 0.2))),
        ("water", overlay(noise_burst(0.5, 0.6, 0.12), sweep(600.0, 150.0, 0.45, Wave::Sine, 0.3))),
        ("fire", noise_burst(0.55, 1.0, 0.25)),
        ("spark", concat(vec![sweep(2500.0, 900.0, 0.06, Wave::Pulse(0.125), 0.3), sweep(2400.0, 800.0, 0.06, Wave::Pulse(0.125), 0.3), sweep(2200.0, 600.0, 0.1, Wave::Pulse(0.125), 0.3)])),
        ("boom", overlay(noise_burst(0.7, 1.0, 0.08), sweep(120.0, 30.0, 0.6, Wave::Sine, 0.7))),
        ("chest", notes(&[(76.0, 0.07), (79.0, 0.07), (84.0, 0.07), (88.0, 0.25)], Wave::Pulse(0.25), 0.25)),
        ("item", notes(&[(79.0, 0.08), (84.0, 0.2)], Wave::Pulse(0.5), 0.22)),
        ("door", overlay(noise_burst(0.15, 0.5, 0.1), sweep(200.0, 150.0, 0.15, Wave::Triangle, 0.3))),
        ("step", noise_burst(0.03, 0.15, 0.2)),
        ("jump", sweep(300.0, 900.0, 0.12, Wave::Pulse(0.5), 0.2)),
        ("enemy_die", concat(vec![sweep(600.0, 100.0, 0.25, Wave::Pulse(0.25), 0.3), noise_burst(0.2, 0.3, 0.3)])),
        ("levelup", notes(&[(72.0, 0.08), (76.0, 0.08), (79.0, 0.08), (84.0, 0.08), (79.0, 0.08), (84.0, 0.08), (88.0, 0.35)], Wave::Pulse(0.25), 0.25)),
        ("save", notes(&[(84.0, 0.1), (79.0, 0.1), (88.0, 0.1), (91.0, 0.3)], Wave::Sine, 0.3)),
        ("bell", {
            let mut out = Vec::new();
            let mut rng = Rng(1);
            let inst = Inst { wave: Wave::Sine, attack: 0.002, decay: 3.0, sustain: 0.0, release: 0.5, vibrato: 0.0, cutoff: 6000.0 };
            for (f, v) in [(196.0, 0.5), (392.0 * 1.19, 0.25), (196.0 * 2.76, 0.2), (98.0, 0.35), (196.0 * 5.4, 0.08)] {
                render_note(&mut out, 0, f, 3.0, v, &inst, &mut rng);
            }
            out
        }),
        ("rift", overlay(sweep(80.0, 900.0, 1.6, Wave::Saw, 0.15), overlay(sweep(900.0, 60.0, 1.6, Wave::Sine, 0.3), noise_burst(1.6, 0.25, 0.05)))),
        ("rumble", noise_burst(1.2, 1.0, 0.03)),
        ("buff", notes(&[(67.0, 0.05), (71.0, 0.05), (74.0, 0.05), (79.0, 0.15)], Wave::Triangle, 0.35)),
        ("poison", sweep(400.0, 200.0, 0.3, Wave::Pulse(0.125), 0.2)),
        ("inn", notes(&[(72.0, 0.25), (76.0, 0.25), (79.0, 0.25), (77.0, 0.25), (76.0, 0.25), (74.0, 0.25), (72.0, 0.6)], Wave::Triangle, 0.35)),
        ("roar", overlay(noise_burst(1.0, 0.8, 0.06), sweep(90.0, 50.0, 1.0, Wave::Saw, 0.4))),
        ("splash", noise_burst(0.4, 0.7, 0.2)),
    ]
}

/// Songs kept in memory at once (about 5 MB each).
const MAX_SONGS: usize = 8;
/// Songs that can be needed at any moment, so they are never dropped once rendered.
const KEEP: [&str; 3] = ["battle", "boss", "victory"];

/// The background thread that renders songs on request.
struct Renderer {
    want: std::sync::mpsc::Sender<String>,
    /// (name, WAV bytes)
    done: std::sync::mpsc::Receiver<(String, Vec<u8>)>,
}

struct Track {
    sound: Sound,
    last_used: u64,
}

pub struct Audio {
    songs: HashMap<String, Track>,
    sfx: HashMap<String, Sound>,
    pub current: Option<String>,
    pub music_vol: f32,
    pub sfx_vol: f32,
    pub enabled: bool,
    renderer: Option<Renderer>,
    /// asked for, not rendered yet
    requested: std::collections::HashSet<String>,
    clock: u64,
}

impl Audio {
    pub fn empty() -> Self {
        Audio { songs: HashMap::new(), sfx: HashMap::new(), current: None, music_vol: 0.7, sfx_vol: 0.8, enabled: true, renderer: None, requested: Default::default(), clock: 0 }
    }

    /// Start the thread that renders `songs` when they are first needed. Rendering everything up
    /// front would hold the whole soundtrack (over 120 MB) in memory; call `poll_pending` every frame
    /// to pick up finished songs.
    pub fn start_renderer(&mut self, songs: Vec<SongDef>) {
        let (want, wanted) = std::sync::mpsc::channel::<String>();
        let (tx, done) = std::sync::mpsc::channel();
        std::thread::spawn(move || {
            for name in wanted {
                let wav = songs.iter().find(|s| s.name == name).map(|s| to_wav(&render_song(s))).unwrap_or_default();
                if tx.send((name, wav)).is_err() {
                    break;
                }
            }
        });
        self.renderer = Some(Renderer { want, done });
        self.prefetch(KEEP);
    }

    /// Render songs that will probably be needed soon.
    pub fn prefetch<'a>(&mut self, names: impl IntoIterator<Item = &'a str>) {
        let Some(r) = &self.renderer else { return };
        for name in names {
            self.clock += 1;
            if let Some(t) = self.songs.get_mut(name) {
                t.last_used = self.clock;
            } else if self.requested.insert(name.to_string()) {
                let _ = r.want.send(name.to_string());
            }
        }
    }

    /// Install at most one finished song per frame; starts it if it is the current music.
    pub async fn poll_pending(&mut self) {
        let Some((name, wav)) = self.renderer.as_ref().and_then(|r| r.done.try_recv().ok()) else { return };
        self.requested.remove(&name);
        self.add_song(&name, &wav).await;
        if self.current.as_deref() == Some(name.as_str()) {
            if let Some(t) = self.songs.get(&name) {
                play_sound(&t.sound, PlaySoundParams { looped: true, volume: self.music_vol });
            }
        }
        let names: Vec<(&str, u64)> = self.songs.iter().map(|(n, t)| (n.as_str(), t.last_used)).collect();
        for old in songs_to_drop(&names, self.current.as_deref()) {
            self.songs.remove(&old);
        }
    }

    pub async fn add_song(&mut self, name: &str, wav: &[u8]) {
        if let Ok(sound) = load_sound_from_bytes(wav).await {
            self.clock += 1;
            self.songs.insert(name.to_string(), Track { sound, last_used: self.clock });
        }
    }

    pub async fn add_sfx(&mut self, name: &str, samples: &[f32]) {
        if let Ok(s) = load_sound_from_bytes(&to_wav(samples)).await {
            self.sfx.insert(name.to_string(), s);
        }
    }

    pub fn play_music(&mut self, name: &str) {
        if self.current.as_deref() == Some(name) {
            return;
        }
        self.stop_music();
        self.current = Some(name.to_string());
        if !self.enabled {
            return;
        }
        // not rendered yet: `poll_pending` starts it when it arrives
        self.prefetch([name]);
        if let Some(t) = self.songs.get(name) {
            play_sound(&t.sound, PlaySoundParams { looped: true, volume: self.music_vol });
        }
    }

    pub fn stop_music(&mut self) {
        if let Some(t) = self.current.take().and_then(|c| self.songs.get(&c)) {
            stop_sound(&t.sound);
        }
    }

    pub fn set_music_volume(&mut self, v: f32) {
        self.music_vol = v;
        if let Some(c) = &self.current {
            if let Some(s) = self.songs.get(c) {
                set_sound_volume(&s.sound, v);
            }
        }
    }

    pub fn sfx(&self, name: &str) {
        if !self.enabled {
            return;
        }
        if let Some(s) = self.sfx.get(name) {
            play_sound(s, PlaySoundParams { looped: false, volume: self.sfx_vol });
        }
    }
}

/// Least recently used songs beyond `MAX_SONGS`, never the current one or those in `KEEP`.
fn songs_to_drop(songs: &[(&str, u64)], current: Option<&str>) -> Vec<String> {
    let mut old: Vec<_> = songs.iter().filter(|(n, _)| Some(*n) != current && !KEEP.contains(n)).collect();
    old.sort_by_key(|(_, used)| *used);
    old.iter().take(songs.len().saturating_sub(MAX_SONGS)).map(|(n, _)| n.to_string()).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn drops_the_least_recently_used_songs() {
        let songs = [("battle", 1), ("boss", 2), ("victory", 3), ("title", 4), ("field", 5), ("caves", 6), ("past", 7), ("sela", 8), ("rift", 9), ("shrine", 10)];
        assert_eq!(songs_to_drop(&songs, Some("title")), ["field", "caves"]);
        assert!(songs_to_drop(&songs[..8], None).is_empty());
    }
}
