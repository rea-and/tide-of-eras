#!/usr/bin/env bash
# Build Tide of Eras for Android as an installable, signed APK, using the stock Android SDK + NDK
# tools (no Android Gradle plugin, no cargo-apk). Gradle only downloads the Play Billing library.
#
#   platforms/android/build.sh              # build dist/TideOfEras.apk
#   platforms/android/build.sh --install    # ...then install + launch on the connected device/emulator
#   platforms/android/build.sh --aab        # Google Play App Bundle dist/TideOfEras.aab (needs bundletool
#                                           #   and your upload key: KEYSTORE/KEY_ALIAS/KEY_PASS, see PUBLISHING.md)
#
# Env overrides: ANDROID_HOME, NDK_HOME, ABIS="arm64-v8a armeabi-v7a x86_64", KEYSTORE/KEY_ALIAS/KEY_PASS
# One-time setup: see platforms/android/README.md
set -euo pipefail
cd "$(dirname "$0")/../.."
ROOT="$PWD"
HERE="$ROOT/platforms/android"

PACKAGE=com.tideoferas.game
LIB=tide_of_eras_android
MIN_SDK=26
TARGET_SDK=${TARGET_SDK:-36}
VERSION_NAME=$(grep '^version' Cargo.toml | head -1 | cut -d'"' -f2)
VERSION_CODE=${VERSION_CODE:-$(echo "$VERSION_NAME" | awk -F. '{print $1*10000 + $2*100 + $3}')}
ABIS=${ABIS:-"arm64-v8a armeabi-v7a"}
INSTALL=0
AAB=0
[[ "${1:-}" == "--install" ]] && INSTALL=1
[[ "${1:-}" == "--aab" ]] && AAB=1
if [[ $AAB == 1 ]]; then
  BUNDLETOOL=${BUNDLETOOL:-$(command -v bundletool || true)}
  [[ -n "$BUNDLETOOL" ]] || { echo "bundletool not found: brew install bundletool"; exit 1; }
  [[ -n "${KEYSTORE:-}" && -f "${KEYSTORE:-}" ]] || { echo "Set KEYSTORE=/path/to/upload.jks (and KEY_ALIAS, KEY_PASS); see platforms/android/PUBLISHING.md"; exit 1; }
  : "${KEY_ALIAS:?set KEY_ALIAS to your upload key alias}" "${KEY_PASS:?set KEY_PASS to your upload key password}"
  ABIS=${ABIS_AAB:-"arm64-v8a armeabi-v7a x86_64"}
fi

# ------------------------------------------------------------------ toolchain
# Prefer rustup's cargo (it has the Android std targets) over a system/Homebrew cargo.
for d in "/opt/homebrew/opt/rustup/bin" "/usr/local/opt/rustup/bin" "$HOME/.cargo/bin"; do
  [[ -d "$d" ]] && PATH="$d:$PATH"
done
export PATH
command -v rustup >/dev/null || { echo "rustup not found (brew install rustup, or https://rustup.rs)"; exit 1; }

ANDROID_HOME="${ANDROID_HOME:-$HOME/Library/Android/sdk}"
NDK_HOME="${NDK_HOME:-$(ls -d "$ANDROID_HOME"/ndk/* 2>/dev/null | sort -V | tail -1 || true)}"
[[ -d "$NDK_HOME" ]] || { echo "Android NDK not found: sdkmanager --install 'ndk;27.2.12479018'"; exit 1; }
BT="$(ls -d "$ANDROID_HOME"/build-tools/* | sort -V | tail -1)"
PLATFORM_JAR="$(ls -d "$ANDROID_HOME"/platforms/android-$TARGET_SDK* 2>/dev/null | sort -V | tail -1)/android.jar"
[[ -f "$PLATFORM_JAR" ]] || { echo "Android platform $TARGET_SDK missing: sdkmanager --install 'platforms;android-$TARGET_SDK'"; exit 1; }
HOST_TAG=$(ls "$NDK_HOME/toolchains/llvm/prebuilt" | head -1)
TC="$NDK_HOME/toolchains/llvm/prebuilt/$HOST_TAG/bin"
echo "==> NDK $(basename "$NDK_HOME")  build-tools $(basename "$BT")  platform $(basename "$(dirname "$PLATFORM_JAR")")"

OUT="$ROOT/target/android"
rm -rf "$OUT"
mkdir -p "$OUT"/{lib,java,classes,dex,res}

# ------------------------------------------------------------------ content
echo "==> Regenerating maps"
python3 tools/mapgen.py

echo "==> Launcher icons"
cargo build --release --quiet
target/release/tide_of_eras --icon "$OUT/icon.png"
for pair in mdpi:48 hdpi:72 xhdpi:96 xxhdpi:144 xxxhdpi:192; do
  dpi=${pair%%:*}; px=${pair##*:}
  mkdir -p "$HERE/res/mipmap-$dpi"
  sips -z "$px" "$px" "$OUT/icon.png" --out "$HERE/res/mipmap-$dpi/ic_launcher.png" >/dev/null
done

# ------------------------------------------------------------------ native code
for abi in $ABIS; do
  case $abi in
    arm64-v8a)   triple=aarch64-linux-android;   clang=aarch64-linux-android$MIN_SDK-clang ;;
    armeabi-v7a) triple=armv7-linux-androideabi; clang=armv7a-linux-androideabi$MIN_SDK-clang ;;
    x86_64)      triple=x86_64-linux-android;    clang=x86_64-linux-android$MIN_SDK-clang ;;
    *) echo "unknown ABI $abi"; exit 1 ;;
  esac
  echo "==> Rust → $abi"
  rustup target add "$triple" >/dev/null 2>&1
  var=$(echo "$triple" | tr 'a-z-' 'A-Z_')
  env "CARGO_TARGET_${var}_LINKER=$TC/$clang" \
      "CC_${triple//-/_}=$TC/$clang" "AR_${triple//-/_}=$TC/llvm-ar" \
      "CARGO_TARGET_${var}_RUSTFLAGS=-C link-arg=-Wl,-z,max-page-size=16384" \
      cargo build --release --quiet -p "$LIB" --target "$triple"
  mkdir -p "$OUT/lib/lib/$abi"
  cp "target/$triple/release/lib$LIB.so" "$OUT/lib/lib/$abi/"
done

# ------------------------------------------------------------------ Play Billing libraries
# Gradle is used only to download Google Play Billing and its dependencies (no Android plugin);
# aars.py unpacks them and merges their manifest entries into ours.
echo "==> Play Billing libraries"
command -v gradle >/dev/null || { echo "gradle not found (brew install gradle); it fetches the Play Billing library"; exit 1; }
gradle -q -p "$HERE/billing" fetch
sed -e "s/@PACKAGE@/$PACKAGE/" -e "s/@VERSION_CODE@/$VERSION_CODE/" -e "s/@VERSION_NAME@/$VERSION_NAME/" \
  "$HERE/AndroidManifest.xml" > "$OUT/AndroidManifest.app.xml"
python3 "$HERE/aars.py" "$HERE/billing/build/deps" "$OUT/aar" "$OUT/AndroidManifest.app.xml" "$OUT/AndroidManifest.xml" "$PACKAGE"

# ------------------------------------------------------------------ resources (+ R classes for the libraries)
echo "==> Resources"
"$BT/aapt2" compile --dir "$HERE/res" -o "$OUT/res.zip"
LIBRES=()
i=0
while IFS= read -r d; do
  [[ -n "$d" ]] || continue
  i=$((i + 1))
  "$BT/aapt2" compile --dir "$d" -o "$OUT/libres$i.zip"
  LIBRES+=(-R "$OUT/libres$i.zip")
done < "$OUT/aar/resdirs.txt"
LINK_ARGS=(-I "$PLATFORM_JAR" --manifest "$OUT/AndroidManifest.xml" --min-sdk-version $MIN_SDK --target-sdk-version $TARGET_SDK
  --auto-add-overlay "${LIBRES[@]}" "$OUT/res.zip")
mkdir -p "$OUT/gen"
"$BT/aapt2" link -o "$OUT/base.apk" "${LINK_ARGS[@]}" --java "$OUT/gen" --extra-packages "$(cat "$OUT/aar/packages.txt")"

# ------------------------------------------------------------------ Java (miniquad glue + billing)
echo "==> Java"
MQ=$(cargo metadata --format-version 1 --quiet | python3 -c '
import json,sys,os
m=json.load(sys.stdin)
print(next(os.path.dirname(p["manifest_path"]) for p in m["packages"] if p["name"]=="miniquad"))')
PKG_DIR="$OUT/java/${PACKAGE//.//}"
mkdir -p "$PKG_DIR" "$OUT/java/quad_native"
sed -e "s/TARGET_PACKAGE_NAME/$PACKAGE/" -e "s/LIBRARY_NAME/$LIB/" "$MQ/java/MainActivity.java" > "$PKG_DIR/MainActivity.java"
cp "$MQ/java/QuadNative.java" "$OUT/java/quad_native/"
sed -e "s/@PACKAGE@/$PACKAGE/" "$HERE/java/Billing.java" > "$PKG_DIR/Billing.java"
CP="$PLATFORM_JAR:$(paste -sd: "$OUT/aar/jars.txt")"
javac -nowarn -Xlint:none --release 11 -classpath "$CP" -d "$OUT/classes" \
  $(find "$OUT/java" "$OUT/gen" -name '*.java') 2>&1 | grep -v "^Note:\|^warning:\|^1 warning" || true
[[ -f "$OUT/classes/${PACKAGE//.//}/Billing.class" ]] || { echo "Java compile failed"; exit 1; }
"$BT/d8" --release --min-api $MIN_SDK --lib "$PLATFORM_JAR" --output "$OUT/dex" \
  $(find "$OUT/classes" -name '*.class') $(cat "$OUT/aar/jars.txt") 2>&1 | grep -v "^Warning\\|^Info\\|^Classes with\\|^$\\|was not found\\|missing class\\|desugar" || true

[[ -f "$OUT/dex/classes.dex" ]] || { echo "dex failed"; exit 1; }

# ------------------------------------------------------------------ package
echo "==> Packaging"
(cd "$OUT/dex" && zip -q -j "$OUT/base.apk" classes*.dex)
# native libs stored uncompressed + page-aligned so they load straight from the APK
(cd "$OUT/lib" && zip -q -0 -r "$OUT/base.apk" lib)
"$BT/zipalign" -f -P 16 4 "$OUT/base.apk" "$OUT/aligned.apk"

# ------------------------------------------------------------------ App Bundle (Google Play)
if [[ $AAB == 1 ]]; then
  echo "==> App Bundle"
  "$BT/aapt2" link --proto-format -o "$OUT/proto.apk" "${LINK_ARGS[@]}" --version-code "$VERSION_CODE" --version-name "$VERSION_NAME"
  M="$OUT/module"; rm -rf "$M"; mkdir -p "$M/manifest" "$M/dex"
  (cd "$M" && unzip -q "$OUT/proto.apk")
  mv "$M/AndroidManifest.xml" "$M/manifest/"
  cp "$OUT"/dex/classes*.dex "$M/dex/"
  cp -R "$OUT/lib/lib" "$M/lib"
  (cd "$M" && zip -q -r "$OUT/base.zip" .)
  mkdir -p dist
  rm -f dist/TideOfEras.aab
  "$BUNDLETOOL" build-bundle --modules="$OUT/base.zip" --output=dist/TideOfEras.aab
  jarsigner -sigalg SHA256withRSA -digestalg SHA-256 -keystore "$KEYSTORE" -storepass "$KEY_PASS" -keypass "$KEY_PASS" \
    dist/TideOfEras.aab "$KEY_ALIAS" >/dev/null
  echo "==> Done: dist/TideOfEras.aab ($(du -h dist/TideOfEras.aab | cut -f1), versionCode $VERSION_CODE, ABIs: $ABIS)"
  exit 0
fi

# ------------------------------------------------------------------ sign
KEYSTORE=${KEYSTORE:-$HOME/.android/debug.keystore}
KEY_ALIAS=${KEY_ALIAS:-androiddebugkey}
KEY_PASS=${KEY_PASS:-android}
if [[ ! -f "$KEYSTORE" ]]; then
  echo "==> Creating debug keystore $KEYSTORE"
  mkdir -p "$(dirname "$KEYSTORE")"
  keytool -genkeypair -keystore "$KEYSTORE" -storepass android -alias androiddebugkey -keypass android \
    -keyalg RSA -keysize 2048 -validity 10000 -dname "CN=Android Debug,O=Android,C=US" >/dev/null
fi
mkdir -p dist
"$BT/apksigner" sign --ks "$KEYSTORE" --ks-key-alias "$KEY_ALIAS" --ks-pass "pass:$KEY_PASS" --key-pass "pass:$KEY_PASS" \
  --out dist/TideOfEras.apk "$OUT/aligned.apk"
rm -f dist/TideOfEras.apk.idsig
echo "==> Done: dist/TideOfEras.apk ($(du -h dist/TideOfEras.apk | cut -f1), ABIs: $ABIS)"

if [[ $INSTALL == 1 ]]; then
  ADB="$ANDROID_HOME/platform-tools/adb"
  echo "==> Installing on $("$ADB" get-serialno)"
  "$ADB" install -r dist/TideOfEras.apk
  "$ADB" shell am start -n "$PACKAGE/.MainActivity"
fi
