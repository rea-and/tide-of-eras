<p align="center">
  <img src="docs/images/banner.jpg" alt="Tide of Eras: Five Bells. Five Ages. One Tide.">
</p>

<p align="center">
  <strong>A complete 16-bit-style time-travel RPG, written in Rust, with every sprite, song and map made in code.</strong>
</p>

<p align="center">
  <a href="https://github.com/rea-and/tide-of-eras/actions/workflows/ci.yml"><img src="https://github.com/rea-and/tide-of-eras/actions/workflows/ci.yml/badge.svg" alt="CI status"></a>
  <a href="https://github.com/rea-and/tide-of-eras/releases/latest"><img src="https://img.shields.io/github/v/release/rea-and/tide-of-eras?color=e0a030" alt="Latest release"></a>
  <a href="LICENSE"><img src="https://img.shields.io/badge/license-MIT-blue" alt="MIT license"></a>
  <img src="https://img.shields.io/badge/platforms-macOS%20%7C%20Android-555" alt="Platforms: macOS and Android">
  <img src="https://img.shields.io/badge/languages-22-555" alt="22 languages">
</p>

<p align="center">
  <a href="https://github.com/rea-and/tide-of-eras/releases/latest"><strong>Download</strong></a> ·
  <a href="#build-from-source">Build</a> ·
  <a href="#controls">Controls</a> ·
  <a href="#development">Development</a>
</p>

The bell at the bottom of Saltmere Bay has slept for six hundred years. Today they raise it. Today it rings.

Follow Wren, a lighthouse keeper's grandson, Izzy, an engineer, and Sela, a priestess from six centuries in the past, as
they chase the voice of a sunken bell through the ages of one coastline.

<table>
  <tr>
    <td><img src="docs/images/saltmere.jpg" alt="The village of Saltmere on festival day"></td>
    <td><img src="docs/images/battle.jpg" alt="Choosing a Dual Tech in a kelp forest battle"></td>
  </tr>
  <tr>
    <td><img src="docs/images/frozen-city.jpg" alt="The bay frozen solid, centuries later"></td>
    <td><img src="docs/images/hollow-tide.jpg" alt="A Triple Tech in the Hollow Tide"></td>
  </tr>
</table>

## Features

- **A finished story in four chapters**, with side quests, world maps and an optional superboss.
- **Battles on the field map** with active-time gauges. Heroes can *Wait* for each other to unleash Dual and Triple Techs.
- **Everything is made in code**: pixel art, a synthesised 26-song soundtrack, sound effects, maps and cutscenes. The only bundled assets are the pixel fonts for Chinese, Japanese and Korean.
- **Two screen formats**: a 4:3 frame (256×224) and 16:9 widescreen (320×180), switchable at any time.
- **Keyboard, gamepad and touch** controls, with on-screen prompts that match the device in use.
- **Autosave and three save slots**, with a backup that takes over if a save file is damaged.
- **22 languages**, following the system language by default.

| Chapter | Era | Where it takes you |
|---|---|---|
| 1. The Drowned Bell | 1206 and 606 | A fishing village on festival day, a kelp forest, reef caves |
| 2. The Ember Bell | 88 | A volcanic island where forge-folk cast the first Bell |
| 3. The Frost Bell | 1650 | The same bay frozen solid, and the last city on the ice |
| 4. The Hollow Tide | Outside time | Void islands, halls of echoes, the Dawn Bell |

## Download

Get the latest build from [**Releases**](https://github.com/rea-and/tide-of-eras/releases/latest).

- **macOS** (Apple Silicon, macOS 11 or later): open the DMG and drag the app to *Applications*. It isn't notarised by Apple, so the first time you may need to allow it in *System Settings → Privacy & Security → Open Anyway*.
- **Android** (8.0 or later): install the APK from [1.2.0](https://github.com/rea-and/tide-of-eras/releases/tag/v1.2.0); 1.2.1 only changes the macOS download. This version plays Chapter 1; the later chapters are a Google Play purchase, which a sideloaded copy can't make. The desktop game is complete.

## Build from source

You need a current stable [Rust](https://rustup.rs) toolchain. On Linux, also install the ALSA headers (`libasound2-dev` on Debian and Ubuntu).

```sh
git clone https://github.com/rea-and/tide-of-eras.git
cd tide-of-eras
cargo run --release
```

| Package | Command | Output |
|---|---|---|
| macOS app | `platforms/macos/build.sh` | `dist/Tide of Eras.app` |
| macOS disk image | `platforms/macos/build.sh --dmg` | `dist/TideOfEras-<version>-macOS-arm64.dmg` |
| Android APK | `platforms/android/build.sh` | `dist/TideOfEras.apk` |

Android needs the SDK and NDK: see the [Android guide](platforms/android/README.md). CI builds and tests Windows and Linux
too, but nobody has play-tested the game there yet.

## Controls

| Action | Keyboard | Gamepad | Touch |
|---|---|---|---|
| Move, choose | Arrows or WASD | D-pad or left stick | D-pad |
| Talk, confirm | Z, Enter or Space | A / Cross | A |
| Cancel; next hero in battle | X, Esc or Backspace | B / Circle | B |
| Run | Hold Shift | Hold B / Circle | Hold B, or push the D-pad further |
| Field menu | C or Tab | Start | Menu button |
| 4:3 / 16:9 | F2 | Options → Screen | Options → Screen |
| Fullscreen | F11 or Cmd+F | Options | Always fullscreen |

Save at the blue lanterns, which also heal the party, or anywhere on a world map. The game also saves by itself when you
enter a new area, win a battle or leave the app; pick *Autosave* under Continue to resume.

<details>
<summary>Where saves are stored</summary>

| System | Folder |
|---|---|
| macOS | `~/Library/Application Support/TideOfEras/` |
| Windows | `%APPDATA%\TideOfEras` |
| Linux | `~/.local/share/tide-of-eras` |
| Android | The app's private storage |

</details>

## Development

The game is a single Rust crate on [macroquad](https://macroquad.rs), plus a thin wrapper crate for Android.

```
src/
  app.rs          window, main loop, frame rendering
  engine/         graphics helpers, font, synth and audio, input, UI, effects
  art/            procedural pixel art: characters, monsters, tiles
  content/        story scripts, world, items, enemies, music
  game/           field, events, menus, party, saves
    battle/       turn flow, actions, enemy AI, menus, drawing
  devtools.rs     screenshots, test bots, exporters
lang/             translations (see lang/README.md)
platforms/        macOS and Android packaging
tools/            map generator, translation and screenshot scripts
```

### Checks

CI runs these on every push:

```sh
cargo test                                               # battle rules, saves, maps, content references
cargo clippy --workspace --all-targets -- -D warnings
python3 tools/i18n_check.py                              # translations complete and valid
```

### Tools

Build with `cargo build --release`, then run `target/release/tide_of_eras` with:

| Option | What it does |
|---|---|
| `--autoplay out/ [wide]` | A bot plays the whole story, start to credits |
| `--playtest out/ [wide]` | A bot explores on foot, talks to everyone and writes `out/report.md` |
| `--shot out.png <map> <x> <y> [wide] [battle=<formation>] [lang=de]` | Takes one screenshot |
| `--sheets out.png wren izzy` | Exports character sprite sheets |
| `--wav out/` | Renders the soundtrack to WAV files |
| `--touch` | Shows the touch controls on desktop, with the mouse as a finger |
| `--mute` | Runs without audio |

`python3 tools/screenshots.py` captures every area of the game.

### Changing the game

| To change | Edit |
|---|---|
| Maps | `tools/mapgen.py` (Chapter 1) or `tools/maps_ch234.py`, then run `python3 tools/mapgen.py` |
| Story and cutscenes | `src/content/story/` |
| Enemies, items, techs | `src/content/data.rs` |
| Boss and enemy behaviour | `src/game/battle/ai.rs` |
| Text in any language | `lang/`, following [its guide](lang/README.md) |

More: [design notes for Chapters 2–4](docs/chapters-2-4-design.md) · [publishing on Google Play](platforms/android/PUBLISHING.md)

## License

[MIT](LICENSE) © 2026 Andrea Carlevato

Third-party parts keep their own licenses: the CJK pixel fonts ([SIL Open Font License](assets/fonts/OFL-FusionPixel.txt)),
the patched audio backend in `vendor/quad-snd/` (MIT or Apache-2.0), and the Google Play Billing libraries used by the Android build.
