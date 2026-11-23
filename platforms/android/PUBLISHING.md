# Publishing Tide of Eras on Google Play — step by step

Everything you need to type or upload is in [`store/listing.md`](store/listing.md); the graphics are in `store/`
(regenerate any time with `platforms/android/store/generate.sh`). Budget: **$25 one-time** registration fee,
**~1 hour** of form-filling, and — for a new *personal* developer account — a **14-day closed test with 12 testers**
before you can publish to everyone.

---------------------------------------------------------------------------------------------------
## 0. Decide two things first (they are permanent)

1. **Package name**: `com.tideoferas.game` (set in `platforms/android/build.sh` → `PACKAGE`). Once you upload,
   it can never change. If you'd rather use your own domain/name (e.g. `com.yourname.tideoferas`), change
   `PACKAGE` now, rebuild, and only then upload.
2. **Free with one in-app purchase**: the app is free; Chapters 2–4 are unlocked by the one-time in-app product
   `full_game`. Selling it needs a **payments profile** (tax and bank details, Play Console → Setup → Payments profile).

## 1. Create a developer account  (one-time)

1. Go to <https://play.google.com/console/signup> with the Google account you want to own the game.
2. Choose **Personal** (just you) or **Organization** (company; needs a D-U-N-S number).
3. Pay the $25 fee, verify your identity (ID document) and phone number, and confirm your developer email.
   Verification can take a few days.
4. Personal accounts created after Nov 2023 must run a **closed test with at least 12 testers for 14 days**
   before production access is granted (step 9).

## 2. Create your upload key  (one-time — back it up!)

Google re-signs the app for users (Play App Signing); you sign uploads with your own *upload key*:

```sh
mkdir -p ~/keys
keytool -genkeypair -v -keystore ~/keys/tide-of-eras-upload.jks -alias upload \
  -keyalg RSA -keysize 4096 -validity 10000
```
Choose a strong password and store the `.jks` file + password in a password manager and an offline backup.
If you lose it you can request an upload-key reset from Google, but it's slow — don't lose it.
**Never commit it to git.**

## 3. Host the privacy policy  (required)

1. Open `store/privacy-policy.html` and replace the three placeholders (date, your name/studio, support email).
2. Put it on any public URL, for example:
   - **GitHub Pages**: create a public repo, add the file as `index.html`, Settings → Pages → deploy from `main`.
   - **Google Sites**: paste the text into a new site and publish.
3. Keep the URL for step 6.

## 4. Build the App Bundle (`.aab`)

Google Play only accepts App Bundles. One-time: `brew install bundletool`. Then:

```sh
KEYSTORE=~/keys/tide-of-eras-upload.jks KEY_ALIAS=upload KEY_PASS='your-password' \
  platforms/android/build.sh --aab
```
Output: `dist/TideOfEras.aab` — 64-bit ARM, 32-bit ARM and x86_64 (Chromebooks), target API 36, signed with
your upload key, 16 KB page-aligned native code.

**Every upload needs a higher version code.** It's derived from `version` in the top-level `Cargo.toml`
(1.0.0 → 10000, 1.0.1 → 10001, 1.1.0 → 10100). Bump it before each new upload, or override with `VERSION_CODE=10002`.

Before uploading, it's worth one last check on a real phone:
```sh
platforms/android/build.sh --install     # debug-signed APK on the USB-connected phone
```

## 5. Create the app in Play Console

**Home → Create app**:
- App name: `Tide of Eras` · Default language: English (United States) · **Game** · **Free**
- Tick the two declarations (Developer Program Policies, US export laws) → **Create app**.

## 6. Fill in "App content"  (Policy → App content)

Answer each section with the values from `store/listing.md` → *App content*:
privacy policy URL (step 3) · ads: No · app access: no restrictions · content rating questionnaire (IARC)
· target audience 13+ · data safety: no data collected or shared · advertising ID: No · news / COVID / government /
financial / health: No.
Each section turns green when done.

## 7. Set up the store listing  (Grow users → Store presence)

- **Main store listing**: app name, short and full description from `listing.md`; upload
  `store/icon-512.png`, `store/feature-graphic.jpg`, phone screenshots `store/phone/*.jpg`,
  7-inch `store/tablet-7in/*.jpg`, 10-inch `store/tablet-10in/*.jpg`.
- **Store settings**: Game → Role Playing, tags, and your public support email.

## 8. Internal test (optional but recommended, available immediately)

**Test and release → Testing → Internal testing → Create new release**
1. Accept **Play App Signing** when asked (recommended; Google keeps the app signing key).
2. Upload `dist/TideOfEras.aab`, paste the release notes from `listing.md`, **Save → Review → Roll out**.
3. **Testers** tab → create an email list with your own Google account → copy the opt-in link, open it on your
   phone, install from Play. This is exactly what users will get.
4. Check **Test and release → Pre-launch report** after ~1 hour: Google runs the game on real devices and lists
   crashes, accessibility notes and screenshots.

### 8b. Create the in-app product and test the purchase
Play Console only lets you create in-app products once a build containing Play Billing has been uploaded, so do
this right after the first internal-test upload:
1. **Monetize → Products → In-app products → Create product**, with the values from `listing.md` (*In-app product*).
   The product ID must be exactly `full_game`. **Activate** it.
2. **Setup → License testing**: add your Google account (and any testers). License testers can "buy" with test
   cards ("Test card, always approves" / "declines" / "slow") and are never charged.
3. Install the game **from the Play Store opt-in link** (a sideloaded APK can't buy: Play only sells to the copy it
   installed), finish Chapter 1 (or load a save from just before the end) and buy the unlock. Check that Chapter 2
   starts, that **Restore purchase** works after reinstalling, and that a declined test card leaves the game locked.
4. To re-test from scratch, refund the test order in **Order management** (refunds remove the unlock on the next
   launch with a connection).

## 9. Closed test — 12 testers for 14 days  (new personal accounts)

**Testing → Closed testing → Create track** (e.g. "Beta"):
1. **Countries/regions**: select where testers live.
2. **Testers**: add an email list of at least 12 Google accounts (friends, family, a community), or a Google Group.
3. Create a release with the same `.aab` (or a newer one) → roll out.
4. Send testers the opt-in link with the invitation text from `listing.md`.
5. Testers must stay **opted in for 14 days** in a row. The console shows progress on the Dashboard.
6. Then **Dashboard → Apply for production access**, answering the short questionnaire about the test
   (what you tested, feedback received, changes made). Approval usually takes up to a week.

(Organization accounts and older personal accounts can skip straight to step 10.)

## 10. Production release

1. **Test and release → Production → Countries/regions**: add all countries (or the ones you want).
2. **Create new release** → add the `.aab` from the library (or upload a newer one) → release notes → **Review release**.
3. Fix anything the review page flags, then **Start rollout to Production**. A staged rollout (e.g. 20%) is fine.
4. **Publishing overview** → **Send for review**. First reviews typically take a few days (sometimes up to ~7).
5. When approved, the game appears at `https://play.google.com/store/apps/details?id=com.tideoferas.game`.

## 11. Updating the game later

1. Bump `version` in `Cargo.toml` (e.g. 1.0.0 → 1.0.1).
2. `KEYSTORE=… KEY_ALIAS=upload KEY_PASS=… platforms/android/build.sh --aab`
3. Production (or a testing track) → **Create new release** → upload → notes → roll out → send for review.
4. If screenshots should change: `platforms/android/store/generate.sh` and re-upload under Main store listing.

## Checklist

- [ ] Package name final (`com.tideoferas.game`)
- [ ] Developer account verified, $25 paid
- [ ] Upload key created and backed up
- [ ] Privacy policy placeholders filled and hosted; URL noted
- [ ] `dist/TideOfEras.aab` built with the upload key; tested on a real phone
- [ ] App created; App content sections all green
- [ ] Store listing text + icon + feature graphic + screenshots uploaded
- [ ] Payments profile set up; `full_game` in-app product created, priced and active
- [ ] Test purchase / restore / declined card checked with a license tester
- [ ] Internal test installed from Play, pre-launch report clean
- [ ] Closed test: 12+ testers × 14 days → production access granted
- [ ] Production release sent for review

## Things Google may flag (and the answers)

| Flag | What to do |
|---|---|
| "Target API level too low" | Already API 36; if Google raises it again, `sdkmanager --install "platforms;android-37"` then `TARGET_SDK=37 platforms/android/build.sh --aab` |
| "16 KB page size not supported" | Already handled (linker flag `max-page-size=16384`) |
| "Missing 64-bit" | The bundle includes arm64-v8a and x86_64 |
| "Metadata / impersonation" | Keep the listing free of other games' names |
| Crash in pre-launch report on a device with a display cut-out or a foldable | Send the report details back to me |
