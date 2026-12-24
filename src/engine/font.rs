//! Hand-made proportional pixel font (cap height 7px, descenders 2px).
use crate::engine::gfx::*;
use macroquad::prelude::*;

const GLYPHS: &[(char, &str)] = &[
    ('A', ".##./#..#/#..#/####/#..#/#..#/#..#"),
    ('B', "###./#..#/#..#/###./#..#/#..#/###."),
    ('C', ".###/#.../#.../#.../#.../#.../.###"),
    ('D', "###./#..#/#..#/#..#/#..#/#..#/###."),
    ('E', "####/#.../#.../###./#.../#.../####"),
    ('F', "####/#.../#.../###./#.../#.../#..."),
    ('G', ".###/#.../#.../#.##/#..#/#..#/.###"),
    ('H', "#..#/#..#/#..#/####/#..#/#..#/#..#"),
    ('I', "###/.#./.#./.#./.#./.#./###"),
    ('J', "..##/...#/...#/...#/...#/#..#/.##."),
    ('K', "#..#/#..#/#.#./##../#.#./#..#/#..#"),
    ('L', "#.../#.../#.../#.../#.../#.../####"),
    ('M', "#...#/##.##/#.#.#/#.#.#/#...#/#...#/#...#"),
    ('N', "#..#/##.#/##.#/#.##/#.##/#..#/#..#"),
    ('O', ".##./#..#/#..#/#..#/#..#/#..#/.##."),
    ('P', "###./#..#/#..#/###./#.../#.../#..."),
    ('Q', ".##./#..#/#..#/#..#/#..#/#.#./.#.#"),
    ('R', "###./#..#/#..#/###./#.#./#..#/#..#"),
    ('S', ".###/#.../#.../.##./...#/...#/###."),
    ('T', "#####/..#../..#../..#../..#../..#../..#.."),
    ('U', "#..#/#..#/#..#/#..#/#..#/#..#/.##."),
    ('V', "#..#/#..#/#..#/#..#/#..#/.##./.##."),
    ('W', "#...#/#...#/#...#/#.#.#/#.#.#/##.##/#...#"),
    ('X', "#..#/#..#/.##./.##./.##./#..#/#..#"),
    ('Y', "#...#/#...#/.#.#./..#../..#../..#../..#.."),
    ('Z', "####/...#/..#./.#../#.../#.../####"),
    ('a', "..../..../.##./...#/.###/#..#/.###"),
    ('b', "#.../#.../###./#..#/#..#/#..#/###."),
    ('c', "..../..../.###/#.../#.../#.../.###"),
    ('d', "...#/...#/.###/#..#/#..#/#..#/.###"),
    ('e', "..../..../.##./#..#/####/#.../.###"),
    ('f', "..#/.#./###/.#./.#./.#./.#."),
    ('g', "..../..../.###/#..#/#..#/.###/...#/###."),
    ('h', "#.../#.../###./#..#/#..#/#..#/#..#"),
    ('i', ".#/../##/.#/.#/.#/.#"),
    ('j', "..#/.../.##/..#/..#/..#/..#/##."),
    ('k', "#.../#.../#..#/#.#./##../#.#./#..#"),
    ('l', "##/.#/.#/.#/.#/.#/.#"),
    ('m', "...../...../####./#.#.#/#.#.#/#.#.#/#.#.#"),
    ('n', "..../..../###./#..#/#..#/#..#/#..#"),
    ('o', "..../..../.##./#..#/#..#/#..#/.##."),
    ('p', "..../..../###./#..#/#..#/###./#.../#..."),
    ('q', "..../..../.###/#..#/#..#/.###/...#/...#"),
    ('r', "..../..../#.##/##../#.../#.../#..."),
    ('s', "..../..../.###/#.../.##./...#/###."),
    ('t', ".#./.#./###/.#./.#./.#./..#"),
    ('u', "..../..../#..#/#..#/#..#/#..#/.###"),
    ('v', "..../..../#..#/#..#/#..#/.##./.##."),
    ('w', "...../...../#...#/#.#.#/#.#.#/#.#.#/.#.#."),
    ('x', "..../..../#..#/.##./.##./.##./#..#"),
    ('y', "..../..../#..#/#..#/#..#/.###/...#/.##."),
    ('z', "..../..../####/..#./.#../#.../####"),
    ('0', ".##./#..#/#.##/#..#/##.#/#..#/.##."),
    ('1', ".#./##./.#./.#./.#./.#./###"),
    ('2', ".##./#..#/...#/..#./.#../#.../####"),
    ('3', "###./...#/...#/.##./...#/...#/###."),
    ('4', "#..#/#..#/#..#/####/...#/...#/...#"),
    ('5', "####/#.../###./...#/...#/#..#/.##."),
    ('6', ".##./#.../#.../###./#..#/#..#/.##."),
    ('7', "####/...#/..#./..#./.#../.#../.#.."),
    ('8', ".##./#..#/#..#/.##./#..#/#..#/.##."),
    ('9', ".##./#..#/#..#/.###/...#/...#/.##."),
    ('.', "./././././.#"),
    (',', "./././././.#/#"),
    ('!', "#/#/#/#/#/./#"),
    ('?', ".##./#..#/...#/..#./.#../..../.#.."),
    ('\'', "#/#"),
    ('"', "#.#/#.#"),
    (':', "./././#/./#"),
    (';', "./././#/./#/#"),
    ('-', ".../.../.../###"),
    ('+', "..../..../.#../###./.#.."),
    ('/', "...#/...#/..#./.#../.#../#.../#..."),
    ('(', ".#/#./#./#./#./#./.#"),
    (')', "#./.#/.#/.#/.#/.#/#."),
    ('%', "#..#/...#/..#./.#../#.../#..#"),
    ('*', "/#.#/.#./#.#"),
    ('=', "..../..../###/.../###"),
    ('<', "../../.#/#./.#"),
    ('>', "../../#./.#/#."),
    ('#', ".#.#./#####/.#.#./#####/.#.#."),
    ('&', ".#../#.#./.#../#.#./#..#/.##."),
    ('_', "..../..../..../..../..../..../####"),
    ('~', "..../..../.#.#/#.#."),
    ('[', "##/#./#./#./#./#./##"),
    (']', "##/.#/.#/.#/.#/.#/##"),
    // special symbols: arrow cursor, heart, star, note
    // currency symbols for store prices
    ('$', "..#./.###/#.#./.##./..##/###./..#."),
    ('\u{20AC}', "..###/.#.../####./.#.../####./.#.../..###"),
    ('\u{A3}', "..##/.#../.#../###./.#../.#../####"),
    ('\u{A5}', "#...#/.#.#./..#../#####/..#../#####/..#.."),
    ('\u{20B9}', "####/..#./####/..#./##../.#../..#."),
    ('\u{25B6}', "#.../##../###./####/###./##../#..."),
    ('\u{2665}', "...../.#.#./#####/#####/.###./..#.."),
    ('\u{2605}', "..#../..#../#####/.###./.#.#./#...#"),
    ('\u{266A}', ".###/.#.#/.#.#/.#.#/##../##.."),
    ('\u{25BC}', "#####/.###./..#.."),
];

/// Extra glyphs for European languages: ligatures, special letters and punctuation.
const EXTRA: &[(char, &str)] = &[
    ('ı', "../../##/.#/.#/.#/.#"),
    ('ß', ".##./#..#/#.#./#.#./#..#/#..#/#.#."),
    ('æ', "...../...../.#.#./...##/.####/#.#../.####"),
    ('Æ', ".####/#.#../#.#../#####/#.#../#.#../#.###"),
    ('œ', "...../...../.#.#./#.#.#/#.###/#.#../.#.##"),
    ('Œ', ".####/#.#../#.#../#.###/#.#../#.#../.####"),
    ('ø', "..../...#/.##./#.##/##.#/#..#/.##./#..."),
    ('Ø', ".###/#..#/#.##/#.##/##.#/##.#/###."),
    ('ł', ".##./..#./..##/.##./..#./..#./..##"),
    ('Ł', ".#../.#../.#.#/.##./##../.#../.###"),
    ('ď', ".#.#/.#.#/.##./##../#.#./#.#./.##."),
    ('ť', ".#.#/.##./###./.#../.#../.#../..#."),
    ('«', "..../..../.#.#/#.#./.#.#"),
    ('»', "..../..../#.#./.#.#/#.#."),
    ('¿', ".#../..../.#../#.../#..#/.##."),
    ('¡', "#/./#/#/#/#/#"),
    ('’', "#/#"),
    ('‘', "#/#"),
    ('“', "#.#/#.#"),
    ('”', "#.#/#.#"),
    ('„', "./././././#.#/#.#"),
    ('…', "...../...../...../...../...../#.#.#"),
    ('–', "..../..../..../####"),
    ('—', "...../...../...../#####"),
    ('·', "./././#"),
    ('°', "###/#.#/###"),
    ('ʼ', "#/#"),
];

/// Cyrillic and Greek letters drawn in the same 5x7 style (shapes identical to Latin reuse those).
const SCRIPTS: &[(char, &str)] = &[
    // ---- Cyrillic capitals
    ('Б', "####/#.../#.../###./#..#/#..#/###."),
    ('Г', "####/#.../#.../#.../#.../#.../#..."),
    ('Д', ".###./.#.#./.#.#./.#.#./.#.#./#####/#...#"),
    ('Ж', "#.#.#/#.#.#/.###./..#../.###./#.#.#/#.#.#"),
    ('З', "###./...#/...#/.##./...#/...#/###."),
    ('И', "#..#/#..#/#.##/#.##/##.#/##.#/#..#"),
    ('Л', ".###/.#.#/.#.#/.#.#/.#.#/.#.#/##.#"),
    ('П', "####/#..#/#..#/#..#/#..#/#..#/#..#"),
    ('У', "#..#/#..#/#..#/.###/...#/...#/###."),
    ('Ф', "..#../.###./#.#.#/#.#.#/.###./..#../..#.."),
    ('Ц', "#..#./#..#./#..#./#..#./#..#./#####/....#"),
    ('Ч', "#..#/#..#/#..#/.###/...#/...#/...#"),
    ('Ш', "#.#.#/#.#.#/#.#.#/#.#.#/#.#.#/#.#.#/#####"),
    ('Щ', "#.#.#./#.#.#./#.#.#./#.#.#./#.#.#./######/.....#"),
    ('Ъ', "##../.#../.#../.##./.#.#/.#.#/.##."),
    ('Ы', "#...#/#...#/#...#/###.#/#.#.#/#.#.#/###.#"),
    ('Ь', "#.../#.../#.../###./#..#/#..#/###."),
    ('Э', "###./...#/...#/.###/...#/...#/###."),
    ('Ю', "#..#./#.#.#/#.#.#/###.#/#.#.#/#.#.#/#..#."),
    ('Я', ".###/#..#/#..#/.###/.#.#/#..#/#..#"),
    ('Є', ".###/#.../#.../###./#.../#.../.###"),
    ('Ґ', "...#/####/#.../#.../#.../#.../#..."),
    // ---- Cyrillic small
    ('б', "...#/.##./#.../###./#..#/#..#/.##."),
    ('в', "..../..../###./#..#/###./#..#/###."),
    ('г', "..../..../####/#.../#.../#.../#..."),
    ('д', "...../...../.###./.#.#./.#.#./#####/#...#"),
    ('ж', "...../...../#.#.#/.###./..#../.###./#.#.#"),
    ('з', "..../..../###./...#/.##./...#/###."),
    ('и', "..../..../#..#/#..#/#.##/##.#/#..#"),
    ('й', "#..#/.##./#..#/#..#/#.##/##.#/#..#"),
    ('к', "..../..../#..#/#.#./##../#.#./#..#"),
    ('л', "..../..../.###/.#.#/.#.#/.#.#/##.#"),
    ('м', "...../...../#...#/##.##/#.#.#/#...#/#...#"),
    ('н', "..../..../#..#/#..#/####/#..#/#..#"),
    ('п', "..../..../####/#..#/#..#/#..#/#..#"),
    ('т', "...../...../#####/..#../..#../..#../..#.."),
    ('ф', "..#../..#../.###./#.#.#/#.#.#/.###./..#../..#.."),
    ('ц', "...../...../#..#./#..#./#..#./#..#./#####/....#"),
    ('ч', "..../..../#..#/#..#/.###/...#/...#"),
    ('ш', "...../...../#.#.#/#.#.#/#.#.#/#.#.#/#####"),
    ('щ', "....../....../#.#.#./#.#.#./#.#.#./#.#.#./######/.....#"),
    ('ъ', "..../..../##../.#../.##./.#.#/.##."),
    ('ы', "...../...../#...#/#...#/###.#/#.#.#/###.#"),
    ('ь', "..../..../#.../#.../###./#..#/###."),
    ('э', "..../..../###./...#/.###/...#/###."),
    ('ю', "...../...../#..#./#.#.#/###.#/#.#.#/#..#."),
    ('я', "..../..../.###/#..#/.###/.#.#/#..#"),
    ('є', "..../..../.###/#.../###./#.../.###"),
    ('ґ', "..../...#/####/#.../#.../#.../#..."),
    // ---- Greek capitals
    ('Δ', "..#../..#../.#.#./.#.#./#...#/#...#/#####"),
    ('Θ', ".##./#..#/#..#/####/#..#/#..#/.##."),
    ('Λ', "..#../..#../.#.#./.#.#./#...#/#...#/#...#"),
    ('Ξ', "####/..../..../.##./..../..../####"),
    ('Σ', "####/#.../.#../..#./.#../#.../####"),
    ('Ψ', "#.#.#/#.#.#/#.#.#/.###./..#../..#../..#.."),
    ('Ω', ".###./#...#/#...#/#...#/.#.#./.#.#./##.##"),
    // ---- Greek small
    ('α', "..../..../.#.#/#.#./#.#./#.#./.#.#"),
    ('β', ".##./#..#/#..#/###./#..#/#..#/###./#..."),
    ('γ', "..../..../#..#/#..#/.#.#/..#./..#./.#.."),
    ('δ', ".##./#.../.#../.##./#..#/#..#/.##."),
    ('ε', "..../..../.###/#.../.##./#.../.###"),
    ('ζ', "####/..#./.#../#.../#.../.##./...#/..#."),
    ('η', "..../..../###./#..#/#..#/#..#/#..#/...#"),
    ('θ', ".##./#..#/#..#/####/#..#/#..#/.##."),
    ('ι', "../../#./#./#./#./.#"),
    ('λ', "#.../.#../.#../.#../#.#./#.#./#..#"),
    ('μ', "..../..../#..#/#..#/#..#/###./#.../#..."),
    ('ξ', ".###/#.../.##./#.../#.../.##./...#/..#."),
    ('π', "...../...../#####/.#.#./.#.#./.#.#./.#..#"),
    ('ρ', "..../..../.##./#..#/#..#/###./#.../#..."),
    ('σ', "..../..../.###/#.#./#..#/#..#/.##."),
    ('ς', "..../..../.###/#.../#.../.##./...#/..#."),
    ('τ', "..../..../####/.#../.#../.#../..##"),
    ('υ', "..../..../#..#/#..#/#..#/#..#/.##."),
    ('φ', "..#../..#../.###./#.#.#/#.#.#/.###./..#../..#.."),
    ('χ', "..../..../#..#/#..#/.##./.##./#..#/#..#"),
    ('ψ', "...../...../#.#.#/#.#.#/#.#.#/.###./..#../..#.."),
    ('ω', "...../...../.#.#./#...#/#.#.#/#.#.#/.#.#."),
];

/// Letters whose shape is exactly a Latin one.
const ALIAS: &[(char, char)] = &[
    ('А', 'A'), ('В', 'B'), ('Е', 'E'), ('К', 'K'), ('М', 'M'), ('Н', 'H'), ('О', 'O'), ('Р', 'P'), ('С', 'C'),
    ('Т', 'T'), ('Х', 'X'), ('І', 'I'), ('Ѕ', 'S'), ('Ј', 'J'),
    ('а', 'a'), ('е', 'e'), ('о', 'o'), ('р', 'p'), ('с', 'c'), ('у', 'y'), ('х', 'x'), ('і', 'i'), ('ј', 'j'), ('ѕ', 's'),
    ('Α', 'A'), ('Β', 'B'), ('Γ', 'Г'), ('Ε', 'E'), ('Ζ', 'Z'), ('Η', 'H'), ('Ι', 'I'), ('Κ', 'K'), ('Μ', 'M'),
    ('Ν', 'N'), ('Ο', 'O'), ('Π', 'П'), ('Ρ', 'P'), ('Τ', 'T'), ('Υ', 'Y'), ('Φ', 'Ф'), ('Χ', 'X'),
    ('κ', 'к'), ('ν', 'v'), ('ο', 'o'),
];

#[derive(Clone, Copy, PartialEq)]
enum Mark {
    Acute,
    Grave,
    Circumflex,
    Diaeresis,
    Tilde,
    Ring,
    Caron,
    Breve,
    Dot,
    DoubleAcute,
    Cedilla,
    CommaBelow,
    Ogonek,
}

impl Mark {
    /// (rows, below the letter?)
    fn shape(self) -> (&'static str, bool) {
        match self {
            Mark::Acute => ("..#/.#.", false),
            Mark::Grave => ("#../.#.", false),
            Mark::Circumflex => (".#./#.#", false),
            Mark::Diaeresis => ("#.#", false),
            Mark::Tilde => (".#.#/#.#.", false),
            Mark::Ring => (".#./#.#/.#.", false),
            Mark::Caron => ("#.#/.#.", false),
            Mark::Breve => ("#..#/.##.", false),
            Mark::Dot => ("#", false),
            Mark::DoubleAcute => (".#.#/#.#.", false),
            Mark::Cedilla => (".#/#.", true),
            Mark::CommaBelow => (".#/#.", true),
            Mark::Ogonek => ("#./.#", true),
        }
    }
}

/// Accented letters built from a base letter plus a mark.
fn decompose(ch: char) -> Option<(char, Mark)> {
    use Mark::*;
    const T: &[(&str, &str, Mark)] = &[
        ("áéóúýćńśźÁÉÓÚÝĆŃŚŹ", "aeouycnszAEOUYCNSZ", Acute),
        ("íÍ", "ıI", Acute),
        ("άέήίόύώ", "αεηιουω", Acute),
        ("ΆΈΉΊΌΎΏ", "ΑΕΗΙΟΥΩ", Acute),
        ("àèòùÀÈÒÙ", "aeouAEOU", Grave),
        ("ìÌ", "ıI", Grave),
        ("âêôûÂÊÔÛ", "aeouAEOU", Circumflex),
        ("îÎ", "ıI", Circumflex),
        ("äëöüÿÄËÖÜŸёЁ", "aeouyAEOUYеЕ", Diaeresis),
        ("ïÏїЇϊϋΐΰ", "ıIıIιυιυ", Diaeresis),
        ("ãõñÃÕÑ", "aonAON", Tilde),
        ("åůÅŮ", "auAU", Ring),
        ("čěňřšžČĎĚŇŘŠŤŽ", "cenrszCDENRSTZ", Caron),
        ("ăğĂĞ", "agAG", Breve),
        ("żŻİ", "zZI", Dot),
        ("őűŐŰ", "ouOU", DoubleAcute),
        ("çşţÇŞŢ", "cstCST", Cedilla),
        ("șțȘȚ", "stST", CommaBelow),
        ("ąęĄĘ", "aeAE", Ogonek),
    ];
    for (chars, bases, m) in T {
        if let Some(i) = chars.chars().position(|c| c == ch) {
            return bases.chars().nth(i).map(|b| (b, *m));
        }
    }
    None
}

/// One glyph in the CJK fonts (Fusion Pixel 10px: ja / zh_hans / ko glyph variants).
#[derive(Clone, Copy)]
struct CjkGlyph {
    sx: f32,
    sy: f32,
    adv: f32,
    xoff: f32,
    top: f32,
    w: f32,
    h: f32,
}

struct CjkSet {
    lang: &'static str,
    tex: Texture2D,
    glyphs: std::collections::HashMap<char, CjkGlyph>,
}

impl CjkSet {
    /// assets/fonts/cjk_<lang>.bin, written by tools/cjk_font.py
    fn load(lang: &'static str, data: &[u8]) -> Option<Self> {
        if data.len() < 7 || &data[0..4] != b"TOEF" {
            return None;
        }
        let n = u16::from_le_bytes([data[5], data[6]]) as usize;
        const CELL: usize = 16;
        const COLS: usize = 64;
        let rows = n.div_ceil(COLS).max(1);
        let mut c = Canvas::new(COLS * CELL, rows * CELL);
        let mut glyphs = std::collections::HashMap::new();
        let mut p = 7;
        for i in 0..n {
            if p + 9 > data.len() {
                break;
            }
            let cp = u32::from_le_bytes([data[p], data[p + 1], data[p + 2], data[p + 3]]);
            let (adv, xoff, top, w, h) = (data[p + 4], data[p + 5] as i8, data[p + 6] as i8, data[p + 7] as usize, data[p + 8] as usize);
            p += 9;
            let bpr = w.div_ceil(8);
            let (cx, cy) = ((i % COLS) * CELL, (i / COLS) * CELL);
            for y in 0..h {
                for x in 0..w.min(CELL) {
                    let byte = data.get(p + y * bpr + x / 8).copied().unwrap_or(0);
                    if byte & (0x80 >> (x % 8)) != 0 && y < CELL {
                        c.set((cx + x) as i32, (cy + y) as i32, WHITE);
                    }
                }
            }
            p += bpr * h;
            if let Some(ch) = char::from_u32(cp) {
                glyphs.insert(ch, CjkGlyph { sx: cx as f32, sy: cy as f32, adv: adv as f32, xoff: xoff as f32, top: top as f32, w: w.min(CELL) as f32, h: h.min(CELL) as f32 });
            }
        }
        Some(CjkSet { lang, tex: c.to_texture(), glyphs })
    }
}

pub struct Font {
    tex: Texture2D,
    /// (atlas x, atlas y, width) of each built-in glyph; atlas cells are 8x12 with 2 rows of
    /// headroom above the letter for accents on capitals
    rects: std::collections::HashMap<char, (f32, f32, f32)>,
    cjk: Vec<CjkSet>,
}

pub const LINE_H: f32 = 10.0;
const CELL_W: usize = 8;
const CELL_H: usize = 12;
const TOP: i32 = 2;

fn is_wrap_cjk(ch: char) -> bool {
    // Chinese / Japanese can break between any two characters (Korean wraps at spaces)
    matches!(ch as u32, 0x2E80..=0x2FFF | 0x3040..=0x30FF | 0x3400..=0x4DBF | 0x4E00..=0x9FFF | 0xF900..=0xFAFF)
}

/// Never start a line with these.
fn is_closing(ch: char) -> bool {
    "。、，．！？：；」』）〉》】…ー～・,.!?:;)]}\"'’”»".contains(ch)
}

/// Never end a line with these.
fn is_opening(ch: char) -> bool {
    "「『（〈《【([{\"“„«¿¡".contains(ch)
}

impl Font {
    pub fn new() -> Self {
        // gather every glyph as rows of '#'/'.' with its first row's position (0 = cap top)
        let mut pixels: Vec<(char, Vec<(i32, i32)>, i32)> = Vec::new();
        let rows_of = |data: &str| -> (Vec<(i32, i32)>, i32) {
            let rows: Vec<&str> = data.split('/').collect();
            let w = rows.iter().map(|r| r.len()).max().unwrap_or(1) as i32;
            let mut px = vec![];
            for (y, row) in rows.iter().enumerate() {
                for (x, p) in row.chars().enumerate() {
                    if p == '#' {
                        px.push((x as i32, y as i32));
                    }
                }
            }
            (px, w)
        };
        let mut shapes: std::collections::HashMap<char, (Vec<(i32, i32)>, i32)> = std::collections::HashMap::new();
        for (ch, data) in GLYPHS.iter().chain(EXTRA).chain(SCRIPTS) {
            shapes.insert(*ch, rows_of(data));
        }
        for (ch, src) in ALIAS {
            if let Some(s) = shapes.get(src).cloned() {
                shapes.insert(*ch, s);
            }
        }
        // accented letters
        let composed: Vec<char> = "áéóúýćńśźÁÉÓÚÝĆŃŚŹíÍάέήίόύώΆΈΉΊΌΎΏàèòùÀÈÒÙìÌâêôûÂÊÔÛîÎäëöüÿÄËÖÜŸёЁïÏїЇϊϋΐΰãõñÃÕÑåůÅŮčěňřšžČĎĚŇŘŠŤŽăğĂĞżŻİőűŐŰçşţÇŞŢșțȘȚąęĄĘ"
            .chars()
            .collect();
        for ch in composed {
            let Some((base, mark)) = decompose(ch) else { continue };
            let Some((bpx, bw)) = shapes.get(&base).cloned() else { continue };
            let (mrows, below) = mark.shape();
            let (mpx, mw) = rows_of(mrows);
            let mh = mrows.split('/').count() as i32;
            let w = bw.max(mw);
            let mx = (w - mw) / 2 + if below && mark == Mark::Ogonek { (bw - mw).max(0) / 2 } else { 0 };
            let top = bpx.iter().map(|p| p.1).min().unwrap_or(0);
            let bottom = bpx.iter().filter(|p| p.1 <= 6).map(|p| p.1).max().unwrap_or(6);
            let my = if below { bottom + 1 } else { top - mh.max(1) };
            let mut px = bpx.clone();
            for (x, y) in mpx {
                px.push((x + mx, y + my));
            }
            shapes.insert(ch, (px, w));
        }
        for (ch, (px, w)) in shapes {
            pixels.push((ch, px, w));
        }
        pixels.sort_by_key(|p| p.0);
        const COLS: usize = 64;
        let rows = pixels.len().div_ceil(COLS);
        let mut c = Canvas::new(COLS * CELL_W, rows * CELL_H);
        let mut rects = std::collections::HashMap::new();
        for (i, (ch, px, w)) in pixels.iter().enumerate() {
            let (ox, oy) = ((i % COLS) * CELL_W, (i / COLS) * CELL_H);
            for (x, y) in px {
                let yy = y + TOP;
                if *x < CELL_W as i32 && (0..CELL_H as i32).contains(&yy) {
                    c.set(ox as i32 + x, oy as i32 + yy, WHITE);
                }
            }
            rects.insert(*ch, (ox as f32, oy as f32, (*w).min(CELL_W as i32) as f32));
        }
        let mut cjk = vec![];
        for (lang, data) in [
            ("ja", &include_bytes!("../../assets/fonts/cjk_ja.bin")[..]),
            ("zh", &include_bytes!("../../assets/fonts/cjk_zh.bin")[..]),
            ("ko", &include_bytes!("../../assets/fonts/cjk_ko.bin")[..]),
        ] {
            if let Some(set) = CjkSet::load(lang, data) {
                cjk.push(set);
            }
        }
        Font { tex: c.to_texture(), rects, cjk }
    }

    /// CJK glyph for a character, preferring the current language's font (regional glyph forms).
    fn cjk_glyph(&self, ch: char) -> Option<(&CjkSet, CjkGlyph)> {
        let cur = crate::i18n::current();
        fn pick(set: &CjkSet, ch: char) -> Option<(&CjkSet, CjkGlyph)> {
            set.glyphs.get(&ch).map(|g| (set, *g))
        }
        self.cjk.iter().find(|s| s.lang == cur).and_then(|s| pick(s, ch)).or_else(|| self.cjk.iter().find_map(|s| pick(s, ch)))
    }

    /// True if the font can draw this character (space counts).
    pub fn has_glyph(&self, ch: char) -> bool {
        ch == ' ' || self.rects.contains_key(&ch) || self.cjk_glyph(ch).is_some()
    }

    /// Height of one text line in running text: CJK gets a pixel more leading.
    pub fn line_h(&self) -> f32 {
        if crate::i18n::is_cjk() { 11.0 } else { LINE_H }
    }

    pub fn char_w(&self, ch: char) -> f32 {
        if ch == ' ' {
            return 3.0;
        }
        if let Some(r) = self.rects.get(&ch) {
            return r.2 + 1.0;
        }
        if let Some((_, g)) = self.cjk_glyph(ch) {
            return g.adv;
        }
        4.0
    }

    /// Width of the text as drawn (in the current language).
    pub fn width(&self, s: &str) -> f32 {
        self.width_raw(crate::i18n::tr(s))
    }

    fn width_raw(&self, s: &str) -> f32 {
        s.chars().map(|c| self.char_w(c)).sum::<f32>() - 1.0
    }

    /// Draw text (translated into the current language).
    pub fn draw(&self, s: &str, x: f32, y: f32, col: Color) {
        self.draw_raw(crate::i18n::tr(s), x, y, col, 1.0);
    }

    fn draw_raw(&self, s: &str, x: f32, y: f32, col: Color, scale: f32) {
        let mut cx = x.round();
        let y = y.round();
        for ch in s.chars() {
            if let Some((ox, oy, w)) = self.rects.get(&ch) {
                draw_texture_ex(
                    &self.tex,
                    cx,
                    y - TOP as f32 * scale,
                    col,
                    DrawTextureParams {
                        source: Some(Rect::new(*ox, *oy, *w, CELL_H as f32)),
                        dest_size: Some(vec2(*w * scale, CELL_H as f32 * scale)),
                        ..Default::default()
                    },
                );
            } else if let Some((set, g)) = self.cjk_glyph(ch) {
                // 10px CJK cell on the 10px text line
                draw_texture_ex(
                    &set.tex,
                    cx + g.xoff * scale,
                    y + g.top * scale,
                    col,
                    DrawTextureParams {
                        source: Some(Rect::new(g.sx, g.sy, g.w, g.h)),
                        dest_size: Some(vec2(g.w * scale, g.h * scale)),
                        ..Default::default()
                    },
                );
            }
            cx += self.char_w(ch) * scale;
        }
    }

    pub fn draw_scaled(&self, s: &str, x: f32, y: f32, scale: f32, col: Color) {
        self.draw_raw(crate::i18n::tr(s), x, y, col, scale);
    }

    /// Scaled text exactly as given, never translated (the game's logo).
    pub fn draw_scaled_untranslated(&self, s: &str, x: f32, y: f32, scale: f32, col: Color) {
        self.draw_raw(s, x, y, col, scale);
    }

    /// Width of text exactly as given (not translated).
    pub fn width_untranslated(&self, s: &str) -> f32 {
        self.width_raw(s)
    }

    /// Text with a dark drop shadow, the classic JRPG look.
    pub fn draw_sh(&self, s: &str, x: f32, y: f32, col: Color) {
        self.draw_sh_untranslated(crate::i18n::tr(s), x, y, col);
    }

    /// Drop-shadow text exactly as given (already translated).
    pub fn draw_sh_untranslated(&self, s: &str, x: f32, y: f32, col: Color) {
        self.draw_raw(s, x + 1.0, y + 1.0, Color::new(0.0, 0.0, 0.05, 0.85 * col.a), 1.0);
        self.draw_raw(s, x, y, col, 1.0);
    }

    pub fn draw_center(&self, s: &str, cx: f32, y: f32, col: Color) {
        let s = crate::i18n::tr(s);
        self.draw_sh(s, (cx - self.width_raw(s) / 2.0).round(), y, col);
    }

    pub fn draw_right(&self, s: &str, rx: f32, y: f32, col: Color) {
        let s = crate::i18n::tr(s);
        self.draw_sh(s, (rx - self.width_raw(s)).round(), y, col);
    }

    /// Wrap (translated) text into lines no wider than `max_w`. Honors explicit '\n'. Breaks at
    /// spaces, and between Chinese/Japanese characters (never before closing punctuation).
    pub fn wrap(&self, s: &str, max_w: f32) -> Vec<String> {
        let s = crate::i18n::tr(s);
        let mut out = Vec::new();
        for para in s.split('\n') {
            // tokens: (text, preceded by a space)
            let mut toks: Vec<(String, bool)> = vec![];
            let mut cur = String::new();
            let mut cur_sp = false;
            let mut pending_sp = false;
            for ch in para.chars() {
                if ch == ' ' {
                    if !cur.is_empty() {
                        toks.push((std::mem::take(&mut cur), cur_sp));
                    }
                    pending_sp = true;
                    continue;
                }
                if !cur.is_empty() {
                    let last = cur.chars().last().unwrap();
                    let boundary = (is_wrap_cjk(ch) || is_wrap_cjk(last)) && !is_closing(ch) && !is_opening(last);
                    if boundary {
                        toks.push((std::mem::take(&mut cur), cur_sp));
                    }
                }
                if cur.is_empty() {
                    cur_sp = pending_sp;
                    pending_sp = false;
                }
                cur.push(ch);
            }
            if !cur.is_empty() {
                toks.push((cur, cur_sp));
            }
            let mut line = String::new();
            for (tok, sp) in toks {
                let cand = if line.is_empty() { tok.clone() } else if sp { format!("{line} {tok}") } else { format!("{line}{tok}") };
                if self.width_raw(&cand) > max_w && !line.is_empty() {
                    out.push(std::mem::take(&mut line));
                    line = tok;
                } else {
                    line = cand;
                }
            }
            out.push(line);
        }
        out
    }
}
