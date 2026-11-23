#!/usr/bin/env bash
# Regenerate every Google Play graphic from the game itself.
#   platforms/android/store/generate.sh
# Output (all opaque, Play-compliant):
#   icon-512.png                 hi-res app icon (512x512, 32-bit PNG)
#   feature-graphic.jpg          feature graphic (1024x500, JPEG, no alpha)
#   phone/0N.jpg                 8 phone screenshots (1920x1080, 16:9)
#   tablet-7in/0N.jpg            same scenes for 7" tablets (1920x1080)
#   tablet-10in/0N.jpg           4 scenes for 10" tablets (2560x1440)
set -euo pipefail
cd "$(dirname "$0")/../../.."
OUT=platforms/android/store
B=target/release/tide_of_eras
cargo build --release --quiet
TMP="$(mktemp -d)"
mkdir -p "$OUT/phone" "$OUT/tablet-7in" "$OUT/tablet-10in"

echo "==> icon + feature graphic"
$B --icon "$TMP/icon.png"
sips -z 512 512 "$TMP/icon.png" --out "$OUT/icon-512.png" >/dev/null
$B --store-art "$TMP" >/dev/null
sips -s format jpeg -s formatOptions 100 "$TMP/feature-graphic.png" --out "$OUT/feature-graphic.jpg" >/dev/null

F="flags=intro_done,ch2_started,ch3_started,ch4_started,cinderfall_seen,rimehaven_seen,wastes_seen,depths_seen,pass_seen,vault_seen,halls_seen,spire_seen,kael_quest,ilse_quest,ch2_vesper_seen,ch2_vesper_gone,isle_seen,coast_seen,sea_seen,saltmere_seen,kelp_seen,caves_seen,tut_battle"
shot() { # name scale args...
  local n=$1 s=$2; shift 2
  $B --shot "$TMP/$n.png" "$@" wide "$F" "upscale=$s" --mute >/dev/null
  echo "$TMP/$n@${s}x.png"
}
jpg() { sips -s format jpeg -s formatOptions 95 "$1" --out "$2" >/dev/null; }

echo "==> screenshots"
SCENES=(
  "01|saltmere 20 14 members=izzy level=3 frames=90"
  "02|lighthouse_out 11 11 frames=120 dialog=Back_from_the_capital_with_a_head_full_of_gears_and_a_machine_the_size_of_a_whale!"
  "03|kelpwood 28 13 battle=acolyte_wisp members=sela,izzy level=8 frames=140 bmenu=techs"
  "04|cinderfall 19 12 members=sela,izzy level=14 frames=90"
  "05|ember_crucible 15 15 battle=pyraxis boss members=sela,izzy level=18 frames=160"
  "06|frozen_bay 18 10 members=sela,izzy level=20 frames=90"
  "07|glacier_pass 30 14 battle=pass_mix members=sela,izzy level=22 frames=140"
  "08|echo_halls 26 15 battle=echo_forge members=sela,izzy level=30 frames=140 bmenu=triple"
)
for e in "${SCENES[@]}"; do
  n=${e%%|*}; args=${e#*|}
  # shellcheck disable=SC2086
  set -- $args
  args2=()
  for a in "$@"; do
    case $a in dialog=*) args2+=("${a//_/ }");; *) args2+=("$a");; esac
  done
  f6=$(shot "$n" 6 "${args2[@]}")
  jpg "$f6" "$OUT/phone/$n.jpg"
  cp "$OUT/phone/$n.jpg" "$OUT/tablet-7in/$n.jpg"
  case $n in 01|03|05|08)
    f8=$(shot "${n}b" 8 "${args2[@]}")
    jpg "$f8" "$OUT/tablet-10in/$n.jpg";;
  esac
done
rm -rf "$TMP" "$OUT/raw" "$OUT/feature-graphic.png"
echo "==> done: $(ls "$OUT"/phone | wc -l | tr -d ' ') phone, $(ls "$OUT"/tablet-10in | wc -l | tr -d ' ') 10-inch screenshots in $OUT"
