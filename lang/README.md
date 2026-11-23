# Translations

The game ships in 22 languages: English plus es, pt (Brazil), fr, de, it, nl, pl, cs, ro, hu, sv, da, nb, fi,
el, tr, ru, uk, ja, ko, zh (Simplified).

- `en.txt` is the catalog of every player-facing English string, written by `tools/i18n_extract.py`.
  Each line is `@<FNV-1a hash of the English> text`; `[Speaker]` is context for translators only.
- `<code>.txt` holds one `@hash translation` line per string. Files are embedded at build time
  (`build.rs`); a language without a file is not offered.
- At runtime (`src/i18n.rs`) the font translates every string it draws or wraps, so plain literals need
  no code changes. Text built with `format!` must use `i18n::trf("Found {}!", &[name])` instead
  (translations may reorder with `{1}` `{2}`). `{A}` `{B}` `{M}` `{OK}` `{MOVE}` `{RUN}` `{MENU}` are
  replaced with the current device's button names after translation.
- Language choice: Options > Language (Auto = system language). On Android 13+ the per-app language in
  Settings > Apps > Tide of Eras > Language works too (`platforms/android/res/xml/locales_config.xml`).
  `TOE_LANG=de` overrides the system language for testing; `--shot ... lang=de` for screenshots.

## Workflow after changing or adding text

```sh
python3 tools/i18n_extract.py      # refresh en.txt
python3 tools/i18n_check.py        # per language: missing ids, placeholder/charset errors, long UI labels
# translate the missing ids into lang/<code>.txt, then:
python3 tools/cjk_font.py          # rebuild the CJK glyph subsets if ja/ko/zh changed
```

## Fonts

Latin, accented letters (built from base letter + mark), Cyrillic and Greek are drawn in the game's own
pixel font (`src/engine/font.rs`). Chinese, Japanese and Korean use Fusion Pixel Font 10px (SIL Open Font
License 1.1, `assets/fonts/OFL-FusionPixel.txt`), subset to the characters the translations use
(`assets/fonts/cjk_*.bin`, made by `tools/cjk_font.py`).

The translations were machine-made with game context and checked for consistency; a review by a native
speaker is recommended before a large launch in each market.
