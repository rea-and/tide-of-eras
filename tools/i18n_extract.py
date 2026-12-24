#!/usr/bin/env python3
"""Collect every player-facing English string into lang/en.txt (the translation catalog).

At runtime (src/i18n.rs) a string is translated by the FNV-1a hash of its English text, so the
catalog lists each source string once, in story order, with its hash and a little context:

    # src/content/story/ch1.rs
    @3f1c0a92 Some say time is a river.
    @0b7d55e1 [Odile] Take your boathook.

`[Speaker]` is context only (dialogue). A translation file lang/<code>.txt has the same `@hash`
lines with the translated text (no speaker). Re-run after adding text; tools/i18n_check.py lists
what is missing in each language.
"""
import os, re, sys

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
FILES = [
    "src/content/story/ch1.rs", "src/content/story/ch2.rs", "src/content/story/ch3.rs",
    "src/content/story/ch4.rs", "src/content/story/side.rs", "src/content/story/mod.rs",
    "src/content/data.rs", "src/content/world.rs", "src/content/maps.rs",
    "src/game/mod.rs", "src/game/field.rs", "src/game/events.rs", "src/game/menus.rs",
    "src/game/battle/mod.rs", "src/game/battle/menu.rs", "src/game/battle/action.rs", "src/game/battle/draw.rs",
    "src/game/party.rs",
    "src/game/journal.rs", "src/game/hints.rs", "src/game/unlock.rs",
    "src/engine/input.rs", "src/engine/touch.rs", "src/app.rs",
]
# strings that reach the screen from Java (platforms/android/java/Billing.java)
EXTRA = [
    "Purchase cancelled.", "Google Play is not available right now.",
    "The store isn't ready yet. Please try again in a moment.",
]
STR = re.compile(r'"((?:[^"\\]|\\.)*)"')
SAY = re.compile(r'\b(?:say|ask|Say|Ask)\(\s*"((?:[^"\\]|\\.)*)"\s*,\s*"((?:[^"\\]|\\.)*)"')


def fnv(s: str) -> str:
    h = 0x811C9DC5
    for b in s.encode("utf-8"):
        h = ((h ^ b) * 0x01000193) & 0xFFFFFFFF
    return f"{h:08x}"


JUNK = re.compile(r"^English$|\{MAGIC\}|\\n.*\{\}|\{\}.*\\n|on solid|out of bounds|missing rows|warp target|^move \{\}|^\{\} -> ")


def player_facing(s: str) -> bool:
    if JUNK.search(s):
        return False
    if len(s) < 2 or s.startswith("#") or "{:" in s or "\\n" in s and " " not in s:
        return False
    if re.fullmatch(r"[a-z0-9_./\-]+", s):  # ids, flags, map names, sfx
        return False
    if re.fullmatch(r"[A-Za-z0-9_]+_[A-Za-z0-9_]+", s):
        return False
    if " " in s and re.search(r"[A-Za-z]", s):
        return True
    return bool(re.fullmatch(r"[A-Z][A-Za-z'\-!?.:]+", s))


def unescape(s: str) -> str:
    """Rust string-literal escapes -> the runtime text (what gets hashed)."""
    return s.encode("utf-8").decode("unicode_escape").encode("latin-1").decode("utf-8") if "\\" in s else s


def main():
    out, seen = [], set()
    for rel in FILES:
        path = os.path.join(ROOT, rel)
        if not os.path.exists(path):
            continue
        src = open(path, encoding="utf-8").read()
        # drop test modules (always last in a file) and comments
        src = src.split("#[cfg(test)]\nmod tests")[0]
        src = re.sub(r"//[^\n]*", "", src)
        speakers = {m.start(2): m.group(1) for m in SAY.finditer(src)}
        block = []
        for m in STR.finditer(src):
            s = m.group(1)
            if not player_facing(s) or s in seen:
                continue
            seen.add(s)
            who = speakers.get(m.start(1) + 0)
            block.append((who, s))
        if block:
            out.append(f"# {rel}")
            for who, s in block:
                out.append(f"@{fnv(unescape(s))} [{who}] {s}" if who else f"@{fnv(unescape(s))} {s}")
            out.append("")
    out.append("# platforms/android/java/Billing.java")
    for s in EXTRA:
        if s not in seen:
            out.append(f"@{fnv(s)} {s}")
    open(os.path.join(ROOT, "lang/en.txt"), "w", encoding="utf-8").write("\n".join(out) + "\n")
    ids = [l[1:9] for l in out if l.startswith("@")]
    assert len(ids) == len(set(ids)), "hash collision"
    print(f"lang/en.txt: {len(ids)} strings, {sum(len(l.split()) - 1 for l in out if l.startswith('@'))} words")


if __name__ == "__main__":
    main()
