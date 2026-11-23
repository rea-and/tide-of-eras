//! The soundtrack of Tide of Eras: all songs as MML for the chiptune synth in `audio.rs`.
//!
//! Melodies are written by hand (one `|` per bar; the MML parser ignores `|`).
//! Accompaniment (arpeggios, bass, pads) is generated from chord progressions by the
//! small helpers below, which guarantees it lines up exactly with the harmony.
//! Every channel of a song has exactly the same length, so the songs loop seamlessly.
//!
//! `songs()` builds the MML strings once (they are leaked to get `&'static str`),
//! so call it once at load time.
use crate::engine::audio::SongDef;

// ------------------------------------------------------------------ helpers

fn leak(s: String) -> &'static str {
    Box::leak(s.into_boxed_str())
}

const NAMES: [&str; 12] = ["c", "c+", "d", "d+", "e", "f", "f+", "g", "g+", "a", "a+", "b"];

/// MIDI note -> "o4c" style MML.
fn nm(midi: i32) -> String {
    format!("o{}{}", midi / 12 - 1, NAMES[(midi % 12) as usize])
}

/// Beats -> MML length (with ties), e.g. 3.0 -> "2.", 6.0 -> "1&2".
fn len_str(beats: f32) -> String {
    const FIRST: [(f32, &str); 9] =
        [(4.0, "1"), (3.0, "2."), (2.0, "2"), (1.5, "4."), (1.0, "4"), (0.75, "8."), (0.5, "8"), (0.25, "16"), (0.125, "32")];
    const REST: [(f32, &str); 6] = [(4.0, "1"), (2.0, "2"), (1.0, "4"), (0.5, "8"), (0.25, "16"), (0.125, "32")];
    let mut rem = beats;
    let mut parts: Vec<&str> = Vec::new();
    for (b, s) in FIRST {
        if rem + 1e-4 >= b {
            parts.push(s);
            rem -= b;
            break;
        }
    }
    while rem > 1e-4 {
        let before = parts.len();
        for (b, s) in REST {
            if rem + 1e-4 >= b {
                parts.push(s);
                rem -= b;
                break;
            }
        }
        if parts.len() == before {
            break;
        }
    }
    parts.join("&")
}

struct Chord {
    pcs: Vec<i32>,
    root: i32,
    bass: i32,
    third: i32,
    fifth: i32,
    beats: f32,
}

fn parse_pc(s: &[u8]) -> (i32, usize) {
    let base = match s[0] {
        b'C' => 0,
        b'D' => 2,
        b'E' => 4,
        b'F' => 5,
        b'G' => 7,
        b'A' => 9,
        b'B' => 11,
        _ => 0,
    };
    match s.get(1) {
        Some(b'#') => ((base + 1) % 12, 2),
        Some(b'b') => ((base + 11) % 12, 2),
        _ => (base, 1),
    }
}

/// Parse "D Bm G:2 A/C#:2 ..." (optional `:beats`, default one bar).
fn parse_prog(prog: &str, bar: f32) -> Vec<Chord> {
    prog.split_whitespace()
        .filter(|t| *t != "|")
        .map(|tok| {
            let (name, beats) = match tok.split_once(':') {
                Some((n, b)) => (n, b.parse::<f32>().unwrap_or(bar)),
                None => (tok, bar),
            };
            let (main, slash) = match name.split_once('/') {
                Some((m, s)) => (m, Some(s)),
                None => (name, None),
            };
            let bytes = main.as_bytes();
            let (root, used) = parse_pc(bytes);
            let qual = &main[used..];
            let iv: &[i32] = match qual {
                "" => &[0, 4, 7],
                "m" => &[0, 3, 7],
                "7" => &[0, 4, 7, 10],
                "m7" => &[0, 3, 7, 10],
                "maj7" => &[0, 4, 7, 11],
                "dim" => &[0, 3, 6],
                "dim7" => &[0, 3, 6, 9],
                "m7b5" => &[0, 3, 6, 10],
                "sus4" => &[0, 5, 7],
                "sus2" => &[0, 2, 7],
                "aug" => &[0, 4, 8],
                "5" => &[0, 7],
                "add9" => &[0, 2, 4, 7],
                "6" => &[0, 4, 7, 9],
                "m6" => &[0, 3, 7, 9],
                _ => &[0, 4, 7],
            };
            let bass = slash.map(|s| parse_pc(s.as_bytes()).0).unwrap_or(root);
            let third = if iv.len() > 2 { iv[1] } else { 7 };
            let fifth = if iv.contains(&7) { 7 } else { *iv.get(2).unwrap_or(&7) };
            Chord { pcs: iv.iter().map(|i| (root + i) % 12).collect(), root, bass, third, fifth, beats }
        })
        .collect()
}

/// Chord tones (ascending) from `base` upward.
fn tones(c: &Chord, base: i32) -> Vec<i32> {
    (base..base + 60).filter(|m| c.pcs.contains(&(m % 12))).collect()
}

/// Pattern over chord tones: steps are (tone index from `base` upward, beats); -1 = rest.
/// The step list restarts on every chord and is cut to fit the chord length.
fn pat(prog: &str, bar: f32, base: i32, steps: &[(i32, f32)]) -> String {
    let mut out = String::new();
    for c in parse_prog(prog, bar) {
        let tn = tones(&c, base);
        let mut t = 0.0;
        let mut i = 0;
        while t < c.beats - 1e-4 {
            let (idx, d) = steps[i % steps.len()];
            let d = d.min(c.beats - t);
            if idx < 0 {
                out += &format!("r{} ", len_str(d));
            } else {
                out += &format!("{}{} ", nm(tn[idx as usize]), len_str(d));
            }
            t += d;
            i += 1;
        }
    }
    out
}

/// Same as `pat` with every step `len` beats long.
fn arp(prog: &str, bar: f32, base: i32, len: f32, idx: &[i32]) -> String {
    let steps: Vec<(i32, f32)> = idx.iter().map(|&i| (i, len)).collect();
    pat(prog, bar, base, &steps)
}

/// Bass line: step codes 0 = bass root, 1 = third, 2 = fifth, 3 = octave, 4 = fifth below, -1 = rest.
fn bass(prog: &str, bar: f32, base: i32, steps: &[(i32, f32)]) -> String {
    let mut out = String::new();
    for c in parse_prog(prog, bar) {
        let r = (base..base + 12).find(|m| m % 12 == c.bass).unwrap();
        let above = |iv: i32| r + (c.root + iv - c.bass).rem_euclid(12);
        let mut t = 0.0;
        let mut i = 0;
        while t < c.beats - 1e-4 {
            let (code, d) = steps[i % steps.len()];
            let d = d.min(c.beats - t);
            let n = match code {
                0 => Some(r),
                1 => Some(above(c.third)),
                2 => Some(above(c.fifth)),
                3 => Some(r + 12),
                4 => Some(above(c.fifth) - 12),
                _ => None,
            };
            match n {
                Some(m) => out += &format!("{}{} ", nm(m), len_str(d)),
                None => out += &format!("r{} ", len_str(d)),
            }
            t += d;
            i += 1;
        }
    }
    out
}

fn cat(parts: &[&str]) -> &'static str {
    leak(parts.join(" "))
}

/// "Reversed" swell: on every other chord, a 16th-note tremolo that crescendos into the downbeat
/// and cuts off — like a tape played backwards. Other chords rest.
fn swell(prog: &str, bar: f32, base: i32, idx: usize) -> String {
    let mut out = String::new();
    for (i, c) in parse_prog(prog, bar).iter().enumerate() {
        if i % 2 == 0 || c.beats < 2.0 {
            out += &format!("r{} ", len_str(c.beats));
            continue;
        }
        if c.beats > 2.0 {
            out += &format!("r{} ", len_str(c.beats - 2.0));
        }
        let n = nm(tones(c, base)[idx]);
        for k in 0..8 {
            out += &format!("v{} {}16 ", 1 + k, n);
        }
    }
    out
}

const FILL4: &str = "v11 k8 v10 s8 s8 v11 k8 v9 s16 s16 s16 s16 v11 s8 s8";

// ------------------------------------------------------------------ songs

pub fn songs() -> Vec<SongDef> {
    vec![
        title(),
        lighthouse(),
        saltmere(),
        field(),
        battle(),
        boss(),
        victory(),
        past(),
        kelpwood(),
        caves(),
        shrine(),
        rift(),
        sela(),
        ending(),
        gameover(),
        ember_town(),
        ember_field(),
        ember_cave(),
        frost_town(),
        frost_field(),
        frost_cave(),
        hollow(),
        spire(),
        vesper(),
        final_boss(),
        finale(),
    ]
}

/// Main theme. D major with a mixolydian bVII; bell motif d-a-g-a-f# is the game's signature.
fn title() -> SongDef {
    let intro = "D C G A";
    let a = "D Bm G A D C G A";
    let b = "Em F#m G D/F# Em Bm C A";
    let a2 = "D Bm G A D C G:2 A:2 D";
    let outro = "Bm G C A";
    let all = format!("{intro} {a} {b} {a2} {outro}");
    let head = "o5 a2 f+4. e8 | d4 e8 f+8 b2 | a4. g8 f+8 g8 e4 | e2&8 r8 c+8 e8 | o5 a2 o6 d4. o5 a8 |";
    let lead = leak(format!(
        "@8 v11 q8 o5 d4 a4 g8 a8 f+4 | e4 g4 o6 c4 o5 g4 | d4 b4 a8 b8 g4 | c+4 e4 a2 |
        @7 v12 q7 {head}
        o5 g4 e8 g8 o6 c4. o5 b8 | b4. a8 g4 a8 b8 | a2&8 g8 f+8 e8 |
        o5 g4. a8 b2 | a4. b8 o6 c+2 | o5 b4. o6 c+8 d2 | o6 d4 c+8 o5 b8 a2 |
        o5 g4. a8 b2 | b4 a8 g8 f+2 | e4 g4 o6 c4. d8 | o6 c+2&8 o5 b8 a8 g8 |
        {head}
        o5 g4 e8 g8 o6 c4. o5 b8 | o5 b4 o6 d4 c+4 e4 | o6 d1 |
        @8 v10 q8 o5 d4 b4 a8 b8 f+4 | o5 b4 g4 d4 g4 | o5 e4 g4 o6 c4 o5 g4 | c+4 e4 a2 |"
    ));
    let strings = cat(&["@11 v7 q8", &pat(&all, 4.0, 62, &[(0, 2.0), (1, 2.0)])]);
    let arps = cat(&["@9 v7", &arp(&all, 4.0, 59, 0.25, &[0, 1, 2, 3, 4, 3, 2, 1])]);
    let rest = format!("{a} {b} {a2} {outro}");
    let bassline = cat(&[
        "@3 v12 q6",
        &bass(intro, 4.0, 36, &[(0, 4.0)]),
        &bass(&rest, 4.0, 36, &[(0, 1.5), (0, 0.5), (2, 1.0), (3, 1.0)]),
    ]);
    let drums = leak(format!(
        "r1 r1 r1 r2 v8 s16 s16 s16 s16 v10 s8 s8
        [v11 k4 v6 h8 h8 v10 s4 v6 h8 v11 k8]7 {FILL4}
        [v11 k4 v6 h8 v11 k8 v10 s4 v6 h8 h8]7 {FILL4}
        [v11 k8 v6 h8 h8 v11 k8 v10 s4 v6 h8 h8]7 {FILL4}
        [v10 k2 v8 s2]3 v10 k4 v8 s8 s8 s16 s16 s16 s16 s4"
    ));
    SongDef {
        name: "title",
        bpm: 112.0,
        channels: vec![(lead, 0.75), (strings, 0.4), (arps, 0.45), (bassline, 0.8), (drums, 0.6)],
        echo: 0.12,
    }
}

/// Wren's home: a gentle F major waltz with a lonely relative-minor middle.
fn lighthouse() -> SongDef {
    let intro = "F Dm Bb C";
    let a = "F Am Bb F Dm Gm C C7";
    let a2 = "F Am Bb Gm F Dm Gm:2 C:1 F";
    let b = "Dm Am Bb F Gm Dm E7 A";
    let tag = "Bb Gm C C";
    let all = format!("{intro} {a} {a2} {b} {tag}");
    let lead = "@8 v10 q8 o6 c2. | o5 a2. | o6 d2 c4 | o5 g2. |
        @7 v11 q7 o5 c4 f4 g4 | a2 g8 e8 | d4 f4 b-4 | a2. | a4 b-8 a8 f4 | g2 b-4 | a8 g8 e4 c4 | g4. f8 e8 d8 |
        o5 c4 f4 g4 | a2 o6 c4 | d4 c4 o5 b-4 | a4. g8 f4 | a4 f4 c4 | d4 f4 a4 | g4 b-8 a8 g8 e8 | f2. |
        o5 f4 a4 o6 d4 | c4. o5 b8 a4 | b-2 f4 | a2. | g4 b-4 o6 d4 | c4. o5 b-8 a4 | g+4 b4 o6 d4 | c+2. |
        o6 d2. | d4 c4 o5 b-4 | g2 e4 | r2. |";
    let harp = cat(&["@8 v9", &arp(&all, 3.0, 60, 0.5, &[0, 1, 2, 3, 2, 1])]);
    let bassline = cat(&["@3 v11 q7", &bass(&all, 3.0, 38, &[(0, 2.0), (2, 1.0)])]);
    let pad = cat(&["@6 v8 q8 [r2.]12", &pat(&format!("{a2} {b} {tag}"), 3.0, 65, &[(1, 3.0)])]);
    SongDef {
        name: "lighthouse",
        bpm: 88.0,
        channels: vec![(lead, 0.65), (harp, 0.55), (bassline, 0.7), (pad, 0.5)],
        echo: 0.15,
    }
}

/// Festival-day harbor town: a bouncy G major jig in 6/8.
fn saltmere() -> SongDef {
    let intro = "G C G D";
    let a = "G C G D G Em Am:1.5 D:1.5 G";
    let b = "Em C G D Em C Am:1.5 D:1.5 G";
    let all = format!("{intro} {a} {a} {b} {b} {a}");
    let ma = "o5 d g b o6 d4 o5 b | o6 c o5 a g e g o6 c | o5 b4 g d g b | a f+ d f+ a o6 c |
        o5 b g b o6 d c o5 b | g e g b a g | a o6 c o5 a f+ a o6 d | o5 b4. g4 r |";
    let mb = "o6 e4 o5 b g b o6 e | o6 c4 o5 g e g o6 c | o6 d4 o5 b g d g | o5 a4 f+ d e f+ |
        o5 g4 b o6 e4 d | o6 c o5 b a g4 e | o5 a b o6 c d c o5 a | o5 g b o6 d g4 r |";
    let lead = leak(format!(
        "l8 @8 v11 q8 o6 d4. o5 b4. | o6 c4. e4. | d4. o5 b4. | a4. o6 d4. |
        @2 v10 q5 [{ma}]2 [{mb}]2 {ma}"
    ));
    let stabs = cat(&["@9 v8", &pat(&all, 3.0, 60, &[(-1, 0.5), (1, 0.5), (2, 0.5)])]);
    let bassline = cat(&["@3 v12 q6", &bass(&all, 3.0, 38, &[(0, 1.0), (-1, 0.5), (2, 1.0), (-1, 0.5)])]);
    let groove = "v11 k8 v5 h8 h8 v9 s8 v5 h8 h8";
    let fill = "v9 s16 s16 s8 s8 s16 s16 s8 s8";
    let drums = leak(format!("[v11 k4. v9 s4.]3 {fill} [[{groove}]7 {fill}]5"));
    let flute = leak(format!(
        "@10 v8 q8 [r2.]20 [o5 g2. | e2. | d2. | f+2. | g2. | e2. | e4. f+4. | g2. |]2 [r2.]8"
    ));
    SongDef {
        name: "saltmere",
        bpm: 168.0,
        channels: vec![(lead, 0.65), (stabs, 0.5), (bassline, 0.75), (drums, 0.55), (flute, 0.6)],
        echo: 0.0,
    }
}

/// Overworld travel: driving A major with a mixolydian bridge.
fn field() -> SongDef {
    let intro = "A A:2 E:2";
    let a = "A E F#m D A E D E";
    let a2 = "A E F#m D Bm C#m D E";
    let b = "D E C#m F#m D E F#m E";
    let c = "G D A A G D E E";
    let all = format!("{intro} {a} {a2} {b} {c}");
    let lead = "@7 v12 q7 r1 | r2 o5 e8 f+8 g+8 b8 |
        o6 c+4. o5 a8 e4 a4 | b4. g+8 e4 b4 | o6 c+4 d8 c+8 o5 b8 a8 f+4 | a4. f+8 d2 |
        o5 e4 a8 b8 o6 c+4 e4 | o6 d4. c+8 o5 b4 g+4 | a4 f+8 a8 o6 d4 c+8 o5 b8 | b2 r8 e8 f+8 g+8 |
        o5 a4. o6 c+8 e4 c+4 | o5 b4. o6 c+8 d4 e4 | f+4. e8 c+4 o5 a4 | b4 a8 f+8 a2 |
        o5 f+4 b8 o6 c+8 d4 f+4 | e4. d8 c+4 e4 | d4 c+8 o5 b8 a4 f+4 | g+2 b2 |
        o5 f+2 a4. f+8 | e2 g+4. b8 | o6 c+2. o5 b8 a8 | a4. g+8 f+2 |
        o5 f+2 a4. o6 d8 | e2 d4. c+8 | c+2 o5 a4. o6 c+8 | o5 b1 |
        o5 g4. b8 o6 d4 o5 b4 | a4. f+8 d4 a4 | o6 c+2. o5 a8 b8 | o6 c+4 d8 c+8 o5 a2 |
        o5 b4. o6 d8 g4 f+8 e8 | f+4. e8 d4 o5 a4 | b4 o6 c+8 d8 e4 d4 | o5 b2. r4 |";
    let stabs = cat(&["@1 v7 q4", &pat(&all, 4.0, 64, &[(-1, 0.5), (0, 0.5), (-1, 0.5), (1, 0.5)])]);
    let bassline = cat(&[
        "@3 v12 q6",
        &bass(&all, 4.0, 35, &[(0, 0.5), (0, 0.5), (3, 0.5), (0, 0.5), (0, 0.5), (0, 0.5), (2, 0.5), (0, 0.5)]),
    ]);
    let groove = "v11 k8 v6 h8 v10 s8 v6 h8 v11 k8 k8 v10 s8 v6 h8";
    let drums = leak(format!("[v11 k8 v6 h8]4 {FILL4} [[{groove}]7 {FILL4}]4"));
    let strings = cat(&["@11 v6 q8 [r1]18", &pat(&format!("{b} {c}"), 4.0, 62, &[(0, 2.0), (1, 2.0)])]);
    SongDef {
        name: "field",
        bpm: 140.0,
        channels: vec![(lead, 0.7), (stabs, 0.45), (bassline, 0.75), (drums, 0.55), (strings, 0.4)],
        echo: 0.0,
    }
}

/// Standard battle: E minor, galloping octave bass, phrygian break.
fn battle() -> SongDef {
    let intro = "Em C D B";
    let a = "Em C D Bm Em C Am B";
    let b = "C D Em Em C D B B";
    let c = "Em:2 F:2 Em:2 F:2 G:2 A:2 B";
    let all = format!("{intro} {a} {a} {b} {c}");
    let lead = "@2 v10 q5 o5 e8 e8 b8 e8 o6 d8 o5 e8 b8 a8 | o5 e8 e8 g8 e8 o6 c8 o5 e8 b8 g8 |
        o5 d8 d8 a8 d8 o6 d8 o5 d8 a8 f+8 | o5 d+8 f+8 b8 o6 d+8 f+4 d+4 |
        @7 v12 q7 o5 b4. a8 g4 e4 | g8 a8 b8 o6 c8 o5 b4 g4 | a4. g8 f+4 d4 | f+8 g8 a8 b8 f+2 |
        o5 b4. o6 c8 d4 e4 | o6 e8 d8 c8 o5 b8 o6 c4 o5 g4 | o5 a4 o6 c4 e4 d8 c8 | o5 b2 d+4 f+4 |
        o6 e4. d8 o5 b4 g4 | g8 a8 b8 o6 c8 e4 g4 | f+4. e8 d4 o5 a4 | o5 b8 o6 c+8 d8 e8 f+2 |
        o6 g4. f+8 e4 o5 b4 | o6 c4 e4 g4 e8 c8 | o6 e4. d8 c4 o5 a4 | o5 b2. d+8 f+8 |
        o5 g2 e4 g4 | a2 f+4 a4 | b2. o6 c8 d8 | e2 o5 b2 |
        o6 c2 o5 g4 o6 c4 | d2 o5 a4 o6 d4 | d+2. c8 o5 b8 | o5 a4 f+4 d+4 o4 b4 |
        o5 e4 b4 f4 o6 c4 | o5 e4 b4 f4 o6 c4 | o5 g4 b4 a4 o6 c+4 | o5 b8 o6 c+8 d+8 e8 f+2 |";
    let arps = cat(&["@9 v7", &arp(&all, 4.0, 59, 0.25, &[0, 1, 2, 1])]);
    let bassline = cat(&["@3 v13 q5", &bass(&all, 4.0, 36, &[(0, 0.5), (3, 0.5)])]);
    let g1 = "v12 k8 v6 h8 v11 s8 v6 h8 v12 k8 k8 v11 s8 v6 h8";
    let g2 = "v12 k8 v6 h8 h8 h8 v11 s8 v6 h8 h8 v12 k8";
    let drums = leak(format!(
        "[{g1}]3 {FILL4} [[{g1}]7 {FILL4}]2 [{g2}]7 {FILL4} [v12 k8 v6 h8 v11 s8 v12 k8]6 {FILL4}"
    ));
    let strings = cat(&["@11 v6 q8 [r1]12", &pat(&format!("{a} {b}"), 4.0, 59, &[(1, 4.0)]), "[r1]4"]);
    SongDef {
        name: "battle",
        bpm: 164.0,
        channels: vec![(lead, 0.7), (arps, 0.45), (bassline, 0.8), (drums, 0.6), (strings, 0.4)],
        echo: 0.0,
    }
}

/// Boss battle: C minor with phrygian Db, saw ostinato, relentless bass.
fn boss() -> SongDef {
    let intro = "Cm Db Cm Db";
    let a = "Cm Ab Fm G Cm Ab Db G";
    let b = "Fm Bb Eb Ab Fm Db G G";
    let c = "Ab G Ab G";
    let all = format!("{intro} {a} {a} {b} {c}");
    let lead = "@7 v12 q7 r1 | r1 | o5 g1 | a-2 f2 |
        o5 c4 e-4 g4. f8 | e-8 f8 e-8 c8 o4 a-2 | o4 a-4 o5 c4 f4 a-4 | g2. f8 e-8 |
        d4 c4 g4 o6 c4 | o6 c4. o5 b-8 a-4 e-4 | f4. a-8 o6 d-4 c4 | o5 b2 o6 d4 f4 |
        o6 e-4. d8 c4 o5 g4 | a-4. g8 e-4 c4 | f4 a-4 o6 c4 f4 | o6 e-4 d4 o5 b4 g4 |
        o5 c4 g4 o6 c4 e-4 | o6 e-4. d8 c4 o5 a-4 | o5 a-4. g8 f4 d-4 | o5 g4 f4 d4 o4 b4 |
        o5 c2. o4 a-8 o5 c8 | o5 d2. c8 d8 | e-2 g2 | a-2. g8 f8 |
        a-4. g8 f4 c4 | d-2 f4 a-4 | o5 b2 o6 c4 d4 | o6 e-2 d2 |
        o5 c8 c8 c8 e-8 a-4 g4 | o5 b8 b8 b8 o6 d8 f4 e-4 | o5 e-8 e-8 e-8 a-8 o6 c4 o5 b-4 | o5 b4 o6 d4 g4 f4 |";
    let ostinato = cat(&["@5 v6 q5", &arp(&all, 4.0, 48, 0.5, &[0, 1, 2, 1])]);
    let bassline = cat(&[
        "@3 v13 q6",
        &bass(&all, 4.0, 36, &[(0, 0.5), (0, 0.5), (3, 0.5), (0, 0.5), (0, 0.5), (2, 0.5), (3, 0.5), (2, 0.5)]),
    ]);
    let g = "v13 k8 v6 h8 v11 s8 v13 k8 k8 v6 h8 v11 s8 v6 h8";
    let half = "v13 k4 v6 h8 h8 v11 s4 v6 h8 h8";
    let drums = leak(format!(
        "[v13 k4 k4 k4 k4]3 {FILL4} [[{g}]7 {FILL4}]2 [{half}]7 {FILL4} [v13 k8 k8 v11 s8 v13 k8]6 {FILL4}"
    ));
    let strings = cat(&["@11 v7 q8 [r1]12", &pat(&format!("{a} {b} {c}"), 4.0, 60, &[(0, 2.0), (1, 2.0)])]);
    SongDef {
        name: "boss",
        bpm: 152.0,
        channels: vec![(lead, 0.7), (ostinato, 0.45), (bassline, 0.8), (drums, 0.6), (strings, 0.4)],
        echo: 0.0,
    }
}

/// Victory: two-bar fanfare, then a calm vamp; the whole thing loops.
fn victory() -> SongDef {
    let vamp = "C Am F G F:2 G:2 C";
    let lead = "@2 v12 q6 o5 c8 e8 g8 o6 c8 e4. d8 | c4 e-4 d4 f4 |
        @7 v11 q7 o6 e2. r4 | o5 e4 a4 o6 c4 o5 b8 a8 | a4. g8 f4 a4 | g2 d4 g4 | a4 o6 c4 o5 b4 o6 d4 | o6 c2. r4 |";
    let harm = cat(&[
        "@2 v9 q6 o4 g8 o5 c8 e8 g8 o6 c4. o5 b8 | o5 a-4 o6 c4 o5 b-4 o6 d4 | @9 v8",
        &arp(vamp, 4.0, 60, 0.5, &[0, 1, 2, 1]),
    ]);
    let bassline = cat(&[
        "@3 v12 q6 o2 c4 c4 c4 c4 | a-2 b-2 |",
        &bass(vamp, 4.0, 36, &[(0, 1.0), (2, 1.0), (3, 1.0), (2, 1.0)]),
    ]);
    let drums = "v12 k8 v10 s16 s16 s8 s8 v12 k4 v11 s4 | v12 k4 k4 v10 s8 s8 s16 s16 s16 s16 |
        [v10 k4 v6 h8 h8 v9 s4 v6 h8 h8]6";
    SongDef {
        name: "victory",
        bpm: 140.0,
        channels: vec![(lead, 0.7), (harm, 0.5), (bassline, 0.75), (drums, 0.55)],
        echo: 0.0,
    }
}

/// The Age of Tides: D dorian, flute over harp and pad, distant bells.
fn past() -> SongDef {
    let intro = "Dm Dm C C";
    let a = "Dm G Dm C F C G Am";
    let b = "F G Am Em F G Am Am";
    let a2 = "Dm G C Dm";
    let all = format!("{intro} {a} {b} {a2}");
    let flute = "@10 v11 q8 [r1]4
        o5 d4. e8 f4 a4 | b2 a4 g4 | a4. g8 f8 e8 d4 | e2. c4 | f4. g8 a4 o6 c4 | o6 c4 d8 c8 o5 g2 | b4. a8 g4 b4 | a1 |
        o6 c2 o5 a4 f4 | o5 g4 a4 b4 o6 d4 | o6 e2. d8 c8 | o5 b2 g4 e4 | f4 a4 o6 c4 e4 | o6 d2 o5 b4 g4 | a2. b8 o6 c8 | o5 a2 e2 |
        o5 d4. e8 f4 a4 | b2 a4 g4 | e4. f8 g4 e4 | d1 |";
    let harp = cat(&["@8 v9", &arp(&all, 4.0, 57, 0.5, &[0, 1, 2, 3, 4, 3, 2, 1])]);
    let pad = cat(&["@6 v9 q8", &pat(&all, 4.0, 57, &[(1, 4.0)])]);
    let bassline = cat(&["@3 v10 q8", &bass(&all, 4.0, 36, &[(0, 3.0), (2, 1.0)])]);
    let bells = "@8 v7 q8 o6 d4 a4 g4 a4 | f2 e2 | e4 g4 f4 g4 | e1 | [r1]8
        o7 c4 r2. | d4 r2. | e4 r2. | e4 r2. | c4 r2. | d4 r2. | e4 r2. | o6 a4 r2. | [r1]4";
    SongDef {
        name: "past",
        bpm: 92.0,
        channels: vec![(flute, 0.7), (harp, 0.5), (pad, 0.5), (bassline, 0.6), (bells, 0.65)],
        echo: 0.2,
    }
}

/// Kelpwood: mysterious A aeolian with lydian colors, plucked arps and shakers.
fn kelpwood() -> SongDef {
    let intro = "Am Fmaj7 Am Fmaj7";
    let a = "Am Fmaj7 Dm7 E Am Fmaj7 Bm7b5 E";
    let b = "Fmaj7 G Am Am Dm7 G Cmaj7 E";
    let a2 = "Am Fmaj7 Bm7b5 E";
    let all = format!("{intro} {a} {b} {a2}");
    let flute = "@10 v10 q7 [r1]4
        o5 e4. a8 b4 o6 c4 | o5 b2 a4 e4 | f4. e8 d4 c4 | o4 b2 g+2 | o5 a4. b8 o6 c4 e4 | o6 e2 d4 c4 | o5 b4. a8 f4 d4 | e2. r4 |
        o5 a2 o6 c4 e4 | o6 d2. o5 b4 | o6 c2 o5 a4 e4 | a1 | o5 f4 a4 o6 c4 d4 | o6 d4. c8 o5 b4 g4 | o5 b2 g4 e4 | g+2 b2 |
        o5 e4. a8 b4 o6 c4 | o5 b2 a4 e4 | o5 d4 f4 a4 g+4 | o5 e1 |";
    let plucks = cat(&["@9 v8", &arp(&all, 4.0, 57, 0.25, &[0, 2, 1, 3, 2, 4, 3, 1])]);
    let bassline = cat(&["@3 v10 q6", &bass(&all, 4.0, 38, &[(0, 1.0), (-1, 0.5), (0, 0.5), (2, 1.0), (-1, 1.0)])]);
    let perc = "[v7 k4 r4 v5 h8 h8 r4]4 [v7 h8 v5 h16 h16 h8 v8 k8 v7 h8 v5 h16 h16 v7 s8 v5 h8]20";
    let pad = cat(&["@6 v6 q8", &pat(&all, 4.0, 52, &[(1, 4.0)])]);
    SongDef {
        name: "kelpwood",
        bpm: 104.0,
        channels: vec![(flute, 0.65), (plucks, 0.5), (bassline, 0.65), (perc, 0.5), (pad, 0.5)],
        echo: 0.18,
    }
}

/// Sea caves: E phrygian drone, dripping bells, heavy echo.
fn caves() -> SongDef {
    let a = "Em Em F F Em Em Dm F";
    let b = "Am Am F F Em Bdim F Em";
    let all = format!("{a} {b}");
    let bassline = cat(&["@3 v9 q8 [o2 e1]8", &bass(b, 4.0, 40, &[(0, 4.0)])]);
    let pad = cat(&["@6 v9 q8", &pat(&all, 4.0, 55, &[(1, 4.0)])]);
    let drips = "@8 v10 q8 r4 o6 b8 r8 r2 | r2. o7 e8 r8 | r8 o6 f8 r4 r4 o6 a8 r8 | r1 |
        r4 o6 g8 r8 r4 o6 b16 r16 r8 | r2 o7 e8 r8 r4 | r8 o6 d8 r4 o6 f8 r8 r4 | r2. o6 c8 r8 |
        r4 o6 e8 r8 r2 | r8 o7 c8 r4 r2 | r2 o6 a8 r8 o6 f8 r8 | r1 |
        r4 o6 b8 r8 r4 o6 g8 r8 | r2. o6 f8 r8 | r4 o6 a8 r8 r2 | r1 |";
    let flute = "@10 v7 q8 r1 | r1 | o4 b2 o5 c2 | o5 c2. o4 b4 | o4 e2 f2 | o4 g1 | o4 a2 f2 | o4 e1 |
        o5 c2 o4 b2 | o4 a1 | o5 c2 d2 | o5 e2. f4 | o5 e1 | o5 d2 f2 | o5 e2 c2 | o4 b1 |";
    let heart = "[v6 k4 r4 r2 r1]8";
    SongDef {
        name: "caves",
        bpm: 72.0,
        channels: vec![(bassline, 0.6), (pad, 0.55), (drips, 0.8), (flute, 0.6), (heart, 0.5)],
        echo: 0.3,
    }
}

/// The Bell Sanctum: slow C minor organ chords, tolling bell, heartbeat timpani.
fn shrine() -> SongDef {
    let p = "Cm Ab Eb Bb Cm Fm G G Ab Bb Gm Cm Fm Db G G";
    let organ1 = cat(&["@6 v9 q8", &pat(p, 4.0, 55, &[(0, 4.0)])]);
    let organ2 = cat(&["@6 v8 q8", &pat(p, 4.0, 55, &[(2, 4.0)])]);
    let bassline = cat(&["@3 v9 q8", &bass(p, 4.0, 36, &[(0, 4.0)])]);
    let bell = "@8 v11 q8 o5 g2. r4 | o5 e-2. r4 | o5 b-4 g4 e-2 | o5 f1 | o5 g2. r4 | o5 a-2. r4 | o5 b4 o6 d4 c4 o5 b4 | o5 g1 |
        o6 c2. r4 | o6 d2. r4 | o5 b-4 o6 d4 c4 o5 b-4 | o5 g1 | o5 a-4 o6 c4 f4 e-4 | o6 d-2 c2 | o5 b2 o6 d2 | o5 g1 |";
    let perc = "[v8 k4 r4 r4 v5 k8 k8]16";
    SongDef {
        name: "shrine",
        bpm: 66.0,
        channels: vec![(organ1, 0.6), (organ2, 0.55), (bassline, 0.5), (bell, 0.9), (perc, 0.5)],
        echo: 0.22,
    }
}

/// Time-rift tension: tritone pads, creeping strings, a ticking clock.
fn rift() -> SongDef {
    let bassline = "@3 v11 q6 [o2 c8 r8 c8 r4. r4]12";
    let pad_a = "@6 v8 q8 [o4 c1 c1 d-1 c1]3";
    let pad_b = "@6 v7 q8 [o4 f+1 g1 g1 f+1]2 o4 a-1 g1 b1 f+1";
    let strings = "@11 v6 q8 o5 e-1 | e1 | f1 | e1 | e-1 | d1 | d-1 | c1 | o6 c1 | o5 b1 | b-1 | b1 |";
    let tick = "@9 [v7 o6 b16 r16 r8 v5 o6 f16 r16 r8]24";
    SongDef {
        name: "rift",
        bpm: 80.0,
        channels: vec![(bassline, 0.7), (pad_a, 0.55), (pad_b, 0.55), (strings, 0.4), (tick, 0.5)],
        echo: 0.25,
    }
}

/// Sela the tide priestess: tender E-flat major flute song.
fn sela() -> SongDef {
    let intro = "Ebmaj7 Abmaj7";
    let a = "Eb Gm Ab Bb Cm Gm Ab Bb";
    let b = "Ab Bb Gm Cm Fm7 Bb Gm Ab:2 Bb:2";
    let a2 = "Eb Cm Ab:2 Bb:2 Eb";
    let all = format!("{intro} {a} {b} {a2}");
    let flute = "@10 v11 q8 r1 | r2 o5 e-8 f8 g8 a-8 |
        o5 b-2 g4. f8 | g4 f8 e-8 d2 | e-4. f8 g4 o6 c4 | o5 b-2. f8 g8 | g4. a-8 b-4 o6 e-4 | o6 d2 o5 b-4 g4 | a-4 g8 f8 e-4 c4 | d2. r4 |
        o5 c4 e-4 a-4 o6 c4 | o6 d2. c8 d8 | o6 e-4 d4 o5 b-2 | o5 g4. a-8 b-4 o6 c4 | o6 c2 o5 a-4 f4 | o5 f4 g8 a-8 b-2 | o5 b-4. o6 c8 d4 g4 | o6 f4 e-4 d4 o5 b-4 |
        o5 b-2 g4. f8 | g4 f8 e-8 c2 | e-4 c4 d4 f4 | e-1 |";
    let harp = cat(&["@8 v9", &arp(&all, 4.0, 55, 0.5, &[0, 1, 2, 3, 4, 3, 2, 1])]);
    let pad = cat(&["@6 v7 q8", &pat(&all, 4.0, 58, &[(1, 4.0)])]);
    let bassline = cat(&["@3 v9 q8", &bass(&all, 4.0, 36, &[(0, 2.0), (2, 2.0)])]);
    SongDef {
        name: "sela",
        bpm: 84.0,
        channels: vec![(flute, 0.7), (harp, 0.5), (pad, 0.5), (bassline, 0.6)],
        echo: 0.15,
    }
}

/// Chapter ending: the title motif, slow and bittersweet, a hopeful swell, then an uneasy minor turn.
fn ending() -> SongDef {
    let a = "D A/C# Bm F#m G D/F# Em A";
    let b = "G A F#m Bm G A D D";
    let c = "Dm Bb Dm Bb Gm Eb Dm A";
    let all = format!("{a} {b} {c}");
    let lead = "@7 v11 q7 o5 d4 a4 g8 a8 f+4 | o5 e4 c+4 o4 a2 | o5 d4 f+4 b4. a8 | o5 a4 f+4 c+2 |
        o5 b4. a8 g4 b4 | o5 a2 f+4. e8 | o5 e4 g4 b4 o6 d4 | o6 c+2. o5 a4 |
        o6 d2 o5 b4 o6 d4 | o6 e2 c+4 e4 | o6 f+2 e4 c+4 | o6 d4. c+8 o5 b2 |
        o5 b4 o6 d4 g4 f+4 | o6 e4 c+4 o5 a4 o6 c+4 | o6 d1 | o6 d2 r2 |
        @8 v10 q8 o5 d4 a4 g8 a8 f4 | o5 f4 d4 o4 b-2 | o5 d4 a4 g8 a8 f4 | o5 e2 f2 |
        o5 d4 g4 b-4 a4 | o5 g2 e-2 | o5 f2 d2 | o5 c+1 |";
    let strings = cat(&["@11 v7 q8", &pat(&all, 4.0, 62, &[(0, 2.0), (1, 2.0)])]);
    let arps = cat(&[
        "@9 v7",
        &arp(&format!("{a} {b}"), 4.0, 57, 0.25, &[0, 1, 2, 3]),
        &pat(c, 4.0, 57, &[(0, 0.5), (-1, 0.5), (2, 0.5), (-1, 0.5)]),
    ]);
    let bassline = cat(&[
        "@3 v11 q7",
        &bass(a, 4.0, 36, &[(0, 2.0), (2, 2.0)]),
        &bass(b, 4.0, 36, &[(0, 1.0), (2, 1.0), (3, 1.0), (2, 1.0)]),
        &bass(c, 4.0, 36, &[(0, 0.5), (-1, 0.5), (0, 0.5), (-1, 1.5), (0, 1.0)]),
    ]);
    let drums = leak(format!("[r1]8 [v9 k4 v5 h8 h8 v8 s4 v5 h8 h8]7 {FILL4} [v8 k8 k8 r4 r2]8"));
    SongDef {
        name: "ending",
        bpm: 96.0,
        channels: vec![(lead, 0.7), (strings, 0.45), (arps, 0.45), (bassline, 0.7), (drums, 0.5)],
        echo: 0.12,
    }
}

/// Game over: a short, somber A minor loop.
fn gameover() -> SongDef {
    let p = "Am F Dm E";
    let lead = "@10 v10 q8 o5 e4. d8 c4 o4 a4 | o5 c4. o4 b8 a2 | o4 f4 a4 o5 d4 c4 | o4 b2 g+2 |";
    let pad = cat(&["@6 v8 q8", &pat(p, 4.0, 57, &[(1, 4.0)])]);
    let bassline = cat(&["@3 v9 q8", &bass(p, 4.0, 36, &[(0, 4.0)])]);
    let harp = cat(&["@8 v7", &arp(p, 4.0, 57, 0.5, &[0, 1, 2, 1])]);
    SongDef {
        name: "gameover",
        bpm: 70.0,
        channels: vec![(lead, 0.7), (pad, 0.5), (bassline, 0.6), (harp, 0.5)],
        echo: 0.2,
    }
}

// ------------------------------------------------------------------ chapters 2-4

/// Cinderfall, the forge village (year 88): proud B-flat major stomp, brass call and
/// a fixed-pitch FM "anvil" ringing on the off-beats; the middle turns into a communal flute song.
fn ember_town() -> SongDef {
    let intro = "Bb Ab Bb F";
    let a = "Bb Gm Eb F Bb Gm Eb:2 F:2 Bb";
    let b = "Eb F Dm Gm Eb F Ab F";
    let all = format!("{intro} {a} {b} {a}");
    let ma = "o5 f4. d8 f4 b-4 | o6 d4 c8 o5 b-8 g2 | o5 b-4 o6 c8 d8 e-4 d8 c8 | o6 c2 o5 a4 f4 |
        o5 f4. d8 f4 b-4 | o6 d4 c8 o5 b-8 g4 b-4 | o5 g4 b-4 a4 o6 c4 | o5 b-2. r4 |";
    let lead = leak(format!(
        "@5 v11 q7 r1 | r1 | r1 | r2 o4 f8 a8 o5 c8 e-8 |
        {ma}
        @10 v12 q8 o5 g2 b-4 o6 e-4 | o6 c4. o5 a8 f2 | o5 a2 f4 a4 | o5 b-4 a8 g8 d2 |
        o5 e-4 g4 b-4 o6 e-4 | o6 f2 e-8 d8 c4 | o6 e-4. c8 o5 a-4 o6 c4 | o6 c2 o5 a4 g4 |
        @5 v11 q7 {ma}"
    ));
    let anvil = "@8 [v10 r8 o6 f8 r8 v7 f16 f16 r8 v10 f8 r8 v6 o7 c8]28";
    let strings = cat(&["@11 v6 q8", &pat(&all, 4.0, 62, &[(0, 2.0), (1, 2.0)])]);
    let bassline = cat(&["@3 v12 q6", &bass(&all, 4.0, 36, &[(0, 1.0), (-1, 0.5), (0, 0.5), (2, 1.0), (3, 0.5), (2, 0.5)])]);
    let groove = "v12 k4 v6 h8 v12 k8 v11 s4 v6 h8 h8";
    let drums = leak(format!("[v12 k4 v6 h8 h8 v10 s4 v6 h8 h8]3 {FILL4} [[{groove}]7 {FILL4}]3"));
    SongDef {
        name: "ember_town",
        bpm: 112.0,
        channels: vec![(lead, 0.8), (anvil, 0.45), (strings, 0.5), (bassline, 0.85), (drums, 0.55)],
        echo: 0.08,
    }
}

/// The Ashen Wastes: driving D minor with phrygian-dominant heat (B-flat / C-sharp), galloping bass.
fn ember_field() -> SongDef {
    let intro = "Dm Dm Bb A";
    let a = "Dm Bb C A Dm Bb Gm A";
    let b = "Bb C F Dm Bb C A A";
    let c = "Dm:2 Eb:2 Dm:2 Eb:2 Dm:2 Eb:2 Bb:2 A:2 Gm C F A";
    let all = format!("{intro} {a} {b} {a} {c}");
    let ma = "o5 a4. d8 f8 a8 r8 g8 | o5 f4. d8 b-4 a8 g8 | o5 g4. e8 g8 o6 c8 r8 o5 b-8 | o5 a4. b-8 a8 g8 f8 e8 |
        o5 d4. f8 a4 o6 d4 | o6 d4. c8 o5 b-4 f4 | o5 g4 b-8 o6 d8 c8 o5 b-8 a8 g8 | o5 a2 c+4 e4 |";
    let lead = leak(format!(
        "@7 v12 q7 r1 | r1 | r1 | r2 o5 a8 b-8 o6 c+8 e8 |
        {ma}
        o6 f2 d4. c8 | o6 e2 c4. o5 g8 | o5 a4 o6 c4 f4. e8 | o6 d2. r4 |
        o5 b-4 o6 d4 f4. e8 | o6 e4. f8 g4 e4 | o6 c+2 o5 b-4 a4 | o5 a8 b-8 o6 c+8 d8 e2 |
        {ma}
        o5 d8 f8 a8 d8 e-8 g8 b-8 e-8 | o5 d8 f8 a8 o6 d8 e-4 d4 | o5 a8 a8 o6 d8 o5 a8 b-4 g4 | o6 f4 d4 c+4 e4 |
        o5 g4. b-8 o6 d4 c8 o5 b-8 | o6 c4. e8 g4 f8 e8 | o6 f4. e8 c4 o5 a4 | o6 c+4 d8 e8 o5 a2 |"
    ));
    let arps = cat(&["@9 v6", &arp(&all, 4.0, 57, 0.25, &[0, 2, 1, 2])]);
    let bassline = cat(&[
        "@3 v12 q5",
        &bass(&all, 4.0, 38, &[(0, 0.5), (0, 0.25), (0, 0.25), (3, 0.5), (0, 0.5), (2, 0.5), (0, 0.25), (0, 0.25), (3, 0.5), (2, 0.5)]),
    ]);
    let groove = "v12 k8 v6 h16 h16 v10 s8 v12 k8 k8 v6 h8 v10 s8 v6 h16 h16";
    let drums = leak(format!("[v11 k4 v6 h8 h8 v11 k4 v6 h8 h8]3 {FILL4} [[{groove}]7 {FILL4}]4"));
    let strings = cat(&[
        "@11 v6 q8 [r1]12",
        &pat(b, 4.0, 62, &[(0, 2.0), (1, 2.0)]),
        "[r1]8",
        &pat(c, 4.0, 62, &[(0, 2.0), (1, 2.0)]),
    ]);
    SongDef {
        name: "ember_field",
        bpm: 144.0,
        channels: vec![(lead, 0.7), (arps, 0.45), (bassline, 0.75), (drums, 0.55), (strings, 0.4)],
        echo: 0.0,
    }
}

/// Forge Depths: F minor with a phrygian G-flat, low brass over a rumbling 16th-note ostinato.
fn ember_cave() -> SongDef {
    let a = "Fm Fm Gb Fm Fm Db C C";
    let b = "Db Bbm Gb Fm Db Bbm C C";
    let all = format!("{a} {b} {a}");
    let ma = "o3 c2 f4. g8 | o3 a-2 g4 f4 | o3 g-2. f8 e-8 | o3 f1 | o3 c2 f4. g8 | o3 a-2 o4 c4 d-4 | o4 c2. o3 b-8 a-8 | o3 g2 e2 |";
    let brass = leak(format!(
        "@5 v13 q7 {ma}
        o4 d-2 f4 a-4 | o4 f2. d-8 e-8 | o4 d-2 o3 b-4 g-4 | o3 a-1 | o4 f2 a-4 f4 | o4 f4 d-4 o3 b-2 | o4 c2 e4 g4 | o4 g2 e2 |
        {ma}"
    ));
    let rumble = cat(&[
        "@3 v12 q5",
        &bass(&all, 4.0, 29, &[(0, 0.25), (3, 0.25), (0, 0.25), (0, 0.25), (2, 0.25), (0, 0.25), (3, 0.25), (0, 0.25)]),
    ]);
    let pulse = cat(&["@2 v6 q3", &arp(&all, 4.0, 60, 0.5, &[0, 1, 2, 1])]);
    let pad = cat(&["@6 v7 q8", &pat(&all, 4.0, 53, &[(0, 4.0)])]);
    let bubbles = "@8 v7 q4 [r2 o4 f8 r8 r4 | r1 | r4 o4 c16 r16 r8 r2 | r2. o4 a-8 r8 | r1 | r8 o5 c8 r4 r2 | r2 o4 g8 r8 r4 | r1 |]3";
    let p1 = "v13 k8 k16 k16 r4 v9 s4 r8 v12 k8";
    let p2 = "v13 k8 k16 k16 v6 h8 h8 v10 s8 v6 h8 h8 v12 k8";
    let fill = "v12 k16 k16 k16 k16 v11 s8 s8 v12 k8 k8 v11 s16 s16 s16 s16";
    let drums = leak(format!("[{p1}]7 {fill} [{p2}]7 {fill} [{p1}]7 {fill}"));
    SongDef {
        name: "ember_cave",
        bpm: 96.0,
        channels: vec![(brass, 0.7), (rumble, 0.7), (pulse, 0.4), (pad, 0.45), (bubbles, 0.6), (drums, 0.55)],
        echo: 0.2,
    }
}

/// Rimehaven: a fragile F major music box (bell over harp) with lydian frost (G/F); the middle
/// quotes the lighthouse melody — the same place, four centuries later — and climbs toward hope.
fn frost_town() -> SongDef {
    let intro = "F G/F F G/F";
    let a = "Dm Bbmaj7 F C Dm Bbmaj7 Gm7 C";
    let b1 = "F Am Bb F";
    let b2 = "Gm Am Bb C";
    let all = format!("{intro} {a} {b1} {b2}");
    let lead = "@8 v11 q8 o6 a2 g4 c4 | o6 b2. r4 | o6 a2 g4 c4 | o6 d2. r4 |
        o6 a4. g8 f4 d4 | o6 f4. e8 d2 | o6 c4 f4 a4 g8 f8 | o6 g2. r4 |
        o6 a4. g8 f4 d4 | o6 f4. e8 d4 f4 | o6 g4. f8 d4 o5 b-4 | o6 c2. r4 |
        o6 c4 f4 g2 | o6 a2. g8 e8 | o6 d4 f4 b-2 | o6 a1 |
        o6 b-4. a8 g4 d4 | o6 c4. d8 e4 c4 | o6 d4 f4 b-4 o7 c4 | o7 c2 o6 b-4 g4 |";
    let strings = cat(&[
        "@11 v6 q8",
        &pat(&format!("{intro} {a}"), 4.0, 57, &[(1, 4.0)]),
        "v8 o5 c4 f4 g2 | a2. g8 e8 | d4 f4 b-2 | a1 | v6",
        &pat(b2, 4.0, 57, &[(1, 4.0)]),
    ]);
    let harp = cat(&["@9 v11", &arp(&all, 4.0, 60, 0.5, &[0, 1, 2, 3, 4, 3, 2, 1])]);
    let bassline = cat(&["@3 v9 q8", &bass(&all, 4.0, 36, &[(0, 2.0), (2, 2.0)])]);
    SongDef {
        name: "frost_town",
        bpm: 80.0,
        channels: vec![(lead, 1.1), (harp, 0.8), (strings, 0.55), (bassline, 0.8)],
        echo: 0.2,
    }
}

/// Glacier Pass: B minor, wide open-fifth flute over two pads, footstep percussion at a walking pace.
fn frost_field() -> SongDef {
    let intro = "Bm Gmaj7";
    let a = "Bm Gmaj7 D A Bm Gmaj7 Em7 F#sus4:2 F#:2";
    let b = "G A F#m Bm G A F#sus4 F#";
    let all = format!("{intro} {a} {b} {a}");
    let ma = "o5 f+4 b4 o6 f+2 | o6 g4. f+8 d2 | o5 a4 o6 d4 e4 f+4 | o6 e2. r4 |
        o5 f+4 b4 o6 f+2 | o6 g4. f+8 d4 o5 b4 | o6 e2 d4 c+4 | o5 b2 a+2 |";
    let flute = leak(format!(
        "@10 v11 q8 r1 | r1 | {ma}
        o6 d2 g4 f+8 e8 | o6 e2 c+4 e4 | o6 f+2. e8 c+8 | o6 d2 o5 b2 |
        o6 d2 g4 f+8 e8 | o6 e2 a4. g8 | o6 f+2 e4 c+4 | o6 c+2 o5 a+2 |
        {ma}"
    ));
    let pad1 = cat(&["@6 v7 q8", &pat(&all, 4.0, 50, &[(0, 4.0)])]);
    let pad2 = cat(&["@6 v6 q8", &pat(&all, 4.0, 57, &[(1, 4.0)])]);
    let steps = cat(&["@9 v11", &pat(&all, 4.0, 59, &[(0, 1.0), (2, 1.0), (1, 1.0), (2, 1.0)])]);
    let bassline = cat(&["@3 v10 q7", &bass(&all, 4.0, 35, &[(0, 2.0), (4, 2.0)])]);
    let drums = "[v7 k4 r4 v5 k4 r4]2 [v8 k4 v4 h8 h8 v6 s4 v4 h8 h8]24";
    SongDef {
        name: "frost_field",
        bpm: 100.0,
        channels: vec![(flute, 0.7), (pad1, 0.4), (pad2, 0.4), (steps, 0.65), (bassline, 0.65), (drums, 0.45)],
        echo: 0.22,
    }
}

/// Clockwork Vault: F-sharp minor with chromatic-mediant D minor, a tick-tock escapement,
/// 16th-note gear arpeggios and a piston bass; flute then a lonely vault music box.
fn frost_cave() -> SongDef {
    let a = "F#m F#m Dmaj7 Dmaj7 F#m F#m Bbaug C#7";
    let b = "Dm Dm Bb Bb Gm Gm C#dim7 C#7";
    let all = format!("{a} {b} {a}");
    let ma = "o5 c+2. d4 | o5 c+2 o4 b4 a4 | o4 f+2. a4 | o5 c+1 | o5 f+2. g4 | o5 f+2 e4 c+4 | o5 d2 o4 a+2 | o4 b2 g+2 |";
    let melody = leak(format!(
        "@10 v11 q8 {ma}
        @8 v11 q8 o6 f4 e4 d4 a4 | o6 g+2 a2 | o6 f4 d4 o5 b-4 o6 d4 | o6 c+2 d2 |
        o6 b-4 a4 g4 d4 | o6 f+2 g2 | o6 g4 e4 c+4 o5 b-4 | o5 g+2 b2 |
        @10 v11 q8 {ma}"
    ));
    let tick = "@0 q6 [v7 o7 c+32 r32 r16 r8 v5 o6 g+32 r32 r16 r8]48";
    let gears = cat(&["@9 v6", &arp(&all, 4.0, 66, 0.25, &[0, 2, 1, 2, 0, 3, 1, 2])]);
    let bassline = cat(&[
        "@3 v11 q3",
        &bass(&all, 4.0, 33, &[(0, 0.5), (-1, 0.5), (0, 0.5), (-1, 0.25), (0, 0.25), (3, 0.5), (-1, 0.5), (2, 0.5), (-1, 0.5)]),
    ]);
    let pad = cat(&["@6 v7 q8", &pat(&all, 4.0, 57, &[(1, 4.0)])]);
    let drums = "[v9 k8 r8 v5 h16 h16 r8 v8 s16 r16 r8 v5 h16 h16 r8]24";
    SongDef {
        name: "frost_cave",
        bpm: 104.0,
        channels: vec![(melody, 0.65), (tick, 0.35), (gears, 0.45), (bassline, 0.7), (pad, 0.45), (drums, 0.45)],
        echo: 0.25,
    }
}

/// The Hollow: hexatonic major-seventh drift (D / B-flat / E-flat), backwards swells that
/// crescendo into silence, and ghost bells playing the title motif in retrograde.
fn hollow() -> SongDef {
    let a = "Dmaj7 Bbmaj7 Dmaj7 Bbmaj7 Gm6 Ebmaj7 Gm6 A";
    let b = "F#m Dmaj7 F#m Dmaj7 Bbmaj7 Gm6 Ebmaj7 Ebmaj7";
    let all = format!("{a} {b}");
    let bells = "@8 v10 q8 o6 f+4 a4 g4 a4 | o6 d2. r4 | r1 | r2 o6 a4 f4 | o6 e2. r4 | r2 o6 b-4 g4 | o6 d2 r2 | r2 o6 c+4 e4 |
        o6 c+4 e4 d4 e4 | o5 a2. r4 | r1 | r2 o6 f+4 c+4 | o6 d2. r4 | r2 o6 e4 b-4 | o6 g2 d2 | r1 |";
    let swells = cat(&["@11", &swell(&all, 4.0, 62, 1)]);
    let pad = cat(&["@6 v8 q8", &pat(&all, 4.0, 57, &[(1, 4.0)])]);
    let ghost = cat(&["@9 v8 [r1]8", &arp(b, 4.0, 62, 0.5, &[4, 3, 2, 1, 0, -1, -1, -1])]);
    let bassline = cat(&["@3 v9 q8", &bass(&all, 4.0, 36, &[(0, 4.0)])]);
    let heart = "[v5 k4 r4 v3 k4 r4 r1]8";
    SongDef {
        name: "hollow",
        bpm: 66.0,
        channels: vec![(bells, 1.0), (swells, 0.45), (pad, 0.5), (ghost, 0.7), (bassline, 0.6), (heart, 0.5)],
        echo: 0.35,
    }
}

/// Hollow Spire: the main title theme recast in D minor; layers and drums build section by section.
fn spire() -> SongDef {
    let intro = "Dm Bb Gm A";
    let a = "Dm Bb Gm A Dm Bb C A";
    let b = "Gm Dm Bb F Gm Dm Eb A";
    let tag = "Bb A Bb A";
    let rest = format!("{a} {b} {a} {tag}");
    let all = format!("{intro} {rest}");
    let ma = "@7 v12 q7 o5 a2 f4. e8 | o5 d4 e8 f8 b-2 | o5 a4. g8 f8 g8 d4 | o5 e2&8 r8 c+8 e8 |
        o5 a2 o6 d4. o5 a8 | o5 b-4 o6 d8 c8 o5 b-4. a8 | o5 g4 e8 g8 o6 c4. o5 b-8 | o5 a2 c+4 e4 |";
    let lead = leak(format!(
        "@8 v10 q8 o5 d4 a4 g8 a8 f4 | o5 d4 b-4 a8 b-8 f4 | o5 g4 o6 d4 c8 d8 o5 b-4 | o5 c+4 e4 a2 |
        {ma}
        @5 v12 q7 o5 g4. a8 b-2 | o5 a4 f4 d2 | o5 f4. g8 a4 b-4 | o6 c2. r4 |
        o5 g4. a8 b-4 o6 d4 | o6 f4. e8 d4 o5 a4 | o5 b-4 o6 e-4 g2 | o6 e2 c+2 |
        {ma}
        @5 v12 q8 o5 f1 | o5 e1 | o5 f2 g2 | o5 a2 c+4 e4 |"
    ));
    let ostinato = cat(&["@1 v6 q4", &arp(&all, 4.0, 50, 0.5, &[0, 2, 1, 2])]);
    let strings = cat(&["@11 v7 q8 [r1]4", &pat(&rest, 4.0, 57, &[(1, 2.0), (2, 2.0)])]);
    let bassline = cat(&[
        "@3 v12 q6",
        &bass(intro, 4.0, 38, &[(0, 4.0)]),
        &bass(&rest, 4.0, 38, &[(0, 0.75), (0, 0.75), (0, 0.5), (3, 1.0), (2, 1.0)]),
    ]);
    let half = "v12 k4 v6 h8 h8 v11 s4 v6 h8 h8";
    let full = "v12 k8 v6 h8 v11 s8 v6 h8 v12 k8 k8 v11 s8 v6 h8";
    let drums = leak(format!(
        "[v11 k2 r2]3 v10 k4 s8 s8 s8 s8 s8 s8
        [{half}]7 {FILL4} [{full}]7 {FILL4} [{full}]7 {FILL4}
        [v8 s16]16 [v10 s16]16 [v12 s16]16 v13 s8 s8 k4 k4 k4"
    ));
    SongDef {
        name: "spire",
        bpm: 120.0,
        channels: vec![(lead, 0.7), (ostinato, 0.4), (strings, 0.4), (bassline, 0.75), (drums, 0.55)],
        echo: 0.12,
    }
}

/// Vesper, the Hollow Herald: a slow G minor waltz over a descending lament bass;
/// her soundless lantern answers as a distant bell.
fn vesper() -> SongDef {
    let intro = "Gm Eb Gm D";
    let a = "Gm D/F# Gm/F C/E Eb Cm Am7b5 D7";
    let a2 = "Gm D/F# Gm/F C/E Eb D7 Gm Gm";
    let b = "Bb F/A Gm Dm/F Eb Bb/D Cm D7";
    let all = format!("{intro} {a} {a2} {b} {a2}");
    let head = "o5 d4 g4 b-4 | o6 d4. c8 o5 a4 | o5 b-2 g4 | o5 g2 e4 |";
    let a2_mel = format!("{head} o6 e-4. d8 c4 | o5 a4 o6 c4 o5 f+4 | o5 g2. |");
    let lead = leak(format!(
        "@11 v12 q8 [r2.]4
        {head} o6 e-2 d4 | o6 c2 o5 e-4 | o5 c4 e-4 g4 | o5 f+2. |
        {a2_mel} r4 o5 d4 f4 |
        o6 d2 c4 | o6 c2 o5 a4 | o5 b-2 g4 | o5 a2. | o5 g4 b-4 o6 e-4 | o6 f2 d4 | o6 e-4 d4 c4 | o6 c2 o5 f+4 |
        {a2_mel} o5 g2 r4 |"
    ));
    let lantern = "@8 v10 q8 o6 d2. | o5 b-2. | o6 d2 c4 | o5 a2. | [r2.]16
        o6 f2. | r2. | o6 d2. | r2. | o6 g2. | r2. | o6 e-2. | r2. | [r2.]8";
    let bassline = cat(&["@3 v11 q5", &bass(&all, 3.0, 36, &[(0, 1.0), (-1, 2.0)])]);
    let pah1 = cat(&["@9 v10", &pat(&all, 3.0, 62, &[(-1, 1.0), (0, 1.0), (0, 1.0)])]);
    let pah2 = cat(&["@9 v10", &pat(&all, 3.0, 62, &[(-1, 1.0), (1, 1.0), (1, 1.0)])]);
    let pad = cat(&["@6 v6 q8", &pat(&all, 3.0, 55, &[(0, 3.0)])]);
    SongDef {
        name: "vesper",
        bpm: 120.0,
        channels: vec![(lead, 0.7), (lantern, 0.9), (bassline, 0.75), (pah1, 0.7), (pah2, 0.7), (pad, 0.45)],
        echo: 0.2,
    }
}

/// Final battle (Vesper, then the Hollow Tide): fast G minor. A strong new melody built on the
/// title motif in minor, then Vesper's waltz in common time, then the title's heroic line.
fn final_boss() -> SongDef {
    let intro = "Gm Gm Eb D";
    let a = "Gm Eb Bb F Gm Eb Cm D";
    let b = "Gm D/F# Gm/F C/E Eb Cm Am7b5 D7";
    let c = "Eb F Dm Gm Eb F D D";
    let all = format!("{intro} {a} {b} {c} {a}");
    let ma = "o5 g4 o6 d4 c8 d8 o5 b-4 | o5 g4 b-4 o6 e-4. d8 | o6 d4. c8 o5 b-4 f4 | o5 a2. f8 a8 |
        o5 g4 o6 d4 c8 d8 g4 | o6 g4. f8 e-4 d4 | o6 e-4. d8 c4 e-4 | o6 d2 c4 o5 a4 |";
    let lead = leak(format!(
        "@7 v12 q6 [o5 g8 g8 o6 d8 o5 g8 o6 c8 o5 g8 o6 d8 o5 b-8]2
        o5 g8 g8 o6 e-8 o5 g8 o6 d8 o5 g8 o6 c8 o5 b-8 | o5 d8 f+8 a8 o6 c8 d8 c8 o5 a8 f+8 |
        q7 {ma}
        o5 d4 g4 b-2 | o6 d4. c8 o5 a2 | o5 b-2. g4 | o5 g2 e2 | o6 e-2. d4 | o6 c2 o5 g4 e-4 | o5 c4 e-4 g4 o6 c4 | o5 f+4 a4 o6 c4 d4 |
        o6 g2 e-4. d8 | o6 c4 d8 e-8 f2 | o6 a4. g8 f8 g8 d4 | o6 d2&8 r8 o5 b-8 o6 d8 |
        o6 g2 b-4. g8 | o6 a4. b-8 a4 f4 | o6 f+2 a2 | o6 d2. r4 |
        {ma}"
    ));
    let ostinato = cat(&["@0 v6 q4", &arp(&all, 4.0, 55, 0.5, &[0, 2, 1, 2])]);
    let bassline = cat(&["@3 v13 q5", &bass(&all, 4.0, 31, &[(0, 0.5), (0, 0.25), (0, 0.25), (3, 0.5), (0, 0.5)])]);
    let strings = cat(&["@11 v7 q8", &pat(&all, 4.0, 55, &[(1, 2.0), (2, 2.0)])]);
    let brass = cat(&["@5 v9 q6 [r1]20", &pat(c, 4.0, 55, &[(1, 1.5), (1, 0.5), (-1, 1.0), (2, 1.0)]), "[r1]8"]);
    let g = "v13 k8 v7 h8 v11 s8 v13 k8 v7 h8 v13 k8 v11 s8 v7 h8";
    let drums = leak(format!("[v12 k8 k8 v11 s8 v12 k8 k8 k8 v11 s8 s8]3 {FILL4} [[{g}]7 {FILL4}]4"));
    SongDef {
        name: "final_boss",
        bpm: 168.0,
        channels: vec![(lead, 0.65), (ostinato, 0.3), (bassline, 0.6), (strings, 0.4), (brass, 0.5), (drums, 0.5)],
        echo: 0.0,
    }
}

/// Ending & credits: the title theme in full glory, then tender reprises of the lighthouse waltz
/// (3/4) and Sela's song, a half-step lift back to the title, and a quiet bell coda.
fn finale() -> SongDef {
    let intro = "D C G A";
    let title = "D Bm G A D C G:2 A:2 D";
    let tr1 = "Bb C";
    let light = "F Am Bb F Dm Gm C C7";
    let piv = "Bb7";
    let sela = "Eb Gm Ab Bb Cm Gm Ab Bb";
    let tr2 = "Ab:2 Bb:2 A";
    let coda = "Em7 A7 D D";
    let head = "o5 a2 f+4. e8 | d4 e8 f+8 b2 | a4. g8 f+8 g8 e4 | e2&8 r8 c+8 e8 | o5 a2 o6 d4. o5 a8 |
        o5 g4 e8 g8 o6 c4. o5 b8 | o5 b4 o6 d4 c+4 e4 | o6 d1 |";
    let lead = leak(format!(
        "@8 v11 q8 o5 d4 a4 g8 a8 f+4 | e4 g4 o6 c4 o5 g4 | d4 b4 a8 b8 g4 | c+4 e4 a2 |
        @7 v12 q7 {head}
        o5 d4 f4 b-2 | o5 c4 e4 g4 b-4 |
        @10 v11 q8 o5 c4 f4 g4 | a2 g8 e8 | d4 f4 b-4 | a2. | a4 b-8 a8 f4 | g2 b-4 | a8 g8 e4 c4 | g4. f8 e8 d8 |
        o5 d2 e-8 f8 g8 a-8 |
        o5 b-2 g4. f8 | g4 f8 e-8 d2 | e-4. f8 g4 o6 c4 | o5 b-2. f8 g8 | g4. a-8 b-4 o6 e-4 | o6 d2 o5 b-4 g4 | a-4 g8 f8 e-4 c4 | d2. r4 |
        @7 v12 q7 o5 c4 e-4 d4 f4 | o5 e2 c+4 e4 |
        {head}
        @8 v10 q8 o5 g4 b4 o6 d4 e4 | o6 c+4 e4 g4 e4 | o6 f+1 | o6 d2. r4 |"
    ));
    let four = |p: &str, steps: &[(i32, f32)], base: i32| pat(p, 4.0, base, steps);
    let st = [(0, 2.0), (1, 2.0)];
    let strings = cat(&[
        "@11 v7 q8",
        &four(&format!("{intro} {title} {tr1}"), &st, 62),
        "v6",
        &pat(light, 3.0, 57, &[(1, 3.0)]),
        &four(&format!("{piv} {sela}"), &[(1, 4.0)], 57),
        "v7",
        &four(&format!("{tr2} {title} {coda}"), &st, 62),
    ]);
    let h8 = [0, 1, 2, 3, 4, 3, 2, 1];
    let harp = cat(&[
        "@9 v9",
        &arp(&format!("{intro} {title} {tr1}"), 4.0, 59, 0.5, &h8),
        &arp(light, 3.0, 60, 0.5, &[0, 1, 2, 3, 2, 1]),
        &arp(&format!("{piv} {sela}"), 4.0, 55, 0.5, &h8),
        &arp(&format!("{tr2} {title} {coda}"), 4.0, 59, 0.5, &h8),
    ]);
    let tb = [(0, 1.5), (0, 0.5), (2, 1.0), (3, 1.0)];
    let bassline = cat(&[
        "@3 v11 q6",
        &bass(intro, 4.0, 36, &[(0, 4.0)]),
        &bass(title, 4.0, 36, &tb),
        &bass(tr1, 4.0, 36, &[(0, 2.0), (2, 2.0)]),
        "q8",
        &bass(light, 3.0, 36, &[(0, 2.0), (2, 1.0)]),
        &bass(&format!("{piv} {sela}"), 4.0, 36, &[(0, 2.0), (2, 2.0)]),
        "q6",
        &bass(tr2, 4.0, 36, &[(0, 1.0), (0, 1.0)]),
        &bass(title, 4.0, 36, &tb),
        "q8",
        &bass(coda, 4.0, 36, &[(0, 4.0)]),
    ]);
    let brass = cat(&[
        "@5 v8 q6 [r1]4",
        &four(title, &[(1, 1.5), (1, 0.5), (2, 2.0)], 57),
        "[r1]2 [r2.]8 r1 [r1]8 [r1]2 v9",
        &four(title, &[(1, 1.5), (1, 0.5), (2, 2.0)], 57),
        "[r1]4",
    ]);
    let tg = "v11 k4 v6 h8 h8 v10 s4 v6 h8 v11 k8";
    let drums = leak(format!(
        "[r1]3 r2 v8 s16 s16 s16 s16 v10 s8 s8
        [{tg}]7 {FILL4}
        v10 k4 v6 h8 h8 v9 s4 v6 h8 h8 | v8 k2 r2 |
        [r2.]8 r1 [r1]8
        v8 k4 k4 v9 s8 s8 s8 s8 | v10 s16 s16 s16 s16 v11 s16 s16 s16 s16 v12 s16 s16 s16 s16 v13 s8 s8 |
        [v12 k4 v6 h8 v12 k8 v11 s4 v6 h8 h8]7 {FILL4}
        v11 k4 r2. [r1]3"
    ));
    SongDef {
        name: "finale",
        bpm: 96.0,
        channels: vec![(lead, 0.7), (strings, 0.4), (harp, 0.55), (bassline, 0.7), (brass, 0.45), (drums, 0.5)],
        echo: 0.15,
    }
}
