<p align="center"><img src="docs/images/icon.png" width="128" alt="Tide of Eras icon"></p>

# Tide of Eras

![Tide of Eras: Five Bells. Five Ages. One Tide.](docs/images/banner.jpg)

An original 16-bit-style time-travel JRPG, written in Rust on the [macroquad](https://macroquad.rs) engine.
All art, music, sound, maps and story are generated or authored in this repository — there are no external asset files.

| Platform | Build | Output |
|---|---|---|
| macOS (Apple Silicon) | `platforms/macos/build.sh` | `dist/Tide of Eras.app` |
| Android (arm64 / armv7, Android 8+) | `platforms/android/build.sh [--install]` | `dist/TideOfEras.apk` |
| Development (any desktop) | `cargo run --release` | |

Android setup and details: [`platforms/android/README.md`](platforms/android/README.md). Publishing on Google Play: [`platforms/android/PUBLISHING.md`](platforms/android/PUBLISHING.md).

<p align="center">
  <img src="docs/images/battle.jpg" width="49%" alt="Active-time battle in the kelp forest">
  <img src="docs/images/frozen-city.jpg" width="49%" alt="The frozen city of Rimehaven">
</p>

## The story (four chapters)
| Chapter | Era | Environment | Optional content |
|---|---|---|---|
| 1. The Drowned Bell | 1206 / 606 | coast, fishing village, kelp forest, reef caves | Coast of Mere world map |
| 2. The Ember Bell | year 88 | volcanic island, forge village, ash wastes, lava caves | Emberhold world map; Glass Grotto rescue quest |
| 3. The Frost Bell | year 1650 | frozen bay over drowned Saltmere, ice city, glacier, clockwork vault | Frozen Coast world map; the frozen lighthouse quest |
| 4. The Hollow Tide | outside time | void islands, echo halls, the spire, the Dawn Bell | Hollow Sea world map; lost moments + the Memory Garden superboss |

The story ends with Chapter 4. From Chapter 2 on, any save lantern can send the party back to earlier ages ("Ride the Echo") to finish missed side content. Design notes: [`docs/chapters-2-4-design.md`](docs/chapters-2-4-design.md).

## Controls

| Keyboard | Touch (phones/tablets) | Action |
|---|---|---|
| Arrows / WASD | D-pad (left) | Move, navigate menus |
| Shift | Push the D-pad further, or hold B | Run |
| Z / Enter / Space | A | Talk, confirm |
| X / Esc / Backspace | B / system Back | Cancel (in battle: next ready hero) |
| C / Tab | Menu button (top right) | Field menu (items, techs, equipment, options, save) |
| F2 | Options → Screen | 4:3 SNES frame (256×224) / 16:9 (320×180) |
| F11 or Cmd+F | (always fullscreen) | Fullscreen |

The on-screen pad fades out when a keyboard/gamepad key is used and returns on the next touch.
On desktop, `--touch` (or `TOE_TOUCH=1`) shows the touch pad with the mouse acting as a finger.

Saves and settings: macOS `~/Library/Application Support/TideOfEras/`, Android app-private storage,
Windows `%APPDATA%\TideOfEras`, Linux `~/.local/share/tide-of-eras`. Save at the blue lanterns, which also restore the party.

## Systems
- In-place battles on the field map, ATB gauges (wait mode), Attack / Tech / Item / Flee
- Single techs learned by level, plus Dual Techs between pairs of heroes (Grapple Drop, Beacon Tide, Steam Burst)
- Area / line / all-target techs, elemental weaknesses, poison, stun, guard, multi-part boss with regrowing claws
- Shops, inns, equipment, levelling, three save slots, options (screen format, volumes, fullscreen)
- Event-script engine for cutscenes

## Project layout
```
Cargo.toml                 workspace: the game crate + the Android wrapper crate
src/
  main.rs                  desktop entry point (thin)
  lib.rs                   module tree + shared entry `run()`
  app.rs                   window config, frame rendering, main loop
  platform.rs              per-OS: save location, touch-first flag, quitting
  devtools.rs              desktop-only: --shot, --autoplay, --wav, --icon, --sheets
  engine/                  gfx helpers, font, synth/audio, input, touch pad, ui, fx, script commands
  art/                     procedural pixel art: chars, tiles, monsters, texture cache (assets)
  content/                 story/ (one file per chapter + side quests), world, data, music, maps_gen (generated)
  game/                    Game state + field/script interpreter (mod.rs), battle, menus, party
platforms/
  macos/build.sh           .app bundle (arm64, icns, ad-hoc signed)
  android/                 cdylib wrapper crate, manifest, launcher icons, APK build script
tools/
  mapgen.py, maps_ch234.py map layouts → src/content/maps_gen.rs (with reachability checks)
  screenshots.py           screenshot every area
```

## Developer tools
```sh
cargo test                                         # map/warp/entity validation
python3 tools/mapgen.py saltmere                   # regenerate maps, print one
python3 tools/screenshots.py [out_dir] [--format 43|wide|both] [--maps saltmere,kelpwood]  # screenshot every area
target/release/tide_of_eras --autoplay out/ [wide] # bot plays all 4 chapters + side quests start→credits (TOE_BATTLE_LOG=1 logs fights)
target/release/tide_of_eras --shot out.png <map> <x> <y> [wide] [touch] [battle=<formation>] [bmenu=root|techs|target|victory|triple] [members=sela,izzy]
target/release/tide_of_eras --playtest out/ [wide]    # QA bot: natural play-through (real walking, all NPCs/chests/fights) → out/report.md + screenshot contact sheets
target/release/tide_of_eras --sheets out.png wren hask_npc  # export character sprite sheets (3x) for review
target/release/tide_of_eras --wav out/             # render the soundtrack to WAV files
target/release/tide_of_eras --mute                 # skip audio
target/release/tide_of_eras --touch                # desktop test of the touch controls
```
`--shot ... touch` uses a phone-shaped window and also writes `<out>.window.png` including the on-screen controls.

## Adding content
Maps: `tools/mapgen.py` (chapter 1) / `tools/maps_ch234.py` (chapters 2-4) + `src/content/world.rs`.
Scripts: `src/content/story/{ch1,ch2,ch3,ch4,side}.rs`. Enemies, formations, items, techs: `src/content/data.rs`;
enemy AI and boss mechanics: `src/game/battle.rs`; monster art: `src/art/monsters.rs`; tile themes: `src/art/tiles.rs`.

## Adding platforms
Platform-specific code belongs in `src/platform.rs` (and, if it needs its own entry point or packaging,
a folder under `platforms/`). Windows and Linux should build with plain `cargo build --release` (untested so far);
iOS would follow the Android pattern (a wrapper crate + Xcode project), with `platform::MOBILE` already covering touch.
