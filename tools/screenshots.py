#!/usr/bin/env python3
"""Dump in-game screenshots of every area of the game into a folder.

Usage:
    python3 tools/screenshots.py [OUT_DIR] [--format 43|wide|both] [--no-build] [--maps saltmere,kelpwood]

For each map the script reads the final tile layout from src/content/maps_gen.rs, then picks
viewpoints that cover the whole map (one per screen-sized cell that contains walkable ground,
plus every warp arrival point) and snaps each one to a walkable tile. It then runs
the game's `--shot` mode for each viewpoint. A title-screen shot is included too.

Output: OUT_DIR/<format>/<NN>_<map>_<k>.png  (default OUT_DIR: screenshots/)
"""
import argparse
import os
import re
import subprocess
import sys

ROOT = os.path.abspath(os.path.join(os.path.dirname(__file__), '..'))
BIN = os.path.join(ROOT, 'target', 'release', 'tide_of_eras')

# Same walkable set as tools/mapgen.py
WALK = set(".,;:_+epbcswm^zD%kfgjq2345")

# Story order, with the party you would plausibly have in each area.
AREAS = [
    ("lighthouse_in", "wren"),
    ("lighthouse_out", "wren"),
    ("cliff_path", "wren"),
    ("saltmere", "wren"),
    ("saltmere_inn", "wren"),
    ("tide_shrine", "wren"),
    ("overworld_past", "wren,sela"),
    ("old_mere", "wren,sela"),
    ("oldmere_house", "wren,sela"),
    ("kelpwood", "wren,sela"),
    ("reef_caves_1", "wren,sela"),
    ("reef_caves_2", "wren,sela,izzy"),
    ("bell_sanctum", "wren,sela,izzy"),
    ("ruin_docks", "wren,sela,izzy"),
    ("ember_shore", "wren,sela,izzy"),
    ("cinderfall", "wren,sela,izzy"),
    ("cinderfall_hall", "wren,sela,izzy"),
    ("ashen_wastes", "wren,sela,izzy"),
    ("forge_depths", "wren,sela,izzy"),
    ("ember_crucible", "wren,sela,izzy"),
    ("frozen_bay", "wren,sela,izzy"),
    ("rimehaven", "wren,sela,izzy"),
    ("rimehaven_lab", "wren,sela,izzy"),
    ("glacier_pass", "wren,sela,izzy"),
    ("clockwork_vault", "wren,sela,izzy"),
    ("frost_belfry", "wren,sela,izzy"),
    ("hollow_shore", "wren,sela,izzy"),
    ("echo_halls", "wren,sela,izzy"),
    ("hollow_spire", "wren,sela,izzy"),
    ("dawn_bell", "wren,sela,izzy"),
    ("emberhold_isle", "wren,sela,izzy"),
    ("glass_grotto", "wren,sela,izzy"),
    ("frost_coast", "wren,sela,izzy"),
    ("frozen_lighthouse", "wren,sela,izzy"),
    ("hollow_sea", "wren,sela,izzy"),
    ("memory_garden", "wren,sela,izzy"),
]

# Screen size in tiles for each format, used to space the viewpoints.
SCREENS = {"43": (16, 14), "wide": (20, 11)}


def load_maps():
    src = open(os.path.join(ROOT, 'src', 'content', 'maps_gen.rs')).read()
    maps = {}
    for m in re.finditer(r'"(\w+)" => &\[\n(.*?)\n\s*\],', src, re.S):
        rows = []
        for line in m.group(2).splitlines():
            line = line.strip().rstrip(',')
            if line.startswith('"'):
                rows.append(line[1:-1].replace('\\"', '"').replace('\\\\', '\\'))
        maps[m.group(1)] = rows
    return maps


def arrival_points():
    """Warp destinations per map (always valid places to stand)."""
    src = open(os.path.join(ROOT, 'src', 'content', 'world.rs')).read()
    pts = {}
    for m in re.finditer(r'\bwn?\(\d+, \d+, "(\w+)", (\d+), (\d+)', src):
        pts.setdefault(m.group(1), []).append((int(m.group(2)), int(m.group(3))))
    return pts


def walkable(rows, x, y):
    return 0 <= y < len(rows) and 0 <= x < len(rows[0]) and rows[y][x] in WALK


def nearest_walkable(rows, cx, cy, x0, y0, x1, y1):
    best = None
    for y in range(y0, y1):
        for x in range(x0, x1):
            if walkable(rows, x, y):
                d = (x - cx) ** 2 + (y - cy) ** 2
                if best is None or d < best[0]:
                    best = (d, x, y)
    return best and (best[1], best[2])


def viewpoints(rows, arrivals, screen):
    h, w = len(rows), len(rows[0])
    sw, sh = screen
    pts = []
    # one viewpoint per screen-sized cell that has a reasonable amount of walkable ground
    nx, ny = max(1, -(-w // sw)), max(1, -(-h // sh))
    for j in range(ny):
        for i in range(nx):
            x0, x1 = i * w // nx, (i + 1) * w // nx
            y0, y1 = j * h // ny, (j + 1) * h // ny
            cells = (x1 - x0) * (y1 - y0)
            walk = sum(walkable(rows, x, y) for y in range(y0, y1) for x in range(x0, x1))
            if walk < max(6, cells * 0.08):
                continue
            p = nearest_walkable(rows, (x0 + x1) / 2, (y0 + y1) / 2, x0, y0, x1, y1)
            if p:
                pts.append(p)
    # warp arrivals, unless an existing viewpoint already shows that spot
    for (x, y) in arrivals:
        if not walkable(rows, x, y):
            continue
        if all(abs(x - px) > sw // 2 or abs(y - py) > sh // 2 for px, py in pts):
            pts.append((x, y))
    if not pts:  # tiny map: just its centre
        p = nearest_walkable(rows, w / 2, h / 2, 0, 0, w, h)
        if p:
            pts.append(p)
    return pts


def shot(out, args, env):
    r = subprocess.run([BIN, '--shot', out] + args + ['--mute'], capture_output=True, text=True, env=env)
    ok = r.returncode == 0 and os.path.exists(out)
    if not ok:
        sys.stderr.write(f"   FAILED: {' '.join(args)}\n{r.stderr[-800:]}\n")
    return ok


def main():
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument('out', nargs='?', default=os.path.join(ROOT, 'screenshots'))
    ap.add_argument('--format', choices=['43', 'wide', 'both'], default='43')
    ap.add_argument('--no-build', action='store_true', help='use the existing release binary')
    ap.add_argument('--maps', help='comma-separated subset of maps')
    a = ap.parse_args()

    if not a.no_build:
        print('==> cargo build --release')
        r = subprocess.run(['cargo', 'build', '--release'], cwd=ROOT, capture_output=True, text=True)
        if r.returncode != 0:
            sys.exit(r.stderr)
    if not os.path.exists(BIN):
        sys.exit(f'missing {BIN}; build first')

    maps, arrivals = load_maps(), arrival_points()
    only = set(a.maps.split(',')) if a.maps else None
    formats = ['43', 'wide'] if a.format == 'both' else [a.format]
    env = dict(os.environ)
    total = failed = 0
    for fmt in formats:
        d = os.path.join(a.out, '4x3' if fmt == '43' else '16x9')
        os.makedirs(d, exist_ok=True)
        extra = ['wide'] if fmt == 'wide' else []
        print(f'==> {d}')
        if not only:
            total += 1
            failed += not shot(os.path.join(d, '00_title.png'), ['title', '0', '0'] + extra, env)
        for n, (name, members) in enumerate(AREAS, start=1):
            if only and name not in only:
                continue
            if name not in maps:
                print(f'   skip {name}: not in maps_gen.rs')
                continue
            pts = viewpoints(maps[name], arrivals.get(name, []), SCREENS[fmt])
            print(f'   {name}: {len(pts)} view(s)')
            for k, (x, y) in enumerate(pts, start=1):
                out = os.path.join(d, f'{n:02d}_{name}_{k}.png')
                rest = [m for m in members.split(',') if m != 'wren']
                args = [name, str(x), str(y)] + extra + ([f"members={','.join(rest)}"] if rest else []) + ['level=10', 'flags=intro_done,ch2_started,ch3_started,ch4_started,cinderfall_seen,rimehaven_seen,wastes_seen,depths_seen,pass_seen,vault_seen,halls_seen,spire_seen,kael_quest,ilse_quest,ch2_vesper_seen,ch2_vesper_gone']
                total += 1
                failed += not shot(out, args, env)
    print(f'==> {total - failed}/{total} screenshots written to {os.path.abspath(a.out)}')
    sys.exit(1 if failed else 0)


if __name__ == '__main__':
    main()
