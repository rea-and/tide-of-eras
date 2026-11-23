#!/usr/bin/env python3
"""Map layout generator for Tide of Eras.

Builds every map as an ASCII grid (see the tile legend in src/art_tiles.rs) and
writes src/content/maps_gen.rs.  Run:  python3 tools/mapgen.py
"""
import random, os

class M:
    def __init__(s, w, h, fill='.'):
        s.w, s.h = w, h
        s.g = [[fill] * w for _ in range(h)]

    def put(s, x, y, c):
        if 0 <= x < s.w and 0 <= y < s.h:
            s.g[y][x] = c

    def get(s, x, y):
        if 0 <= x < s.w and 0 <= y < s.h:
            return s.g[y][x]
        return None

    def rect(s, x, y, w, h, c):
        for yy in range(y, y + h):
            for xx in range(x, x + w):
                s.put(xx, yy, c)

    def text(s, x, y, rows):
        for dy, r in enumerate(rows):
            for dx, c in enumerate(r):
                if c != ' ':
                    s.put(x + dx, y + dy, c)

    def house(s, x, y, w, roof=2, wall=2, door=None, roofc='R', windows=True):
        s.rect(x, y, w, roof, roofc)
        s.rect(x, y + roof, w, wall, 'H')
        if windows and w >= 5:
            s.put(x + 1, y + roof, 'n')
            s.put(x + w - 2, y + roof, 'n')
        if door is not None:
            s.put(x + door, y + roof + wall - 1, 'D')
        return (x + (door or 0), y + roof + wall - 1)

    def hline(s, x0, x1, y, c, wdt=1):
        for x in range(min(x0, x1), max(x0, x1) + 1):
            for k in range(wdt):
                s.put(x, y + k, c)

    def vline(s, x, y0, y1, c, wdt=1):
        for y in range(min(y0, y1), max(y0, y1) + 1):
            for k in range(wdt):
                s.put(x + k, y, c)

    def path(s, pts, c=':', wdt=1):
        for (x0, y0), (x1, y1) in zip(pts, pts[1:]):
            s.hline(x0, x1, y0, c, wdt)
            s.vline(x1, y0, y1, c, wdt)

    def scatter(s, c, n, x0, y0, x1, y1, on='.', seed=1):
        r = random.Random(seed)
        k = 0
        tries = 0
        while k < n and tries < n * 50:
            tries += 1
            x = r.randint(x0, x1)
            y = r.randint(y0, y1)
            if s.get(x, y) == on:
                s.put(x, y, c)
                k += 1

    def blob(s, cx, cy, rx, ry, c, on=None):
        for y in range(cy - ry, cy + ry + 1):
            for x in range(cx - rx, cx + rx + 1):
                dx = (x - cx) / max(rx, 0.5)
                dy = (y - cy) / max(ry, 0.5)
                if dx * dx + dy * dy <= 1.0 and (on is None or s.get(x, y) in on):
                    s.put(x, y, c)

    def rows(s):
        return [''.join(r) for r in s.g]


MAPS = {}

# ------------------------------------------------------------------ PRESENT
MAPS['lighthouse_in'] = [
    "BBBBBBBBBBBBBB",
    "BBBBBBBBBBBBBB",
    "BQQ++++^++++YB",
    "B+++++++++++++B"[:14],
    "B+++mmmm+++++B",
    "Bu++mXXm++++vB",
    "B+++mmmm+++++B",
    "B++++++++++++B",
    "BBBBBB++BBBBBB",
]
MAPS['lighthouse_in'][3] = "B+++++++++++YB"

MAPS['lighthouse_out'] = [
    "========================",
    "===~~~~~~~~~~~~~~~~~~===",
    "==~~~~~~~______~~~~~~~==",
    "=~~~~~__..LLLL..__~~~~~=",
    "=~~~~_..,.LLLL.,..__~~~=",
    "=~~~_..t..LLLL......_~~=",
    "=~~~_.....LLLL..,...._~=",
    "=~~_..,...LLLL.......t_=",
    "=~~_......LDLL........_=",
    "=~~_..o....:......,..._=",
    "=~~_.......:.N........_=",
    "=~~~_..,...:....t....__=",
    "=~~~~_.....:........_~~=",
    "=~~~~~#....:.....###~~~=",
    "=~~~~~##...:....####~~~=",
    "=~~~~~###..:...#####~~~=",
    "=~~~~~###..:..######~~~=",
    "=~~~~~###..::.######~~~=",
]

MAPS['cliff_path'] = [
    "#####..:::..####TTT###TT#####TTT########",
    "####...:....,.###TTT.T..####..T..####TTT",
    "###.t..:........;;;..........,......TTTT",
    "##..,..::::::::::......o.......;;.....TT",
    "#.....t.........:......,...............T",
    "__.....;;.......:.........t....;;.......",
    "~__......o......::::::::::::::..........",
    "~~__.....,..............t....:..........",
    "~~~__......o.................:..........",
    "~~~~__.............;;........:::::::::::",
    "~~~~~__.......t.............,.......::::",
    "~~~~~~__.......;;;............o.........",
    "~~~~~~~___.........,........____........",
    "~~~~~~~~~~______________~~~~~~~______~~~",
    "~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~",
    "========================================",
]

def saltmere():
    m = M(44, 30, '.')
    m.rect(0, 0, 44, 1, 'T')
    m.rect(0, 0, 1, 30, 'T')
    m.put(0, 13, 'e'); m.put(0, 14, 'e')
    # sea east and south
    m.rect(34, 0, 10, 30, '~')
    m.rect(42, 0, 2, 30, '=')
    m.rect(0, 27, 44, 3, '~')
    m.rect(0, 29, 44, 1, '=')
    m.vline(32, 0, 26, '_', 2)
    m.hline(0, 33, 26, '_')
    # streets
    m.hline(0, 33, 13, 'e', 2)
    m.vline(17, 4, 25, 'e', 2)
    m.hline(6, 30, 7, 'e')
    m.vline(7, 7, 12, 'e'); m.vline(25, 6, 12, 'e')
    m.path([(6, 21), (6, 22), (17, 22)], 'e')
    m.path([(25, 22), (19, 22)], 'e'); m.vline(25, 21, 22, 'e')
    # houses (after paths so walls win)
    m.house(3, 2, 8, roof=3, wall=2, door=4)            # inn: door (7,6)
    m.house(22, 2, 7, roof=2, wall=2, door=3)           # house B: door (25,5)
    m.house(3, 17, 8, roof=2, wall=2, door=3, roofc='r')  # salvage hall: door (6,20)
    m.house(22, 18, 7, roof=2, wall=2, door=3, roofc='r') # house D: door (25,21)
    # market
    m.put(10, 10, 'M'); m.put(11, 10, 'M')
    m.put(21, 10, 'M'); m.put(22, 10, 'M')
    m.put(14, 9, '@')
    for (x, y) in [(5, 8), (28, 9), (13, 16), (29, 15), (19, 23)]:
        m.put(x, y, 'l')
    # pier
    m.rect(32, 12, 9, 4, 'p')
    m.rect(34, 16, 2, 6, 'p')
    m.put(41, 12, 'u')
    m.put(33, 15, 'v'); m.put(33, 12, 'u')
    # fences & flowers
    m.hline(10, 14, 24, '|')
    m.rect(10, 25, 5, 1, ',')
    m.scatter(',', 25, 1, 1, 31, 25, seed=3)
    m.scatter('t', 10, 1, 1, 31, 25, seed=4)
    m.scatter('T', 6, 1, 1, 31, 25, seed=5)
    return m.rows()

MAPS['saltmere'] = saltmere()

MAPS['saltmere_inn'] = [
    "BBBBBBBBBBBBBB",
    "BBBBBBBBQQBBBB",
    "B+++++++++++YB",
    "Bxxxxx++++++YB",
    "B++++++++++++B",
    "B+XX++++XX+++B",
    "B++++mm++++u+B",
    "B++++mm++++++B",
    "BBBBBB++BBBBBB",
]

# ------------------------------------------------------------------ PAST
def tide_shrine():
    m = M(22, 16, '~')
    m.rect(0, 0, 22, 1, '=')
    m.blob(11, 8, 9, 7, '%', on='~')
    m.rect(5, 2, 12, 2, 'S')
    m.rect(6, 4, 10, 9, 's')
    m.put(10, 4, 'V'); m.put(11, 4, 'V')
    for (x, y) in [(6, 5), (15, 5), (6, 9), (15, 9)]:
        m.put(x, y, 'I')
    m.rect(9, 6, 4, 5, 'm')
    m.vline(10, 13, 15, ':', 2)
    m.scatter(',', 6, 2, 2, 19, 14, on='%', seed=7)
    return m.rows()

MAPS['tide_shrine'] = tide_shrine()

def overworld():
    m = M(48, 34, '.')
    m.rect(0, 0, 48, 34, '~')
    # main landmass
    m.blob(20, 17, 18, 14, '.', on='~')
    m.blob(34, 15, 12, 12, '.', on='~')
    m.blob(10, 6, 6, 5, '.', on='~')
    # shrine headland
    m.blob(9, 4, 4, 3, '%')
    # beaches
    for y in range(m.h):
        for x in range(m.w):
            if m.get(x, y) == '.':
                for dx, dy in ((1, 0), (-1, 0), (0, 1), (0, -1)):
                    if m.get(x + dx, y + dy) == '~':
                        m.put(x, y, '_')
                        break
    # deep sea edges
    for y in range(m.h):
        for x in range(m.w):
            if m.get(x, y) == '~' and (x < 1 or y < 1 or x > 46 or y > 32):
                m.put(x, y, '=')
    # mountains
    m.blob(22, 6, 5, 3, '#', on='.')
    m.blob(16, 27, 6, 2, '#', on='._')
    m.blob(42, 22, 3, 4, '#', on='._')
    # kelpwood forest
    m.blob(33, 13, 7, 6, 'K', on='.')
    m.blob(27, 20, 4, 3, 'T', on='.')
    m.scatter('T', 30, 2, 2, 46, 32, seed=11)
    # roads
    m.path([(9, 7), (9, 12), (12, 12), (12, 18)], ':')       # shrine -> village
    m.path([(12, 14), (25, 14), (25, 13), (27, 13)], ':')    # -> kelpwood
    m.path([(26, 13), (26, 25), (39, 25), (39, 24)], ':')    # -> reef caves
    # Maw Rock island
    m.blob(44, 30, 2, 1, '#', on='~=')
    return m.rows()

MAPS['overworld_past'] = overworld()

def old_mere():
    m = M(36, 26, '.')
    m.rect(0, 0, 36, 1, 'T'); m.rect(0, 0, 1, 26, 'T'); m.rect(35, 0, 1, 26, 'T')
    m.rect(0, 21, 36, 5, '~'); m.rect(0, 24, 36, 2, '=')
    m.hline(0, 35, 20, '_')
    m.hline(0, 35, 19, '_')
    m.put(17, 0, ':'); m.put(18, 0, ':')
    m.vline(17, 0, 18, ':', 2)
    m.hline(4, 31, 10, ':', 1)
    m.vline(6, 7, 10, ':'); m.vline(26, 6, 10, ':')
    m.path([(5, 16), (5, 17), (28, 17)], ':'); m.vline(28, 16, 17, ':')
    # huts (thatch in Past theme)
    m.house(3, 2, 7, roof=3, wall=2, door=3)     # elder: door (6,6)
    m.house(24, 2, 6, roof=2, wall=2, door=2)    # hut: door (26,5)
    m.house(3, 12, 6, roof=2, wall=2, door=2)    # hut: door (5,15)
    m.house(25, 12, 7, roof=2, wall=2, door=3)   # hut: door (28,15)
    # market
    m.put(13, 8, 'M'); m.put(14, 8, 'M')
    m.put(21, 8, 'M'); m.put(22, 8, 'M')
    m.put(20, 14, '@')
    # boats/pier
    m.rect(12, 19, 2, 4, 'p'); m.rect(22, 19, 2, 4, 'p')
    m.put(10, 18, 'u'); m.put(30, 17, 'v'); m.put(31, 17, 'u')
    m.scatter(',', 20, 1, 1, 34, 18, seed=21)
    m.scatter('t', 8, 1, 1, 34, 18, seed=22)
    m.scatter('T', 5, 1, 1, 34, 17, seed=23)
    return m.rows()

MAPS['old_mere'] = old_mere()

MAPS['oldmere_house'] = [
    "BBBBBBBBBBBBB",
    "BBBQQBBBBBBBB",
    "B+++++++++YYB",
    "B+u+++++++++B",
    "B+++mmmm++++B",
    "B+++mXXm+++vB",
    "B+++mmmm++++B",
    "B+++++++++++B",
    "BBBBB++BBBBBB",
]

def kelpwood():
    m = M(50, 30, 'K')
    r = random.Random(31)
    # carve paths: west entry (0,14) -> east exit (49,16)
    pts = [(0, 14), (8, 14), (8, 6), (18, 6), (18, 20), (28, 20), (28, 8), (38, 8), (38, 22), (44, 22), (44, 16), (49, 16)]
    for (x0, y0), (x1, y1) in zip(pts, pts[1:]):
        for x in range(min(x0, x1), max(x0, x1) + 1):
            for k in range(-1, 2):
                m.put(x, y0 + k, '.')
        for y in range(min(y0, y1), max(y0, y1) + 1):
            for k in range(-1, 2):
                m.put(x1 + k, y, '.')
    # clearings
    for (cx, cy, rx, ry) in [(8, 10, 4, 4), (18, 13, 3, 5), (28, 14, 4, 3), (38, 15, 4, 5), (13, 24, 4, 3), (33, 3, 4, 2)]:
        m.blob(cx, cy, rx, ry, '.')
    # side passages to treasure
    m.path([(18, 20), (18, 24), (13, 24)], '.')
    m.path([(28, 8), (28, 3), (33, 3)], '.')
    # mix tree types
    for y in range(m.h):
        for x in range(m.w):
            if m.get(x, y) == 'K' and r.random() < 0.35:
                m.put(x, y, 'T')
    m.scatter(';', 60, 1, 1, 48, 28, seed=33)
    m.scatter(',', 30, 1, 1, 48, 28, seed=34)
    m.scatter('t', 12, 1, 1, 48, 28, seed=35)
    m.scatter('o', 6, 1, 1, 48, 28, seed=36)
    # a pond
    m.blob(38, 15, 2, 2, '~')
    # (re)carve side passages after scattering so they stay open
    m.path([(18, 20), (18, 24), (13, 24)], '.')
    m.path([(28, 8), (28, 3), (33, 3)], '.')
    m.path([(44, 16), (49, 16)], '.')
    return m.rows()

MAPS['kelpwood'] = kelpwood()

def reef1():
    m = M(46, 28, 'C')
    def room(cx, cy, rx, ry):
        m.blob(cx, cy, rx, ry, 'c')
    rooms = [(3, 14, 3, 3), (12, 14, 5, 4), (12, 5, 4, 3), (24, 8, 5, 4), (24, 20, 6, 4), (36, 20, 5, 4), (38, 8, 5, 4), (43, 8, 2, 2)]
    for r_ in rooms:
        room(*r_)
    def corridor(a, b):
        (x0, y0), (x1, y1) = a, b
        for x in range(min(x0, x1), max(x0, x1) + 1):
            m.put(x, y0, 'c'); m.put(x, y0 + 1, 'c')
        for y in range(min(y0, y1), max(y0, y1) + 1):
            m.put(x1, y, 'c'); m.put(x1 + 1, y, 'c')
    corridor((0, 14), (12, 14))
    corridor((12, 14), (12, 5))
    corridor((12, 5), (24, 8))
    corridor((12, 16), (24, 20))
    corridor((24, 20), (36, 20))
    corridor((36, 20), (38, 8))
    corridor((38, 8), (45, 8))
    # tidal pools, shallow crossings, coral, kelp
    m.blob(24, 20, 3, 2, 'w', on='c')
    m.blob(30, 21, 2, 1, 'w', on='c')
    m.blob(24, 8, 2, 1, '~', on='c')
    m.blob(36, 20, 2, 2, '~', on='c')
    m.put(36, 20, 'b'); m.put(37, 20, 'b'); m.put(35, 20, 'b'); m.put(38, 20, 'b'); m.put(34, 20, 'b')
    m.scatter('*', 14, 1, 1, 44, 26, on='c', seed=41)
    m.scatter('k', 14, 1, 1, 44, 26, on='c', seed=42)
    m.put(0, 14, 'c'); m.put(0, 15, 'c')
    return m.rows()

MAPS['reef_caves_1'] = reef1()

def reef2():
    m = M(26, 18, 'C')
    m.blob(13, 9, 10, 6, 'c')
    m.rect(11, 15, 4, 3, 'c')        # entrance from south
    m.rect(9, 2, 8, 2, 'S')          # carved altar wall
    m.rect(10, 4, 6, 3, 's')
    m.put(12, 4, 'V'); m.put(13, 4, 'V')
    m.blob(5, 10, 2, 2, '~', on='c')
    m.blob(18, 13, 1, 1, '~', on='c')
    m.scatter('*', 6, 1, 1, 24, 16, on='c', seed=51)
    # sealed passage east (opened by script): tiles (23..25, 9)
    m.rect(23, 9, 3, 2, 'C')
    return m.rows()

MAPS['reef_caves_2'] = reef2()

def sanctum():
    m = M(30, 26, 'S')
    m.rect(3, 4, 24, 20, 's')
    m.rect(13, 24, 4, 2, 's')        # south entrance
    # water channels
    m.rect(3, 4, 24, 3, '~')         # northern pool where Gorrak rises
    m.rect(13, 4, 4, 1, '=')
    m.rect(6, 7, 2, 12, '~'); m.rect(22, 7, 2, 12, '~')
    m.rect(6, 12, 2, 1, 'b'); m.rect(22, 12, 2, 1, 'b')
    # bell dais
    m.rect(12, 7, 6, 3, 'm')
    for (x, y) in [(10, 8), (19, 8), (10, 14), (19, 14), (10, 19), (19, 19)]:
        m.put(x, y, 'I')
    m.rect(14, 10, 2, 14, 'm')
    m.put(4, 22, 'u'); m.put(25, 22, 'v')
    return m.rows()

MAPS['bell_sanctum'] = sanctum()

def ruin():
    m = M(32, 20, '~')
    m.rect(0, 0, 32, 1, '=')
    m.rect(0, 9, 32, 11, '~')
    m.rect(0, 19, 32, 1, '=')
    # higher ground the party stands on
    m.blob(10, 12, 8, 4, '_', on='~')
    m.blob(10, 12, 6, 3, '.', on='_')
    m.scatter('z', 10, 4, 9, 16, 15, on='.', seed=61)
    # drowned rooftops poking out of the water
    for (x, y, w) in [(20, 4, 4), (25, 8, 3), (3, 4, 4), (21, 14, 5)]:
        m.rect(x, y, w, 2, 'R')
    m.rect(8, 3, 4, 2, 'r')
    # broken pier
    m.rect(16, 11, 5, 2, 'p'); m.put(19, 11, '~'); m.put(22, 12, 'p')
    m.put(9, 13, 'l')
    return m.rows()

MAPS['ruin_docks'] = ruin()

# ------------------------------------------------------------------ CHAPTERS 2-4
import sys as _sys
_sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import maps_ch234
maps_ch234.build(M, MAPS)


# ------------------------------------------------------------------ DECORATION PASS
# New decor legend (art in src/art_tiles.rs):
#   walkable: f wildflowers, g pebbles, j mushrooms, q reeds, 2 shells, 3 leaves/moss, 4 puddle, 5 dirt patch
#   solid:    y lily pads, a tide pool, d driftwood/log, i stump, O mossy boulder, G crystals, Z planter,
#             A net rack, 1 rowboat, W waterfall, 9 cargo stack
#   objects:  E brazier, J stalagmite, U festival banner, F fern/palm, 8 lantern post
PATHS = set(":epbD^w")
SOLID_DECO = set("yadiOGZA1W9EJUF8")

def as_m(rows):
    m = M(len(rows[0]), len(rows))
    m.g = [list(r) for r in rows]
    return m

def neighbors(m, x, y, diag=True):
    for dy in (-1, 0, 1):
        for dx in (-1, 0, 1):
            if (dx or dy) and (diag or dx == 0 or dy == 0):
                yield m.get(x + dx, y + dy)

def deco(rows, name, seed, rules, protect=(), fixed=()):
    m = as_m(rows)
    checks = [(a, b) for (n_, a, b) in CHECKS if n_ == name]
    def ok():
        rr = m.rows()
        return all(reachable(rr, a, b) for a, b in checks)
    r = random.Random(seed)
    prot = set(protect)
    for (x, y, c) in fixed:
        if (x, y) not in prot:
            m.put(x, y, c)
    for rule in rules:
        c, n, on = rule[0], rule[1], rule[2]
        need = rule[3] if len(rule) > 3 else None
        solid_c = c in SOLID_DECO
        placed = tries = 0
        while placed < n and tries < n * 200:
            tries += 1
            x = r.randrange(m.w); y = r.randrange(m.h)
            if m.get(x, y) not in on or (x, y) in prot:
                continue
            nb = list(neighbors(m, x, y))
            if solid_c and (any(v in PATHS for v in nb) or any(v in SOLID_DECO for v in nb)):
                continue
            if need and not need(m, x, y):
                continue
            m.put(x, y, c)
            if solid_c and not ok():
                m.put(x, y, on[0] if m.get(x, y) == c and len(on) else '.')
                m.g[y][x] = rows[y][x]
                continue
            placed += 1
    return m.rows()

near_water = lambda m, x, y: any(v in ('~', '=') for v in neighbors(m, x, y, False))
near_trees = lambda m, x, y: sum(1 for v in neighbors(m, x, y) if v in ('K', 'T', 'P')) >= 3
near_cave_wall = lambda m, x, y: sum(1 for v in neighbors(m, x, y) if v == 'C') >= 3
below_wall = lambda m, x, y: m.get(x, y - 1) in ('H', 'n') and m.get(x - 1, y) not in ('D',) and m.get(x + 1, y) not in ('D',)

def apply_deco():
    MAPS['lighthouse_out'] = deco(MAPS['lighthouse_out'], 'lighthouse_out', 101,
        [('2', 6, '_'), ('f', 4, '.'), ('g', 4, '.'), ('a', 2, '_'), ('d', 1, '_')],
        protect=[(11, 9), (11, 16), (13, 10)])
    MAPS['cliff_path'] = deco(MAPS['cliff_path'], 'cliff_path', 102,
        [('2', 8, '_'), ('f', 8, '.'), ('g', 6, '.'), ('a', 3, '_'), ('d', 2, '_'), ('O', 3, '.'), ('i', 2, '.')],
        protect=[(13, 3), (22, 5), (24, 9), (33, 6), (16, 11), (2, 4), (24, 11), (8, 1)])
    MAPS['saltmere'] = deco(MAPS['saltmere'], 'saltmere', 103,
        [('f', 10, '.'), ('2', 6, '_'), ('Z', 4, '.', below_wall), ('A', 2, '_'), ('1', 2, '_', lambda m, x, y: y >= 26)],
        protect=[(14, 11), (19, 16), (28, 11), (12, 6), (30, 12), (34, 17), (35, 20), (16, 15), (1, 13), (1, 14), (7, 7)],
        fixed=[(3, 12, 'U'), (12, 12, 'U'), (21, 12, 'U'), (29, 12, 'U'), (3, 15, 'U'), (12, 16, 'U'), (22, 16, 'U'), (40, 15, '9')])
    MAPS['tide_shrine'] = deco(MAPS['tide_shrine'], 'tide_shrine', 104, [('f', 4, '%')], fixed=[(8, 4, 'E'), (13, 4, 'E')])
    MAPS['old_mere'] = deco(MAPS['old_mere'], 'old_mere', 105,
        [('F', 5, '.'), ('f', 8, '.'), ('q', 6, '_', near_water), ('A', 2, '_'), ('1', 2, '_', near_water), ('3', 6, '.')],
        protect=[(14, 18), (8, 9), (25, 7), (20, 12), (21, 15), (13, 7), (22, 7), (31, 18), (19, 11), (17, 1), (12, 17), (6, 7), (17, 4)],
        fixed=[(16, 7, '8'), (19, 7, '8'), (16, 16, '8'), (19, 16, '8')])
    MAPS['kelpwood'] = deco(MAPS['kelpwood'], 'kelpwood', 106,
        [('j', 14, '.;'), ('3', 20, '.;'), ('F', 12, '.;', near_trees), ('i', 5, '.;', near_trees), ('d', 4, '.;', near_trees),
         ('O', 4, '.;', near_trees), ('q', 8, '.;', near_water), ('y', 3, '~')],
        protect=[(8, 10), (14, 6), (18, 14), (23, 20), (28, 13), (34, 8), (38, 19), (44, 20), (13, 24), (33, 3), (47, 16), (2, 15), (46, 15), (18, 9), (1, 14)])
    MAPS['reef_caves_1'] = deco(MAPS['reef_caves_1'], 'reef_caves_1', 107,
        [('G', 10, 'c', near_cave_wall), ('J', 8, 'c', near_cave_wall), ('g', 12, 'c'), ('4', 8, 'c')],
        protect=[(9, 14), (12, 4), (22, 9), (22, 18), (33, 22), (39, 10), (3, 12), (13, 3), (28, 6), (42, 6), (43, 9), (1, 14), (1, 15), (44, 9)])
    MAPS['reef_caves_2'] = deco(MAPS['reef_caves_2'], 'reef_caves_2', 108, [('G', 3, 'c', near_cave_wall), ('g', 6, 'c')],
        protect=[(14, 5), (12, 7), (10, 8), (15, 8), (13, 10), (12, 16), (24, 9), (24, 10)],
        fixed=[(9, 5, 'E'), (16, 5, 'E')])
    MAPS['bell_sanctum'] = deco(MAPS['bell_sanctum'], 'bell_sanctum', 109, [],
        fixed=[(11, 10, 'E'), (18, 10, 'E'), (11, 17, 'E'), (18, 17, 'E'), (4, 7, 'G'), (25, 7, 'G')])
    MAPS['ruin_docks'] = deco(MAPS['ruin_docks'], 'ruin_docks', 110, [('d', 3, '_'), ('2', 4, '_')], protect=[(10, 12), (12, 12), (8, 12)])
    

WALK = set(".,;:_+epbcswm^zD%kfgjq2345$7")

def reachable(rows, start, goal, extra_walk=()):
    from collections import deque
    h, w = len(rows), len(rows[0])
    seen = {start}
    q = deque([start])
    while q:
        x, y = q.popleft()
        if (x, y) == goal:
            return True
        for dx, dy in ((1, 0), (-1, 0), (0, 1), (0, -1)):
            nx, ny = x + dx, y + dy
            if 0 <= nx < w and 0 <= ny < h and (nx, ny) not in seen and (rows[ny][nx] in WALK or (nx, ny) in extra_walk):
                seen.add((nx, ny))
                q.append((nx, ny))
    return False

CHECKS = [
    ('lighthouse_out', (11, 9), (11, 17)),
    ('cliff_path', (8, 1), (39, 9)),
    ('saltmere', (0, 13), (38, 13)),
    ('saltmere', (0, 13), (7, 7)),
    ('saltmere', (0, 13), (16, 15)),
    ('overworld_past', (9, 4), (12, 18)),
    ('overworld_past', (9, 4), (27, 13)),
    ('overworld_past', (9, 4), (39, 24)),
    ('old_mere', (17, 1), (6, 7)),
    ('old_mere', (17, 1), (19, 11)),
    ('kelpwood', (0, 14), (49, 16)),
    ('kelpwood', (0, 14), (13, 24)),
    ('kelpwood', (0, 14), (33, 3)),
    ('kelpwood', (0, 14), (46, 16)),
    ('reef_caves_1', (0, 14), (45, 8)),
    ('reef_caves_1', (0, 14), (13, 3)),
    ('reef_caves_1', (0, 14), (3, 12)),
    ('reef_caves_1', (0, 14), (28, 6)),
    ('reef_caves_1', (0, 14), (42, 6)),
    ('reef_caves_2', (12, 16), (12, 7)),
    ('bell_sanctum', (14, 23), (15, 11)),
    ('tide_shrine', (10, 9), (10, 15)),
] + maps_ch234.CHECKS

def main():
    apply_deco()
    for name, a, b in CHECKS:
        assert reachable(MAPS[name], a, b), f"{name}: {b} not reachable from {a}"
    out = ["// @generated by tools/mapgen.py — edit the generator, not this file.", "",
           "pub fn rows(id: &str) -> &'static [&'static str] {", "    match id {"]
    for name, rows in MAPS.items():
        w = len(rows[0])
        for i, r in enumerate(rows):
            assert len(r) == w, f"{name} row {i} has width {len(r)} != {w}: {r!r}"
        out.append(f'        "{name}" => &[')
        for r in rows:
            esc = r.replace('\\', '\\\\').replace('"', '\\"')
            out.append(f'            "{esc}",')
        out.append('        ],')
    out.append('        _ => &["0"],')
    out.append('    }')
    out.append('}')
    path = os.path.join(os.path.dirname(__file__), '..', 'src', 'content', 'maps_gen.rs')
    with open(path, 'w') as f:
        f.write('\n'.join(out) + '\n')
    import sys
    show = sys.argv[1:] or []
    for name in show:
        print(name)
        for i, r in enumerate(MAPS[name]):
            print(f'{i:2d} {r}')

if __name__ == '__main__':
    main()
