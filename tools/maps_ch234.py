"""Chapters 2-4 map layouts (imported by tools/mapgen.py).

New tile chars (art in src/art/tiles.rs):
  &  lava (solid, glows)      $  ice sheet (walkable)     ?  void abyss (solid)
  6  machine/anvil (solid)    7  steam vent (walkable)
Coordinates used by src/content/world.rs are noted next to each feature.
"""
import random


def build(M, MAPS):
    # ================================================================== CHAPTER 2 — EMBERHOLD
    def ember_shore():
        m = M(36, 22, '.')
        m.rect(0, 0, 36, 2, '#')
        m.rect(0, 0, 1, 22, '#')
        m.rect(0, 17, 36, 5, '~')
        m.rect(0, 21, 36, 1, '=')
        m.hline(0, 35, 16, '_')
        m.hline(0, 35, 15, '_')
        for x in range(36):
            if (x * 7) % 5 == 0:
                m.put(x, 14, '_')
            if (x * 3) % 7 == 0:
                m.put(x, 17, '_')
        m.blob(16, 5, 3, 2, '&')           # lava pool
        m.blob(25, 13, 2, 1, '&')
        m.blob(4, 6, 2, 2, '#')
        m.path([(8, 14), (8, 10), (35, 10)], ':')   # arrival (8,14) -> east exit (35,9..10)
        m.put(35, 9, ':')
        m.scatter('T', 10, 2, 2, 34, 13, seed=201)
        m.scatter('O', 6, 2, 2, 34, 13, seed=202)
        m.scatter('7', 6, 2, 2, 34, 13, seed=203)
        m.scatter(',', 30, 1, 2, 34, 14, seed=204)
        m.rect(26, 4, 3, 3, '.')                    # Vesper's rock (27,5)
        m.put(26, 3, '#'); m.put(28, 3, '#')
        m.path([(8, 10), (8, 14)], ':')
        m.path([(27, 10), (27, 6)], ':')
        return m.rows()

    def cinderfall():
        m = M(40, 28, '.')
        m.rect(0, 0, 40, 1, '#'); m.rect(0, 0, 1, 28, '#'); m.rect(39, 0, 1, 28, '#')
        m.put(19, 0, ':'); m.put(20, 0, ':')                       # north exit (19..20, 0)
        m.put(0, 14, ':'); m.put(0, 15, ':')                       # west entry
        m.rect(0, 24, 40, 2, '&')                                   # lava river south
        m.rect(0, 26, 40, 2, '#')
        m.rect(19, 24, 2, 2, 'b')                                   # bridge to lookout
        m.rect(17, 26, 6, 2, '.')
        # roads
        m.hline(0, 30, 14, ':', 2)
        m.vline(19, 0, 23, ':', 2)
        m.hline(6, 33, 9, ':')
        # buildings (after roads)
        m.house(14, 2, 12, roof=3, wall=3, door=5)                  # Kael's forge hall: door (19,7)
        m.house(3, 3, 7, roof=2, wall=2, door=3)                    # house A door (6,6)
        m.house(30, 3, 7, roof=2, wall=2, door=3)                   # house B door (33,6)
        m.house(3, 17, 7, roof=2, wall=2, door=3)                   # house C door (6,20)
        m.house(30, 17, 7, roof=2, wall=2, door=3)                  # house D door (33,20)
        # market stalls: merchants stand north of them at (12,11) and (26,11)
        m.put(12, 12, 'M'); m.put(13, 12, 'M')
        m.put(26, 12, 'M'); m.put(27, 12, 'M')
        m.put(19, 16, '@')                                          # forge well (plaza)
        for (x, y) in [(15, 10), (24, 10), (15, 18), (24, 18), (9, 14), (30, 14)]:
            m.put(x, y, '8')
        m.put(12, 8, '6'); m.put(27, 8, '6'); m.put(10, 21, '6')
        m.put(23, 21, 'E'); m.put(16, 21, 'E')
        m.scatter(',', 30, 1, 1, 38, 22, seed=211)
        m.scatter('7', 4, 1, 1, 38, 22, seed=212)
        m.scatter('T', 6, 1, 1, 38, 22, seed=213)
        m.hline(0, 30, 14, ':', 2)
        m.vline(19, 8, 23, ':', 2)
        return m.rows()

    MAPS['cinderfall_hall'] = [
        "SSSSSSSSSSSSSSSSSS",
        "SSSSSSSSSSSSSSSSSS",
        "SsE&&&&&&&&&&&&EsS",
        "SssssssssssssssssS",
        "Ss6sssssssssss6ssS",
        "SssssmmmmmmssssssS",
        "SssssmmmmmmssssvsS",
        "SsussmmmmmmssssssS",
        "SssssssssssssssssS",
        "SsXXsssssssssXXssS",
        "SssssssssssssssssS",
        "SSSSSSSSssSSSSSSSS",
    ]

    def ashen_wastes():
        m = M(50, 30, '.')
        m.rect(0, 0, 50, 1, '#'); m.rect(0, 0, 1, 30, '#'); m.rect(49, 0, 1, 30, '#'); m.rect(0, 29, 50, 1, '#')
        m.put(19, 29, ':'); m.put(20, 29, ':')                     # south entry (from cinderfall)
        m.put(49, 6, ':'); m.put(49, 7, ':')                       # east exit -> forge_depths
        # great lava river, crossed by Cinderjaw's bridge at x=33..34, y=11..12
        for y in range(1, 29):
            x = 33 + int(2 * __import__('math').sin(y * 0.45))
            m.rect(x - 1, y, 3, 1, '&')
        # western lava channel with a bridge
        for x in range(1, 19):
            y = 17 + int(1.4 * __import__('math').sin(x * 0.7))
            m.rect(x, y, 1, 2 + (x % 3 == 0), '&')
        for y in range(15, 21):
            if m.get(9, y) == '&' or m.get(10, y) == '&':
                m.put(9, y, 'b'); m.put(10, y, 'b')
        # path
        pts = [(19, 28), (19, 22), (10, 22), (10, 12), (24, 12), (24, 11), (37, 11), (37, 6), (49, 6)]
        m.path(pts, ':', 2)
        m.path([(10, 22), (10, 16)], ':', 2)
        for y in range(9, 15):
            for x in range(28, 40):
                if m.get(x, y) == '&' and y in (11, 12):
                    m.put(x, y, 'b')
        # obsidian spires, charred trees, vents
        m.scatter('#', 22, 2, 2, 47, 27, seed=221)
        m.scatter('O', 14, 2, 2, 47, 27, seed=222)
        m.scatter('T', 26, 2, 2, 47, 27, seed=223)
        m.scatter('7', 10, 2, 2, 47, 27, seed=224)
        m.scatter(',', 60, 2, 2, 47, 27, seed=225)
        m.blob(42, 22, 3, 2, '&')
        m.blob(6, 6, 2, 2, '&')
        # side areas (chests)
        m.blob(5, 25, 3, 2, '.')
        m.blob(44, 15, 3, 3, '.')
        m.blob(27, 3, 3, 2, '.')
        m.path([(10, 22), (5, 22), (5, 25)], ':')
        m.path([(37, 11), (44, 11), (44, 15)], ':')
        m.path([(24, 11), (24, 5), (27, 5), (27, 3)], ':')
        m.path(pts, ':', 2)
        m.rect(31, 11, 6, 2, 'b')
        return m.rows()

    def forge_depths():
        m = M(46, 30, 'C')
        rooms = [(3, 14, 3, 3), (12, 14, 5, 4), (12, 5, 4, 3), (24, 8, 5, 4), (24, 21, 6, 4), (36, 20, 5, 4), (38, 8, 5, 4), (43, 8, 2, 2)]
        for (cx, cy, rx, ry) in rooms:
            m.blob(cx, cy, rx, ry, 'c')

        def corridor(a, b):
            (x0, y0), (x1, y1) = a, b
            for x in range(min(x0, x1), max(x0, x1) + 1):
                m.put(x, y0, 'c'); m.put(x, y0 + 1, 'c')
            for y in range(min(y0, y1), max(y0, y1) + 1):
                m.put(x1, y, 'c'); m.put(x1 + 1, y, 'c')
        corridor((0, 14), (12, 14))
        corridor((12, 14), (12, 5))
        corridor((12, 5), (24, 8))
        corridor((12, 16), (24, 21))
        corridor((24, 21), (36, 20))
        corridor((36, 20), (38, 8))
        corridor((38, 8), (45, 8))
        # lava lakes with stepping bridges
        m.blob(24, 21, 3, 2, '&', on='c')
        m.rect(20, 21, 9, 2, 'b')
        m.blob(24, 8, 2, 1, '&', on='c')
        m.blob(36, 14, 2, 3, '&', on='c')
        m.rect(36, 13, 2, 4, 'b')
        m.scatter('G', 10, 1, 1, 44, 28, on='c', seed=231)
        m.scatter('6', 5, 1, 1, 44, 28, on='c', seed=232)
        m.scatter('7', 8, 1, 1, 44, 28, on='c', seed=233)
        m.put(0, 14, 'c'); m.put(0, 15, 'c')
        m.put(45, 8, 'c'); m.put(45, 9, 'c')
        return m.rows()

    def ember_crucible():
        m = M(30, 24, 'S')
        m.rect(3, 3, 24, 19, 's')
        m.rect(13, 22, 4, 2, 's')                  # south entrance (13..16, 23)
        m.rect(3, 3, 24, 4, '&')                   # lava lake where Pyraxis rises
        m.rect(12, 7, 6, 4, 'm')                   # the casting floor (bell mold prop at 15,9)
        for (x, y) in [(5, 9), (24, 9), (5, 16), (24, 16)]:
            m.put(x, y, 'E')
        m.put(9, 12, '6'); m.put(20, 12, '6')
        m.rect(14, 11, 2, 11, 'm')
        m.put(4, 20, 'u'); m.put(25, 20, 'v')
        m.rect(6, 7, 2, 1, '&'); m.rect(22, 7, 2, 1, '&')
        return m.rows()

    MAPS['ember_shore'] = ember_shore()
    MAPS['cinderfall'] = cinderfall()
    MAPS['ashen_wastes'] = ashen_wastes()
    MAPS['forge_depths'] = forge_depths()
    MAPS['ember_crucible'] = ember_crucible()

    # ================================================================== CHAPTER 3 — RIMEHAVEN
    def frozen_bay():
        m = M(40, 26, '$')
        m.rect(0, 0, 40, 4, '.')                   # snowy north shore
        m.rect(0, 0, 40, 1, 'T')
        m.scatter('T', 14, 0, 1, 39, 2, on='.', seed=301)
        # the old lighthouse rock (west), frozen and dark
        m.blob(6, 6, 4, 3, '#')
        m.rect(4, 3, 4, 6, 'L')
        m.put(5, 8, 'L')
        m.blob(6, 10, 4, 1, '.', on='$#')
        # rooftops of drowned Saltmere frozen into the ice
        for (x, y, w, c) in [(14, 8, 6, 'R'), (24, 6, 5, 'R'), (12, 16, 5, 'r'), (27, 15, 6, 'R'), (20, 20, 4, 'r'), (33, 9, 4, 'R')]:
            m.rect(x, y, w, 2, c)
        # dark water cracks
        for (cx, cy, rx, ry) in [(9, 18, 2, 1), (31, 21, 3, 1), (22, 12, 1, 1), (36, 17, 1, 2)]:
            m.blob(cx, cy, rx, ry, '~', on='$')
        m.rect(0, 24, 40, 2, '~'); m.rect(0, 25, 40, 1, '=')
        m.put(39, 4, '.'); m.put(39, 5, '.')       # NE exit -> rimehaven (39,4..5)
        m.path([(20, 21), (20, 4)], '$')
        m.scatter('G', 6, 1, 5, 38, 22, on='$', seed=302)
        m.scatter(',', 16, 0, 1, 39, 3, on='.', seed=303)
        return m.rows()

    def rimehaven():
        m = M(42, 30, '.')
        m.rect(0, 0, 42, 2, '#'); m.rect(0, 0, 1, 30, '#'); m.rect(41, 0, 1, 30, '#'); m.rect(0, 28, 42, 2, '#')
        m.put(0, 14, 'e'); m.put(0, 15, 'e')                       # west entry
        m.put(41, 14, 'e'); m.put(41, 15, 'e')                     # east exit -> glacier_pass
        m.hline(0, 41, 14, 'e', 2)
        m.vline(20, 2, 27, 'e', 2)
        # the bell tower in the centre: a tall hall, doors (20,10)/(21,10); the Frost Bell prop sits on its roof
        m.house(16, 3, 10, roof=5, wall=3, door=4)
        m.put(21, 10, 'D')
        for (x, y) in [(15, 6), (26, 6), (15, 9), (26, 9)]:
            m.put(x, y, '6')
        m.put(14, 11, '7'); m.put(27, 11, '7')
        # houses
        m.house(3, 3, 8, roof=3, wall=2, door=4)                    # Ilse's lab: door (7,7)
        m.house(31, 3, 7, roof=3, wall=2, door=3)                   # inn: door (34,7)
        m.house(3, 18, 7, roof=2, wall=2, door=3)                   # house door (6,21)
        m.house(31, 18, 7, roof=2, wall=2, door=3)                  # house door (34,21)
        m.house(12, 20, 6, roof=2, wall=2, door=2)                  # house door (14,23)
        m.house(24, 20, 6, roof=2, wall=2, door=3)                  # house door (27,23)
        m.put(9, 12, 'M'); m.put(10, 12, 'M')                       # items: merchant (9,11)
        m.put(31, 12, 'M'); m.put(32, 12, 'M')                      # gear: merchant (31,11)
        for (x, y) in [(12, 13), (29, 13), (12, 17), (29, 17), (20, 25)]:
            m.put(x, y, 'l')
        m.scatter('T', 6, 1, 2, 40, 27, seed=311)
        m.scatter(',', 30, 1, 2, 40, 27, seed=312)
        m.scatter('6', 3, 1, 2, 40, 27, seed=313)
        m.hline(0, 41, 14, 'e', 2)
        m.vline(20, 11, 27, 'e', 2)
        m.path([(7, 8), (7, 13)], 'e'); m.path([(34, 8), (34, 13)], 'e')
        return m.rows()

    MAPS['rimehaven_lab'] = [
        "BBBBBBBBBBBBBBBB",
        "BBQQBB66BBBBQQBB",
        "B++++++++++++++B",
        "B6+++++++++++Y+B",
        "B6++++XX++++++YB",
        "B+++++XX+++++++B",
        "B++mmmm++++++66B",
        "B++mmmm++++++++B",
        "Bu+++++++++++v+B",
        "B++++++++++++++B",
        "BBBBBBB++BBBBBBB",
    ]

    def glacier_pass():
        m = M(50, 30, 'T')
        r = random.Random(321)
        pts = [(0, 15), (8, 15), (8, 24), (20, 24), (20, 8), (30, 8), (30, 20), (40, 20), (40, 8), (49, 8)]
        for (x0, y0), (x1, y1) in zip(pts, pts[1:]):
            for x in range(min(x0, x1), max(x0, x1) + 1):
                for k in range(-1, 2):
                    m.put(x, y0 + k, '.')
            for y in range(min(y0, y1), max(y0, y1) + 1):
                for k in range(-1, 2):
                    m.put(x1 + k, y, '.')
        for (cx, cy, rx, ry) in [(8, 20, 4, 4), (20, 16, 4, 6), (30, 14, 5, 4), (40, 14, 4, 5), (13, 5, 4, 2), (45, 25, 3, 2)]:
            m.blob(cx, cy, rx, ry, '.')
        m.blob(24, 16, 3, 5, '$')                 # frozen lake
        m.blob(25, 17, 1, 1, '~')
        for y in range(m.h):
            for x in range(m.w):
                if m.get(x, y) == 'T' and r.random() < 0.3:
                    m.put(x, y, 'K')
                if m.get(x, y) == 'T' and r.random() < 0.12:
                    m.put(x, y, '#')
        m.scatter(',', 40, 1, 1, 48, 28, seed=322)
        m.scatter('O', 8, 1, 1, 48, 28, seed=323)
        m.scatter('t', 8, 1, 1, 48, 28, seed=324)
        m.path([(20, 8), (20, 5), (13, 5)], '.')
        m.path([(40, 20), (45, 20), (45, 25)], '.')
        m.path([(45, 8), (49, 8)], '.')
        m.rect(34, 7, 2, 3, '.')                  # the narrow pass (Frostwarden at 37,8)
        return m.rows()

    def clockwork_vault():
        m = M(46, 30, 'C')
        rooms = [(3, 14, 3, 3), (12, 14, 5, 4), (12, 5, 4, 3), (24, 8, 5, 4), (24, 21, 6, 4), (36, 21, 5, 4), (38, 8, 6, 5)]
        for (cx, cy, rx, ry) in rooms:
            m.blob(cx, cy, rx, ry, 'c')

        def corridor(a, b):
            (x0, y0), (x1, y1) = a, b
            for x in range(min(x0, x1), max(x0, x1) + 1):
                m.put(x, y0, 'c'); m.put(x, y0 + 1, 'c')
            for y in range(min(y0, y1), max(y0, y1) + 1):
                m.put(x1, y, 'c'); m.put(x1 + 1, y, 'c')
        corridor((0, 14), (12, 14))
        corridor((12, 14), (12, 5))
        corridor((12, 5), (24, 8))
        corridor((12, 16), (24, 21))
        corridor((24, 21), (36, 21))
        corridor((36, 21), (38, 8))
        m.blob(24, 21, 3, 2, '$', on='c')
        m.blob(25, 22, 1, 0, '~', on='$')
        m.blob(24, 8, 2, 1, '$', on='c')
        m.scatter('6', 14, 1, 1, 44, 28, on='c', seed=331)
        m.scatter('7', 8, 1, 1, 44, 28, on='c', seed=332)
        m.scatter('G', 8, 1, 1, 44, 28, on='c', seed=333)
        # the Bellheart chamber
        m.rect(36, 5, 8, 6, 'c')
        m.rect(39, 4, 2, 1, '6')
        m.put(0, 14, 'c'); m.put(0, 15, 'c')
        corridor((0, 14), (12, 14))
        corridor((36, 21), (38, 8))
        return m.rows()

    def frost_belfry():
        m = M(28, 22, 'S')
        m.rect(3, 3, 22, 17, 's')
        m.rect(12, 20, 4, 2, 's')                 # stair down (12..15, 21)
        m.rect(11, 4, 6, 4, 'm')                  # bell platform (bell prop at 14,6)
        for (x, y) in [(4, 4), (23, 4), (4, 18), (23, 18)]:
            m.put(x, y, '6')
        for (x, y) in [(8, 9), (19, 9), (8, 15), (19, 15)]:
            m.put(x, y, 'I')
        m.put(6, 12, '7'); m.put(21, 12, '7')
        m.rect(13, 8, 2, 12, 'm')
        return m.rows()

    MAPS['frozen_bay'] = frozen_bay()
    MAPS['rimehaven'] = rimehaven()
    MAPS['glacier_pass'] = glacier_pass()
    MAPS['clockwork_vault'] = clockwork_vault()
    MAPS['frost_belfry'] = frost_belfry()

    # ================================================================== CHAPTER 4 — THE HOLLOW
    def hollow_shore():
        m = M(40, 26, '?')
        islands = [(6, 19, 5, 4), (14, 13, 5, 4), (24, 15, 6, 5), (31, 7, 5, 4), (17, 5, 4, 3), (35, 18, 3, 3)]
        for (cx, cy, rx, ry) in islands:
            m.blob(cx, cy, rx, ry, '.')
        m.path([(6, 19), (14, 19), (14, 13)], '.', 2)
        m.path([(14, 13), (24, 13), (24, 15)], '.', 2)
        m.path([(24, 15), (31, 15), (31, 7)], '.', 2)
        m.path([(31, 7), (39, 7), (39, 5)], '.', 2)          # NE exit (39,5..6)
        m.path([(14, 13), (17, 13), (17, 5)], '.')
        m.path([(31, 15), (35, 15), (35, 18)], '.')
        # fragments of other ages
        m.rect(15, 3, 4, 2, 'R'); m.rect(15, 5, 4, 1, 'H')   # an Old Mere hut, half-eaten
        m.rect(28, 17, 2, 2, 'L')
        m.scatter('G', 10, 1, 1, 38, 24, on='.', seed=401)
        m.scatter('T', 8, 1, 1, 38, 24, on='.', seed=402)
        m.scatter(',', 24, 1, 1, 38, 24, on='.', seed=403)
        m.path([(6, 19), (14, 19), (14, 13)], '.', 2)
        m.path([(14, 13), (24, 13), (24, 15)], '.', 2)
        m.path([(24, 15), (31, 15), (31, 7)], '.', 2)
        m.path([(31, 7), (39, 7), (39, 5)], '.', 2)
        return m.rows()

    def echo_halls():
        m = M(52, 30, '?')
        # central hall of bells (26,15)
        m.blob(26, 15, 7, 5, 's')
        m.rect(25, 12, 2, 2, 'm')
        # four wings
        m.blob(9, 15, 7, 6, '.')                  # west: the reef (water + coral)
        m.blob(26, 5, 8, 4, '.')                  # north: the forge (lava)
        m.blob(43, 15, 7, 6, '.')                 # east: the ice ($ + machines)
        m.blob(26, 25, 6, 3, '.')                 # south: entry
        m.path([(26, 28), (26, 20)], 's', 2)      # entry (26..27, 29)
        m.rect(26, 28, 2, 2, '.')
        m.path([(19, 15), (16, 15)], 's', 2)
        m.path([(33, 15), (36, 15)], 's', 2)
        m.path([(26, 10), (26, 9)], 's', 2)
        m.vline(26, 0, 9, '.', 2)                 # north exit (26..27, 0) -> spire
        # reef wing details
        m.blob(7, 13, 2, 2, '~', on='.'); m.scatter('*', 6, 3, 10, 15, 20, on='.', seed=411); m.scatter('k', 8, 3, 10, 15, 20, on='.', seed=412)
        # forge wing details
        m.blob(22, 4, 2, 1, '&', on='.'); m.blob(31, 4, 2, 1, '&', on='.'); m.put(24, 6, '6'); m.put(29, 6, '6'); m.put(26, 3, 'E')
        # ice wing details
        m.blob(44, 14, 3, 3, '$', on='.'); m.put(46, 11, '6'); m.put(40, 19, '6'); m.scatter('G', 4, 37, 10, 49, 20, on='.', seed=413)
        m.scatter('G', 6, 1, 1, 50, 28, on='s', seed=414)
        m.vline(26, 0, 9, '.', 2)
        return m.rows()

    def hollow_spire():
        m = M(30, 44, '?')
        pts = [(15, 43), (15, 38), (5, 38), (5, 30), (24, 30), (24, 22), (6, 22), (6, 14), (22, 14), (22, 7), (15, 7), (15, 0)]
        for (x0, y0), (x1, y1) in zip(pts, pts[1:]):
            for x in range(min(x0, x1), max(x0, x1) + 1):
                for k in range(0, 2):
                    m.put(x, y0 + k, '.')
            for y in range(min(y0, y1), max(y0, y1) + 1):
                for k in range(0, 2):
                    m.put(x1 + k, y, '.')
        for (cx, cy) in [(15, 40), (5, 34), (24, 26), (6, 18), (22, 10), (15, 3)]:
            m.blob(cx, cy, 3, 2, '.')
        m.scatter('#', 10, 1, 1, 28, 42, on='?', seed=421)
        m.scatter('G', 10, 1, 1, 28, 42, on='.', seed=422)
        for (x0, y0), (x1, y1) in zip(pts, pts[1:]):
            for x in range(min(x0, x1), max(x0, x1) + 1):
                m.put(x, y0, '.')
            for y in range(min(y0, y1), max(y0, y1) + 1):
                m.put(x1, y, '.')
        return m.rows()

    def dawn_bell():
        m = M(28, 22, '?')
        m.blob(14, 11, 11, 8, 's')
        m.rect(13, 19, 2, 3, 's')                 # entry from below (13..14, 21)
        m.rect(11, 4, 6, 4, 'm')                  # the Dawn Bell (prop at 14,6)
        for (x, y) in [(6, 7), (21, 7), (6, 15), (21, 15)]:
            m.put(x, y, 'I')
        m.scatter('G', 6, 3, 3, 24, 18, on='s', seed=431)
        m.rect(13, 8, 2, 11, 'm')
        return m.rows()

    MAPS['hollow_shore'] = hollow_shore()
    MAPS['echo_halls'] = echo_halls()
    MAPS['hollow_spire'] = hollow_spire()
    MAPS['dawn_bell'] = dawn_bell()

    # ================================================================== WORLD MAPS (one per era)
    def world(w, h, sea, land_blobs, seed):
        m = M(w, h, sea)
        for (cx, cy, rx, ry) in land_blobs:
            m.blob(cx, cy, rx, ry, '.', on=sea)
        return m

    def coast(m, sea, shore):
        for y in range(m.h):
            for x in range(m.w):
                if m.get(x, y) == '.':
                    for dx, dy in ((1, 0), (-1, 0), (0, 1), (0, -1)):
                        if m.get(x + dx, y + dy) == sea:
                            m.put(x, y, shore)
                            break

    def emberhold_isle():
        m = world(40, 30, '~', [(19, 14, 16, 11), (9, 22, 6, 5), (30, 23, 6, 4)], 501)
        coast(m, '~', '_')
        for y in range(m.h):
            for x in range(m.w):
                if m.get(x, y) == '~' and (x < 1 or y < 1 or x > 38 or y > 28):
                    m.put(x, y, '=')
        m.blob(20, 6, 6, 3, '#', on='._')          # the volcano massif
        m.blob(20, 5, 1, 1, '&', on='#')
        m.path([(21, 6), (21, 9), (27, 9), (27, 14), (33, 14)], '&')   # lava river to the sea
        m.blob(9, 9, 3, 2, 'T', on='.')
        m.scatter('T', 22, 2, 2, 37, 27, seed=502)
        m.scatter('O', 10, 2, 2, 37, 27, seed=503)
        m.scatter(',', 30, 2, 2, 37, 27, seed=504)
        # roads between: beach (8,22) village (14,14) wastes gate (24,16) grotto (30,24)
        m.path([(8, 21), (8, 18), (14, 18), (14, 15)], ':')
        m.path([(14, 15), (24, 15), (24, 16)], ':')
        m.path([(14, 18), (22, 18), (22, 23), (30, 23)], ':')
        for (x, y) in [(27, 14), (27, 15)]:
            m.put(x, y, 'b')
        return m.rows()

    def frost_coast():
        m = M(40, 28, '.')
        m.rect(0, 19, 40, 9, '$')                 # frozen sea
        for (cx, cy, rx, ry) in [(6, 24, 2, 1), (30, 25, 3, 1), (18, 26, 2, 1)]:
            m.blob(cx, cy, rx, ry, '~', on='$')
        m.rect(0, 27, 40, 1, '~')
        m.blob(30, 5, 8, 4, '#')                  # ice peaks NE
        m.blob(8, 5, 6, 3, '#')
        m.blob(21, 3, 4, 2, '#')
        m.scatter('T', 30, 1, 1, 38, 18, seed=511)
        m.scatter('K', 12, 1, 1, 38, 18, seed=512)
        m.scatter(',', 30, 1, 1, 38, 18, seed=513)
        # nodes: frozen bay (10,20) rimehaven (20,12) glacier pass (33,10)
        m.path([(10, 19), (10, 15), (20, 15), (20, 13)], ':')
        m.path([(20, 15), (33, 15), (33, 11)], ':')
        m.rect(32, 9, 3, 3, '.')
        return m.rows()

    def hollow_sea():
        m = M(40, 28, '?')
        for (cx, cy, rx, ry) in [(8, 20, 5, 4), (24, 13, 6, 4), (33, 22, 5, 3), (24, 5, 3, 2), (15, 9, 3, 2)]:
            m.blob(cx, cy, rx, ry, '.', on='?')
        # glass bridges between islands
        m.path([(8, 19), (8, 15), (18, 15), (18, 13), (24, 13)], '.', 2)
        m.path([(24, 13), (24, 18), (33, 18), (33, 21)], '.', 2)
        m.path([(24, 13), (24, 6)], '.')
        m.path([(18, 13), (15, 13), (15, 10)], '.')
        m.scatter('G', 10, 1, 1, 38, 26, on='.', seed=521)
        m.scatter('T', 8, 1, 1, 38, 26, on='.', seed=522)
        m.scatter('#', 12, 1, 1, 38, 26, on='?', seed=523)
        m.path([(8, 19), (8, 15), (18, 15), (18, 13), (24, 13)], '.', 2)
        m.path([(24, 13), (24, 18), (33, 18), (33, 21)], '.', 2)
        m.path([(24, 13), (24, 6)], '.')
        m.path([(18, 13), (15, 13), (15, 10)], '.')
        for (x, y) in [(22, 9), (22, 10)]:
            m.put(x, y, '.')
        return m.rows()

    def nodes(rows, pts, c):
        g = [list(r) for r in rows]
        for (x, y) in pts:
            g[y][x] = c
        return [''.join(r) for r in g]

    # location tiles (warps) are always walkable
    MAPS['emberhold_isle'] = nodes(emberhold_isle(), [(8, 22), (8, 21), (14, 14), (24, 17), (31, 23)], ':')
    MAPS['frost_coast'] = nodes(frost_coast(), [(10, 20), (20, 12), (33, 9)], ':')
    MAPS['hollow_sea'] = nodes(hollow_sea(), [(8, 20), (27, 11), (26, 11), (36, 22), (35, 22)], '.')

    # ================================================================== OPTIONAL DUNGEONS
    def glass_grotto():
        m = M(40, 26, 'C')
        rooms = [(3, 12, 3, 3), (11, 12, 4, 4), (11, 4, 4, 3), (21, 6, 4, 3), (21, 19, 5, 3), (30, 13, 4, 5), (35, 13, 3, 4)]
        for (cx, cy, rx, ry) in rooms:
            m.blob(cx, cy, rx, ry, 'c')

        def corridor(a, b):
            (x0, y0), (x1, y1) = a, b
            for x in range(min(x0, x1), max(x0, x1) + 1):
                m.put(x, y0, 'c'); m.put(x, y0 + 1, 'c')
            for y in range(min(y0, y1), max(y0, y1) + 1):
                m.put(x1, y, 'c'); m.put(x1 + 1, y, 'c')
        corridor((0, 12), (11, 12))
        corridor((11, 12), (11, 4))
        corridor((11, 4), (21, 6))
        corridor((11, 14), (21, 19))
        corridor((21, 19), (30, 13))
        corridor((21, 6), (30, 13))
        corridor((30, 13), (36, 13))
        m.scatter('G', 26, 1, 1, 38, 24, on='c', seed=531)
        m.blob(21, 19, 2, 1, '&', on='c')
        m.scatter('7', 5, 1, 1, 38, 24, on='c', seed=532)
        m.put(0, 12, 'c'); m.put(0, 13, 'c')
        corridor((0, 12), (11, 12))
        corridor((30, 13), (36, 13))
        return m.rows()

    def frozen_lighthouse():
        m = M(20, 34, 'C')
        # spiral climb: south door (9..10, 33) -> lamp room at the top
        pts = [(9, 31), (16, 31), (16, 25), (3, 25), (3, 19), (16, 19), (16, 13), (3, 13), (3, 8), (9, 8)]
        for (x0, y0), (x1, y1) in zip(pts, pts[1:]):
            for x in range(min(x0, x1), max(x0, x1) + 1):
                m.put(x, y0, 'c'); m.put(x, y0 + 1, 'c')
            for y in range(min(y0, y1), max(y0, y1) + 1):
                m.put(x1, y, 'c'); m.put(x1 + 1, y, 'c')
        m.rect(9, 31, 2, 3, 'c')
        for (cx, cy) in [(9, 28), (9, 22), (9, 16)]:
            m.blob(cx, cy, 4, 1, 'c')
        m.blob(9, 5, 6, 3, 'c')                   # the lamp room
        m.rect(9, 6, 2, 3, 'c')
        m.scatter('$', 14, 1, 1, 18, 30, on='c', seed=541)
        m.scatter('G', 6, 1, 1, 18, 30, on='c', seed=542)
        m.scatter('6', 4, 1, 1, 18, 30, on='c', seed=543)
        for (x0, y0), (x1, y1) in zip(pts, pts[1:]):
            for x in range(min(x0, x1), max(x0, x1) + 1):
                if m.get(x, y0) == 'G': m.put(x, y0, 'c')
            for y in range(min(y0, y1), max(y0, y1) + 1):
                if m.get(x1, y) == 'G': m.put(x1, y, 'c')
        return m.rows()

    def memory_garden():
        m = M(40, 30, '?')
        for (cx, cy, rx, ry) in [(6, 15, 4, 4), (16, 8, 5, 3), (17, 22, 5, 3), (28, 15, 6, 5), (35, 6, 3, 2), (35, 25, 3, 2)]:
            m.blob(cx, cy, rx, ry, '.', on='?')
        m.path([(0, 15), (6, 15), (6, 8), (16, 8)], '.', 2)
        m.path([(6, 15), (6, 22), (17, 22)], '.', 2)
        m.path([(16, 8), (22, 8), (22, 15), (28, 15)], '.', 2)
        m.path([(17, 22), (22, 22), (22, 15)], '.', 2)
        m.path([(28, 15), (35, 15), (35, 7)], '.')
        m.path([(35, 15), (35, 24)], '.')
        m.scatter('f', 40, 1, 1, 38, 28, on='.', seed=551)
        m.scatter('T', 10, 1, 1, 38, 28, on='.', seed=552)
        m.scatter('G', 8, 1, 1, 38, 28, on='.', seed=553)
        m.rect(15, 6, 3, 1, 'H'); m.rect(15, 5, 3, 1, 'R')   # a remembered hut
        m.put(0, 15, '.'); m.put(0, 16, '.')
        for pts, wd in [([(0, 15), (6, 15), (6, 8), (16, 8)], 2), ([(6, 15), (6, 22), (17, 22)], 2), ([(16, 8), (22, 8), (22, 15), (28, 15)], 2),
                        ([(17, 22), (22, 22), (22, 15)], 2), ([(28, 15), (35, 15), (35, 7)], 1), ([(35, 15), (35, 24)], 1)]:
            m.path(pts, '.', wd)
        return m.rows()

    MAPS['glass_grotto'] = glass_grotto()
    MAPS['frozen_lighthouse'] = frozen_lighthouse()
    MAPS['memory_garden'] = memory_garden()

    # door into the buried lighthouse (frozen_bay)
    rows = [list(r) for r in MAPS['frozen_bay']]
    rows[8][5] = 'D'
    rows[9][5] = '$'
    MAPS['frozen_bay'] = [''.join(r) for r in rows]


CHECKS = [
    ('ember_shore', (8, 14), (35, 10)),
    ('ember_shore', (8, 14), (27, 6)),
    ('cinderfall', (0, 14), (19, 8)),
    ('cinderfall', (0, 14), (19, 0)),
    ('cinderfall', (0, 14), (20, 26)),
    ('cinderfall', (0, 14), (12, 13)),
    ('cinderfall', (0, 14), (26, 13)),
    ('cinderfall_hall', (8, 10), (9, 6)),
    ('ashen_wastes', (19, 28), (49, 6)),
    ('ashen_wastes', (19, 28), (5, 25)),
    ('ashen_wastes', (19, 28), (44, 15)),
    ('ashen_wastes', (19, 28), (27, 3)),
    ('forge_depths', (0, 14), (45, 8)),
    ('ember_crucible', (14, 22), (15, 12)),
    ('frozen_bay', (20, 21), (39, 4)),
    ('rimehaven', (0, 14), (41, 14)),
    ('rimehaven', (0, 14), (7, 8)),
    ('rimehaven', (0, 14), (20, 11)),
    ('rimehaven', (0, 14), (34, 8)),
    ('rimehaven', (0, 14), (9, 13)),
    ('rimehaven', (0, 14), (31, 13)),
    ('rimehaven_lab', (7, 9), (8, 5)),
    ('glacier_pass', (0, 15), (49, 8)),
    ('glacier_pass', (0, 15), (13, 5)),
    ('glacier_pass', (0, 15), (45, 25)),
    ('clockwork_vault', (0, 14), (40, 7)),
    ('frost_belfry', (13, 21), (14, 9)),
    ('hollow_shore', (6, 19), (39, 5)),
    ('hollow_shore', (6, 19), (17, 6)),
    ('hollow_shore', (6, 19), (35, 18)),
    ('echo_halls', (26, 29), (26, 0)),
    ('echo_halls', (26, 29), (8, 15)),
    ('echo_halls', (26, 29), (44, 18)),
    ('echo_halls', (26, 29), (26, 5)),
    ('hollow_spire', (15, 43), (15, 0)),
    ('dawn_bell', (13, 21), (14, 9)),
    ('emberhold_isle', (8, 21), (14, 15)),
    ('emberhold_isle', (8, 21), (24, 16)),
    ('emberhold_isle', (8, 21), (30, 23)),
    ('frost_coast', (10, 19), (20, 13)),
    ('frost_coast', (10, 19), (33, 10)),
    ('hollow_sea', (8, 19), (24, 13)),
    ('hollow_sea', (8, 19), (33, 21)),
    ('glass_grotto', (0, 12), (36, 13)),
    ('frozen_lighthouse', (9, 32), (9, 5)),
    ('memory_garden', (0, 15), (35, 7)),
    ('memory_garden', (0, 15), (35, 24)),
    ('memory_garden', (0, 15), (16, 9)),
    ('frozen_bay', (20, 21), (5, 9)),
]
