# Tide of Eras — Chapters 2–4 design (shared contract)

Original story. CT-style *mechanics* only. Never copy Chrono Trigger names, characters, art, music or plot beats.
Engine/art conventions are in the code; this file fixes story, environments and every asset **id** that
story/maps/data code will reference, so art, music and code can be built in parallel.

## Story so far (Chapter 1, "The Drowned Bell")
Wren (lighthouse keeper's grandson), Izzy Marrow (engineer/salvager) and Sela (Tide Order priestess from year 606)
fell through the Bell's Echo from 1206 to 606, beat Brother Hask and the sea-beast Gorrak, but the Bell of Hours sank anyway.
The Echo carried all three back to 1206 — Saltmere is drowned, Gran Odile's lighthouse is dark. Sela: *"The Tidewrights forged
five Bells, for five ages."* Izzy's compass points **back**.

## The Five Bells (lore)
| Bell | Age / year | Where | Status |
|---|---|---|---|
| Ember Bell | Age of Embers, year 88 | Emberhold, a volcanic isle | being cast (Ch2) |
| Bell of Hours | Age of Tides, 606 | Maw Rock | sank (Ch1) |
| Lantern Bell | Age of Lanterns, 1206 | **inside Saltmere Light** — Gran's lamp is a Tidewright bell of light | dark (since the flood) |
| Frost Bell | Age of Frost, 1650 | Rimehaven, ice-locked city on the frozen sea over old Saltmere | cracked, failing (Ch3) |
| Dawn Bell | outside time | the Hollow | never cast — it is rung by all four other bells together (Ch4) |

The **Hollow Tide** is the hunger beneath time that eats "the moments between moments". Bells sing it back.

## Antagonist: Vesper, the Hollow Herald
A pale, soft-spoken woman in a tattered grey-violet coat with a bell-shaped lantern that rings with no sound.
She appears in every age. Revealed in Ch3: she was **the last Bellwright of Rimehaven (1650)**, who watched her frozen
city die slowly and decided the Bells are a cage: "Let the tide go out. Let it all go quiet." She walks the ages to
silence every Bell so the Hollow can end time painlessly. She is sympathetic but wrong. Final battle (Ch4): Vesper,
then the Hollow Tide itself. Vesper is not killed — after her defeat she chooses to ring the Dawn Bell with them (redemption).

## Chapter 2 — "The Ember Bell" (Age of Embers, year 88). Environment: VOLCANIC
Black sand, ash fields, obsidian, lava rivers, steam vents, charred trees, glowing forges, stone & slate huts.
Party arrives on the black-sand shore of **Emberhold**. Forge-folk under **Forgemother Kael** (stout, soot-streaked,
leather apron, red-bronze braid) are casting the first Bell inside the volcano. Vesper appears, wakes the lava wyrm
**Pyraxis** to drown the forge in magma. The party fights through the Ashen Wastes to the Forge Depths, then the Crucible.
Win → the Ember Bell is cast and rung; its voice steadies the compass, which now points **forward** — far beyond 1206.

Maps: `ember_shore`, `cinderfall` (village hub), `cinderfall_hall` (Kael's forge-hall interior), `ashen_wastes` (field),
`forge_depths` (lava cave dungeon), `ember_crucible` (boss arena).

## Chapter 3 — "The Frost Bell" (Age of Frost, year 1650). Environment: FROZEN
Snowfields, ice sheets over the drowned bay, rooftops of old Saltmere frozen in ice (poignant), pine forests heavy with
snow, an ice city built of ice blocks & old ship timbers, steam pipes, clockwork machines rimed with frost, aurora.
**Rimehaven** keeps a cracked Frost Bell alive with steam engines run by **Professor Ilse Marrow** (Izzy's descendant:
goggles, fur-trimmed coat, prosthetic brass hand). Vesper's frozen automatons (the "Rime Choir") attack; the party crosses
Glacier Pass to the Clockwork Vault beneath the ice, learns Vesper's past from her old journal, and defeats the
**Rime Colossus** in the Frost Belfry. Vesper escapes into the Hollow; the compass needle points **nowhere** — into the Hollow.

Maps: `frozen_bay` (arrival; frozen old Saltmere rooftops), `rimehaven` (city hub), `rimehaven_lab` (Ilse's workshop interior),
`glacier_pass` (field), `clockwork_vault` (dungeon), `frost_belfry` (boss arena).

## Chapter 4 — "The Hollow Tide" (outside time). Environment: THE HOLLOW
A dark, starlit inverted sea; black-violet glassy ground; floating fragments of every age (a lighthouse stair,
Old Mere huts, forge stones, ice blocks) drifting in void; pale cyan tide-light; ghost-bells.
The party (rung through by the Frost Bell + Lantern Bell together) crosses the **Hollow Shore**, the **Echo Halls**
(fragments of previous chapters' places), climbs the **Hollow Spire**, defeats **Vesper**, then the **Hollow Tide**.
All four Bells ring together across the ages → the Dawn Bell sounds → the Hollow is sealed.
Ending: the timeline is mended. 1206, festival day — Saltmere alive, Gran Odile alive; the Lantern Bell (the lamp) shines.
Sela returns to 606 (farewell at the Tide Shrine). Epilogue: in 1206 Wren finds Sela's message carved into the shrine stone.
Then credits — THE END.

Maps: `hollow_shore`, `echo_halls`, `hollow_spire`, `dawn_bell` (final arena). Ending reuses Ch1 maps.

---------------------------------------------------------------------------------------------------------------
## Asset ids (contract)

### Tile themes (`src/art/tiles.rs`, enum `Theme`)
Existing: Present, Past, Kelp, Cave, Shrine, Interior, Overworld.
**New:** `Ember` (volcanic outdoor + village), `EmberCave` (lava caves / forge interior), `Frost` (snow outdoor + city),
`FrostCave` (ice caves / clockwork vault), `Hollow` (void realm).
Every existing tile char must render sensibly in every new theme (palette swap + theme-specific touches), e.g.
`.` ground = ash / snow / void-glass; `~`/`=` water = (Ember: dark sea; EmberCave: lava!) (Frost: icy dark water) (Hollow: starry void sea);
`T`/`K` trees = charred dead trees / snowy pines / pale crystal trees; `#` cliffs = basalt / ice cliffs / floating rock;
`H R r n D` buildings = stone-and-slate forge huts / snow-roofed ice-block houses; `C c` cave = basalt / ice; `S s` shrine = forge stone / ice;
`G` crystals = ember-crystals (orange) / ice crystals (cyan) / time-shards (violet).
**New tile chars:**
| char | meaning | walkable | notes |
|---|---|---|---|
| `&` | lava pool / lava river | no | animated, glows orange (add to `glow()`) |
| `$` | ice sheet / frozen water | **yes** | glossy cracked ice over dark water |
| `?` | void abyss (Hollow) | no | animated starfield / drifting motes |
| `6` | machine block (pipes, gears, boiler) | no | clockwork/steam; in Ember theme = anvil/forge block |
| `7` | steam vent | yes | animated steam puff (Ember & Frost) |

### Monsters (`src/art/monsters.rs`, `monster_frames(id)`), facing LEFT, 2 frames each
Chapter 2 (Ember): `cinderling` (small floating fire sprite, flying), `ashhound` (lean ash-grey hound with ember cracks),
`magmaslug` (glowing slug), `obsidian_golem` (heavy black-glass golem, ~44px), `forge_imp` (gremlin with tongs),
`scorchwing` (fiery bat-bird, flying). Bosses: `cinderjaw` (Vesper's hound, mid-boss ~48px),
`pyraxis_body` (lava wyrm head+coils rising from lava, ~72x64), `pyraxis_vent` (magma vent/fist that spits fire, ~30px).
Chapter 3 (Frost): `frostfang` (white wolf), `rimewisp` (icy wisp, flying), `icebeetle` (armoured beetle),
`clock_sentry` (clockwork soldier with frost), `snowwraith` (hooded snow spirit, flying), `glacier_golem` (~44px).
Bosses: `vesper` (humanoid boss sprite, ~40px tall: pale woman, grey-violet coat, bell-lantern),
`rime_colossus` (giant frozen automaton torso, ~76x68), `colossus_arm` (frozen piston arm/cannon, ~32px).
Chapter 4 (Hollow): `hollow_shade` (shadow humanoid), `echo_knight` (armoured echo of a Tidewright guard),
`voidray` (manta of starlight, flying), `time_eater` (toothy void maw), `bell_wraith` (spectral bell, flying).
Bosses: `vesper` (reused), `hollow_tide` (final boss: vast face/maw of dark water with starlight, ~88x76),
`hollow_hand` (dark tide hand, ~34px).
Returning enemies may appear as tinted variants (handled in data via `art` + `tint`), no new art needed.

### Characters (`src/art/chars.rs`): looks for `look_for(id)` + portraits for `portrait(speaker)`
Looks (24x32 sheets like existing): `kael` (Forgemother), `forger` & `forger2` (forge workers), `ember_kid`, `ember_elder`,
`vesper` (NPC look), `ilse` (Professor Ilse Marrow), `rime_citizen` & `rime_citizen2` (fur coats), `rime_guard`,
`rime_kid`, `echo_villager` (pale translucent-looking villager), `sela_robed` (not needed — reuse `sela`).
Portraits (40x40): `Kael`/`Forgemother Kael`, `Vesper`, `Ilse`/`Professor Ilse`.

### Music (`src/content/music.rs`, `SongDef.name`)
`ember_town`, `ember_field`, `ember_cave`, `frost_town`, `frost_field`, `frost_cave`, `hollow`, `spire`,
`vesper` (her theme: melancholy waltz), `final_boss`, `finale` (ending/credits, reprises the title/lighthouse motifs).
Existing tracks stay: title, lighthouse, saltmere, field, battle, boss, victory, past, kelpwood, caves, shrine, rift, sela, ending, gameover.

### Party progression
Ch1 ends ~L12. Ch2 L12→18, Ch3 L18→25, Ch4 L25→32. New single techs at L12–30 and new dual techs; one
**Triple Tech** "Tide of Eras" (Wren+Izzy+Sela) learned in Ch4.
