#!/usr/bin/env python3
"""Check translation files against lang/en.txt.

    tools/i18n_check.py            # every lang/*.txt
    tools/i18n_check.py de fr      # some languages

Reports per language: missing / unknown ids, placeholders that don't match the English
({} {1} {A} {B} {M} {MOVE} {RUN} {MENU} {OK} {title}), characters the game's fonts can't draw,
and short UI strings that grew too long for their boxes. Exit code 1 if anything is wrong
(length notes are warnings only).
"""
import os, re, sys

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
CJK = {"ja", "ko", "zh"}
LATIN_EXTRA = (
    "àáâãäåæçèéêëìíîïñòóôõöøùúûüýÿœßğışăâîșțşţąćęłńśźżčďěňřšťůžőű"
    "ÀÁÂÃÄÅÆÇÈÉÊËÌÍÎÏÑÒÓÔÕÖØÙÚÛÜÝŸŒĞİŞĂȘȚŢĄĆĘŁŃŚŹŻČĎĚŇŘŠŤŮŽŐŰ"
)
CYR = "".join(chr(c) for c in range(0x410, 0x450)) + "ЁёІіЇїЄєҐґʼ"
GREEK = "".join(chr(c) for c in range(0x391, 0x3CA) if c != 0x3A2) + "άέήίόύώϊϋΐΰΆΈΉΊΌΎΏ"
PUNCT = "«»¿¡’‘“”„…–—·°"
BASE = set(chr(c) for c in range(0x20, 0x7F)) | set(LATIN_EXTRA) | set(CYR) | set(GREEK) | set(PUNCT) | {"€", "£", "¥"}
PH = re.compile(r"\{[A-Za-z0-9]*\}")


def is_cjk(ch):
    o = ord(ch)
    return (0x3000 <= o <= 0x30FF or 0x3400 <= o <= 0x4DBF or 0x4E00 <= o <= 0x9FFF or 0xAC00 <= o <= 0xD7AF
            or 0x1100 <= o <= 0x11FF or 0x3130 <= o <= 0x318F or 0xFF00 <= o <= 0xFFEF)


def width(s):
    return sum(10 if is_cjk(c) else 5 for c in s)


def load(path):
    entries, ctx = {}, {}
    section = ""
    for line in open(path, encoding="utf-8"):
        line = line.rstrip("\n")
        if line.startswith("# "):
            section = line[2:]
        if line.startswith("@") and len(line) > 9:
            hid, text = line[1:9], line[10:]
            text = re.sub(r"^\[[^\]]*\] ", "", text) if path.endswith("en.txt") else text
            entries[hid] = text
            ctx[hid] = section
    return entries, ctx


def placeholders(s):
    """English uses {} in order; translations may use {} or {1} {2}... to reorder."""
    named = sorted(p for p in PH.findall(s) if p != "{}" and not re.fullmatch(r"\{\d+\}", p))
    count = len([p for p in PH.findall(s) if p == "{}" or re.fullmatch(r"\{\d+\}", p)])
    return named, count


def main():
    en, ctx = load(os.path.join(ROOT, "lang/en.txt"))
    langs = sys.argv[1:] or sorted(f[:-4] for f in os.listdir(os.path.join(ROOT, "lang")) if f.endswith(".txt") and f != "en.txt")
    bad = False
    for lang in langs:
        path = os.path.join(ROOT, "lang", f"{lang}.txt")
        if not os.path.exists(path):
            print(f"{lang}: no file")
            bad = True
            continue
        tr, _ = load(path)
        missing = [h for h in en if h not in tr]
        unknown = [h for h in tr if h not in en]
        errors, warns = [], []
        for h, t in tr.items():
            if h not in en:
                continue
            e = en[h]
            if not t.strip():
                errors.append(f"@{h} empty")
                continue
            if placeholders(e) != placeholders(t):
                errors.append(f"@{h} placeholders differ: {e!r} -> {t!r}")
            chars = {c for c in t if c not in BASE and not (lang in CJK and is_cjk(c))}
            if chars:
                errors.append(f"@{h} unsupported characters {''.join(sorted(chars))!r}: {t!r}")
            short_ui = len(e) <= 20 and not ctx[h].startswith("src/content/story")
            if short_ui and width(t) > max(width(e) * 1.6, width(e) + 30, 70):
                warns.append(f"@{h} long for a UI label ({width(t)}px vs {width(e)}px): {e!r} -> {t!r}")
        print(f"{lang}: {len(tr)}/{len(en)} translated, {len(missing)} missing, {len(unknown)} unknown ids, {len(errors)} errors, {len(warns)} length warnings")
        for m in missing[:20]:
            print(f"  missing @{m} {en[m]!r}")
        for u in unknown[:10]:
            print(f"  unknown @{u}")
        for x in errors[:40]:
            print("  " + x)
        for w in warns[:40]:
            print("  warn " + w)
        bad |= bool(missing or unknown or errors)
    sys.exit(1 if bad else 0)


if __name__ == "__main__":
    main()
