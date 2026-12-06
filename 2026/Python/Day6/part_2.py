#!/usr/bin/env python3
# Python port of Day6.solve2
import sys

GRID_SIZE = 2027


class GridState:
    __slots__ = ("frm", "to", "area", "to_from")

    def __init__(self, frm, to, area, to_from):
        self.frm = frm
        self.to = to
        self.area = area
        self.to_from = to_from


def grid_reader(grid, gs, w):
    f, t, a, to_from = gs.frm, gs.to, gs.area, gs.to_from
    area2 = max(a, f, t)

    if w == 10:
        grid[f].add(t)
        grid[t].add(f)
        return GridState(0, 0, area2, True)
    if w == 44:
        grid[f].add(t)
        grid[t].add(f)
        return GridState(f, 0, area2, to_from)
    if w == 45:
        return GridState(f, 0, a, False)
    if 48 <= w <= 57:
        if to_from:
            return GridState(10 * f + w - 48, 0, a, True)
        return GridState(f, 10 * t + w - 48, a, False)
    raise ValueError(f"character: {w} not recognised")


def find_corner(area, grid):
    cs = []
    for p in range(1, area + 1):
        if len(cs) == 4:
            return cs
        s = grid[p]
        if len(s) == 2:
            cs.append((p, sorted(s)))
    raise ValueError(f"no corner found (only {len(cs)})")


def build_double_grid(area, grid, to_first, to_second):
    corners = find_corner(area, grid)

    from_first = [[] for _ in range(area + 1)]
    seen_first = [0] * (area + 1)
    from_second = [[] for _ in range(area + 1)]
    seen_second = [0] * (area + 1)

    ca, na = corners[0]
    cb, nb = corners[1]
    cc, nc = corners[2]

    seen_first[ca] = 1
    for p in na:
        seen_first[p] = 1
        to_first[p] = 1
    from_first[0] = [ca]
    from_first[1] = list(na)
    to_first[ca] = 0

    def pass_(frm, to, seen, start_pos):
        pos = start_pos
        while True:
            to_see = frm[pos]
            if not to_see:
                return
            pn = set()
            for x in to_see:
                pn |= grid[x]
            nexts = sorted(n for n in pn if seen[n] == 0)
            for n in nexts:
                seen[n] = 1
                to[n] = pos + 1
            frm[pos + 1] = nexts
            pos += 1

    pass_(from_first, to_first, seen_first, 1)

    pb = to_first[cb]
    pc = to_first[cc]
    c, n = (cb, nb) if pb <= pc else (cc, nc)

    seen_second[c] = 1
    for p in n:
        seen_second[p] = 1
        to_second[p] = 1
    from_second[0] = [c]
    from_second[1] = list(n)
    to_second[c] = 0
    pass_(from_second, to_second, seen_second, 1)


def find_coords(is_test, area, grid):
    to_first = [0] * (area + 1)
    to_second = [0] * (area + 1)
    build_double_grid(area, grid, to_first, to_second)

    pa1, pa2 = to_first[1], to_first[2]
    pb1, pb2 = to_second[1], to_second[2]

    if is_test:
        x1, y1, x2, y2, goal = 11, 20, 10, 22, 7
    else:
        x1, y1, x2, y2, goal = 47, 30, 29, 59, 2026

    ss = [(1, 1), (1, -1), (-1, 1), (-1, -1)]
    dx, dy = x2 - x1, y2 - y1

    def pick_signs(target):
        matches = [s for s in ss if s[0] * dx + s[1] * dy == target]
        if len(matches) != 1:
            raise RuntimeError("signs not found")
        return matches[0]

    sax, say = pick_signs(pa2 - pa1)
    sbx, sby = pick_signs(pb2 - pb1)

    da = sax * x1 + say * y1 - pa1
    db = sbx * x1 + sby * y1 - pb1

    if not ((sbx == -sax and sby == say) or
            (sbx == sax and sby == -say)):
        raise RuntimeError("the pairs don't match")

    dag = to_first[goal]
    dbg = to_second[goal]

    if sax == sbx:
        x = (sax * (da + db + dag + dbg)) // 2
        y = (say * (dag - dbg + da - db)) // 2
    else:
        x = (sax * (dag - dbg + da - db)) // 2
        y = (say * (da + db + dag + dbg)) // 2
    return x, y


def get_coords(is_test, path):
    grid = [set() for _ in range(GRID_SIZE)]
    gs = GridState(0, 0, 0, True)
    with open(path, "rb") as fh:
        for w in fh.read():
            gs = grid_reader(grid, gs, w)
    return find_coords(is_test, gs.area, grid)


def main():
    path = sys.argv[1] if len(sys.argv) > 1 else "input.txt"
    x, y = get_coords(False, path)
    print(f"{x}, {y}")


if __name__ == "__main__":
    main()