# Tide of Eras — Google Play store listing & console answers

Copy-paste ready. Character limits are Google Play's; counts are noted.
Do not mention other games or companies by name anywhere in the listing (trademark / impersonation policy).

---------------------------------------------------------------------------------------------------
## Main store listing  (Grow users → Store presence → Main store listing)

**App name** (max 30) — 12 chars
```
Tide of Eras
```

**Short description** (max 80) — 73 chars  (optional alternative mentioning the free chapter:
`A 16-bit time-travel RPG. Chapter 1 free, one purchase unlocks the full tale.` — 77 chars)
```
A 16-bit time-travel RPG. Five bells, five ages, one tide that eats time.
```

**Full description** (max 4000) — ~2,100 chars
```
The bell at the bottom of Saltmere Bay has slept for six hundred years. Today they raise it. Today it rings.

Tide of Eras is a hand-crafted, 16-bit style role-playing adventure across four ages of one coastline. Follow Wren, a lighthouse keeper's grandson, Izzy, an engineer with nine pockets and no fear, and Sela, a priestess from six centuries in the past, as they chase the voice of a sunken bell through time.

★ A COMPLETE STORY IN FOUR CHAPTERS
• The Drowned Bell: a festival town, a kelp forest, reef caves and a beast beneath Maw Rock.
• The Ember Bell: a volcanic island where forge-folk cast the very first Bell.
• The Frost Bell: centuries later, the same bay frozen solid, and the last city on the ice.
• The Hollow Tide: outside time itself, where every lost moment drifts.

★ CLASSIC ACTIVE-TIME BATTLES
Battles happen right where you meet the monsters: no separate battle screen. Watch the TIME gauges, choose your moment, and exploit elemental weaknesses (Tide, Spark, Ember, Shade).

★ DUAL AND TRIPLE TECHS
When heroes are ready together they can combine their skills: Grapple Drop, Beacon Tide, Steam Burst, Aurora Tide... and one final technique that takes all three.

★ EVERY BOSS PLAYS DIFFERENTLY
Shield-bearing lava wyrms, regrowing claws, a frozen clockwork colossus, and an enemy who might not be beyond saving.

★ EXPLORE AT YOUR OWN PACE
World maps for every age, optional dungeons and side quests, hidden chests, shops and inns, and save lanterns that let you ride the Echo back to earlier ages to finish what you missed.

★ MADE FOR PHONES AND TABLETS
On-screen D-pad and buttons placed in the side bars so they never cover the action, and a choice of widescreen 16:9 or the classic 4:3 frame.

★ PURE PIXEL ART AND AN ORIGINAL SOUNDTRACK
Every sprite, tile and note was made for this game: 26 tracks of chiptune music in the style of the great 16-bit consoles.

Chapter 1 is free. One in-app purchase unlocks Chapters 2, 3 and 4: no ads, no subscriptions, no account. Play offline; your saves stay on your device.

The tide comes in. The tide goes out. And now and then it drags something back from the deep.
```

**Graphics** (all in `platforms/android/store/`, regenerate with `generate.sh`)
| Asset | File | Spec |
|---|---|---|
| App icon | `icon-512.png` | 512×512, 32-bit PNG |
| Feature graphic | `feature-graphic.jpg` | 1024×500 JPEG |
| Phone screenshots (2–8) | `phone/01.jpg … 08.jpg` | 1920×1080 (16:9) |
| 7-inch tablet screenshots | `tablet-7in/01.jpg … 08.jpg` | 1920×1080 |
| 10-inch tablet screenshots | `tablet-10in/01.jpg, 03.jpg, 05.jpg, 08.jpg` | 2560×1440 |

Suggested screenshot order (they're already numbered): 01 Saltmere festival · 02 dialogue with portrait · 03 Dual Tech menu ·
04 the forge village · 05 Pyraxis boss · 06 the frozen bay · 07 glacier battle · 08 the Triple Tech.
Promo video (optional): leave empty unless you record one.

---------------------------------------------------------------------------------------------------
## Store settings  (Grow users → Store presence → Store settings)

| Field | Value |
|---|---|
| App or game | **Game** |
| Category | **Role Playing** |
| Tags (pick up to 5) | Role playing · Pixel art · Adventure · Story-rich · Turn-based (or "Single player", "Offline") |
| Email address | *your public support email* (shown on the store page; required) |
| Website | optional, e.g. the page hosting the privacy policy |
| Phone | optional |
| External marketing | your choice |

---------------------------------------------------------------------------------------------------
## App content  (Policy → App content) — answers

**Privacy policy**
URL of the hosted `privacy-policy.html` (see PUBLISHING.md step 3). Replace the two placeholders in it first.

**Ads**
`No, my app does not contain ads.`

**In-app product** (Monetize → Products → In-app products → Create product)
| Field | Value |
|---|---|
| Product ID | `full_game` (must match exactly; it is in `platforms/android/java/Billing.java`) |
| Name | `Full Game: Chapters 2–4` |
| Description | `Unlocks Chapters 2, 3 and 4 of Tide of Eras. One-time purchase.` |
| Price | your choice, e.g. €4.99 / $4.99 (Play converts for other countries) |
| Type | one-time, non-consumable (the game never consumes it) |
Then **Activate** it. The product can only be created after a first build with billing has been uploaded to a test track.

**App access**
`All functionality is available without special access` (no login).

**Content rating** (IARC questionnaire)
- Category: **Game**
- Violence: **Yes** — fantasy violence against fantasy creatures/characters; not realistic, no blood/gore, no dismemberment. Violence is not the main focus of rewards beyond defeating monsters. *Mild / fantasy* where asked.
- Fear / horror: **Mild** (monsters, a ghost, a dark realm) — no graphic horror.
- Sexuality / nudity: **No**
- Language (profanity, crude humour): **No**
- Controlled substances: **No** (a tavern patron orders cider in one line of dialogue: answer *"references to alcohol"* = **Yes, mild reference, not shown being consumed**, if the form asks; otherwise No)
- Gambling / simulated gambling: **No**
- User interaction / chat / user-generated content: **No**
- Shares user location: **No**
- Digital purchases: **Yes** (one in-app purchase unlocks more content)
- Unrestricted internet access: **No**
Expected result: roughly PEGI 7 / ESRB Everyone 10+ / USK 6.

**Target audience and content**
- Target age groups: **13–15, 16–17, 18 and over** (do *not* tick under-13 groups: that would put the app under the Families policy).
- Appeals to children? **No** (story RPG with reading-heavy dialogue and fantasy combat).

**News app** → No. **COVID-19 apps** → No. **Government app** → No. **Financial features** → None.
**Health apps** → No. **Actions / accessibility API** → not used.

**Data safety**
The game itself sends nothing anywhere, but it now contains the Google Play Billing library. Google asks
developers to declare data handled by the libraries they include, and in-app purchases are normally declared as:
- Does your app collect or share any of the required user data types? **Yes.**
- Data type: **Financial info → Purchase history** — Collected: **Yes** · Shared: **No** · Processed ephemerally: **No**
  · Required (users can't opt out): **Yes** · Purpose: **App functionality**.
- Is all of the user data collected by your app encrypted in transit? **Yes** (Google Play's connection).
- Do you provide a way for users to request that their data is deleted? Saves: uninstalling deletes them;
  purchases are managed in the user's Google account.
Check this against Google's current guidance for Play Billing in the Data safety help page before submitting.

**Advertising ID**
`No, my app does not use advertising ID.` (Targets API 36; no ads SDKs.)

**Permissions**: `com.android.vending.BILLING` and `INTERNET` / `ACCESS_NETWORK_STATE` (added by the Play
Billing library). No dangerous (runtime) permissions.

---------------------------------------------------------------------------------------------------
## Release notes  (Test and release → create release → Release notes)

```
<en-US>
First release of Tide of Eras: the complete four-chapter adventure.
</en-US>
```

Version 1.1.1:
```
<en-US>
• Clearer running tip on phones and tablets.
• Button tips in battle now appear only in the first two battles.
</en-US>
```

Version 1.1.0:
```
<en-US>
• Now in 22 languages, following your phone's language (or choose one in Options).
• Chapter 1 is free; one purchase unlocks Chapters 2–4.
• Gamepad support, a Controls page and clearer button tips for new players.
• Bigger, more reliable touch buttons and a fix for sound stopping after long sessions.
</en-US>
```

For later updates, e.g.:
```
<en-US>
• Bug fixes and balance improvements.
</en-US>
```

---------------------------------------------------------------------------------------------------
## Pricing & distribution  (Monetize → Products → App pricing / Test and release → Production → Countries)

| Field | Value |
|---|---|
| Price | **Free** (Chapter 1 free; Chapters 2–4 are the `full_game` in-app product). Selling in-app products needs a payments profile with tax info |
| Countries | All available countries (or pick) |
| Contains ads | No |
| In-app purchases | Yes (one) |
| Devices | Phone, Tablet, Chromebook (leave Wear OS / TV / Auto off) |

---------------------------------------------------------------------------------------------------
## Closed-test invitation text  (needed for new personal developer accounts)

```
Hi! I'm about to release Tide of Eras, a 16-bit style time-travel RPG, on Google Play and need testers
for two weeks before it can go public. Join here (use the Google account linked to your phone):
<opt-in link from Play Console>
Then install it from the Play Store link on that page. Please keep it installed for 14 days and,
if you can, play a little and send me any bugs or impressions. Thank you!
```
