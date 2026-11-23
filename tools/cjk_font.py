#!/usr/bin/env python3
"""Build the small CJK pixel-font files the game embeds (assets/fonts/cjk_<lang>.bin).

Only the characters a translation actually uses are kept, so each file is a few tens of KB.
Source font: Fusion Pixel Font 10px monospaced (fits the game's 10px text rows) (TakWolf; SIL Open Font License 1.1, licence copied
to assets/fonts/), its ja, zh_hans and ko variants (regional glyph forms). It merges Ark Pixel with
other open pixel fonts, so it covers common Chinese characters and every Hangul syllable.
It is downloaded once into target/fontcache by this script.

    tools/cjk_font.py           # rebuild after lang/ja.txt, lang/ko.txt or lang/zh.txt change

File format (little endian): b"TOEF", u8 ascent, u16 count, then per glyph:
u32 codepoint, u8 advance, i8 x offset, i8 top (from the 10px cell top), u8 w, u8 h,
then h rows of ceil(w/8) bytes, MSB = leftmost pixel.
"""
import io, os, re, struct, sys, urllib.request, zipfile

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
CACHE = os.path.join(ROOT, "target", "fontcache")
OUT = os.path.join(ROOT, "assets", "fonts")
FUSION = "https://github.com/TakWolf/fusion-pixel-font/releases/download/2026.11.10/fusion-pixel-font-10px-monospaced-bdf-v2026.11.10.zip"
# shown in the Language menu whatever the current language
NAMES = "日本語한국어简体中文"
# punctuation the translators may use
PUNCT = "。、，．！？：；「」『』（）〈〉《》【】…—～・ー‥“”‘’·「」％＋－＝"


def fetch(url, dest_dir, member_pattern):
    os.makedirs(dest_dir, exist_ok=True)
    found = [f for f in os.listdir(dest_dir) if re.search(member_pattern, f)]
    if found:
        return os.path.join(dest_dir, found[0])
    print(f"downloading {url}")
    data = urllib.request.urlopen(url).read()
    with zipfile.ZipFile(io.BytesIO(data)) as z:
        for n in z.namelist():
            base = os.path.basename(n)
            if re.search(member_pattern, base) or base in ("OFL.txt", "LICENSE.txt"):
                with open(os.path.join(dest_dir, base), "wb") as f:
                    f.write(z.read(n))
    found = [f for f in os.listdir(dest_dir) if re.search(member_pattern, f)]
    return os.path.join(dest_dir, found[0])


def parse_bdf(path):
    ascent, glyphs = 10, {}
    cur = None
    rows = None
    for line in open(path, encoding="latin-1"):
        p = line.split()
        if not p:
            continue
        k = p[0]
        if k == "FONT_ASCENT":
            ascent = int(p[1])
        elif k == "STARTCHAR":
            cur = {}
        elif k == "ENCODING" and cur is not None:
            cur["cp"] = int(p[1])
        elif k == "DWIDTH" and cur is not None:
            cur["adv"] = int(p[1])
        elif k == "BBX" and cur is not None:
            cur["w"], cur["h"], cur["x"], cur["y"] = map(int, p[1:5])
        elif k == "BITMAP":
            rows = []
        elif k == "ENDCHAR":
            cur["rows"] = rows
            glyphs[cur["cp"]] = cur
            cur, rows = None, None
        elif rows is not None:
            rows.append(bytes.fromhex(k))
    return ascent, glyphs


def used_chars(lang):
    path = os.path.join(ROOT, "lang", f"{lang}.txt")
    s = open(path, encoding="utf-8").read() if os.path.exists(path) else ""
    return {c for c in s + NAMES + PUNCT if ord(c) > 0x2000}


def build(lang, bdf, extra_bdf=None):
    ascent, glyphs = parse_bdf(bdf)
    extra = parse_bdf(extra_bdf)[1] if extra_bdf else {}
    chars = sorted(used_chars(lang))
    out = bytearray(b"TOEF") + struct.pack("<BH", ascent, 0)
    n, missing = 0, []
    for c in chars:
        g = glyphs.get(ord(c)) or extra.get(ord(c))
        if not g:
            missing.append(c)
            continue
        bpr = (g["w"] + 7) // 8
        top = ascent - (g["y"] + g["h"])
        out += struct.pack("<IBbbBB", ord(c), g["adv"], g["x"], top, g["w"], g["h"])
        for r in g["rows"]:
            out += r[:bpr].ljust(bpr, b"\0")
        n += 1
    struct.pack_into("<H", out, 5, n)
    os.makedirs(OUT, exist_ok=True)
    with open(os.path.join(OUT, f"cjk_{lang}.bin"), "wb") as f:
        f.write(out)
    print(f"cjk_{lang}.bin: {n} glyphs, {len(out) // 1024} KB" + (f", missing {''.join(missing)!r}" if missing else ""))


def main():
    d = os.path.join(CACHE, "fusion10")
    ja = fetch(FUSION, d, r"10px-monospaced-ja\.bdf$")
    zh = fetch(FUSION, d, r"10px-monospaced-zh_hans\.bdf$")
    ko = fetch(FUSION, d, r"10px-monospaced-ko\.bdf$")
    os.makedirs(OUT, exist_ok=True)
    for old in ("OFL-ArkPixel.txt", "OFL-Galmuri.txt"):
        if os.path.exists(os.path.join(OUT, old)):
            os.remove(os.path.join(OUT, old))
    lic = os.path.join(d, "OFL.txt")
    if os.path.exists(lic):
        open(os.path.join(OUT, "OFL-FusionPixel.txt"), "wb").write(open(lic, "rb").read())
    build("ja", ja)
    build("zh", zh)
    build("ko", ko)


if __name__ == "__main__":
    main()
