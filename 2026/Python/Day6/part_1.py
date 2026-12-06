#!/usr/bin/env python3
# Python port of Day6.solve1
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

    if w == 10:  # '\n'
        grid[f].add(t)
        grid[t].add(f)
        return GridState(0, 0, area2, True)
    if w == 44:  # ','
        grid[f].add(t)
        grid[t].add(f)
        return GridState(f, 0, area2, to_from)
    if w == 45:  # '-'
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


def find_middle(area, grid):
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
    from_first[0] = [ca]
    from_first[1] = list(na)

    def first_pass(start_pos):
        pos = start_pos
        while True:
            to_see = from_first[pos]
            if not to_see:
                raise RuntimeError(f"firstPass: empty frontier at {pos}")
            if cb in to_see:
                return to_see, pos, cb, nb
            if cc in to_see:
                return to_see, pos, cc, nc
            pn = set()
            for x in to_see:
                pn |= grid[x]
            nexts = sorted(n for n in pn if seen_first[n] == 0)
            for n in nexts:
                seen_first[n] = 1
            from_first[pos + 1] = nexts
            pos += 1

    def second_pass(start_pos, goal):
        pos = start_pos
        while True:
            to_see = from_second[pos]
            if pos == goal:
                return to_see
            if not to_see:
                raise RuntimeError(
                    f"secondPass: empty frontier at {pos}, goal={goal}"
                )
            pn = set()
            for x in to_see:
                pn |= grid[x]
            nexts = sorted(n for n in pn if seen_second[n] == 0)
            for n in nexts:
                seen_second[n] = 1
            from_second[pos + 1] = nexts
            pos += 1

    first_diag, pos, c, n = first_pass(1)
    from_second[0] = [c]
    seen_second[c] = 1
    for p in n:
        seen_second[p] = 1
    from_second[1] = list(n)
    second_diag = second_pass(1, pos)

    second_set = set(second_diag)
    inter = [x for x in first_diag if x in second_set]
    if len(inter) == 1:
        return inter[0]
    raise RuntimeError(f"{inter} doesn't have exactly one member")


def get_middle(path):
    grid = [set() for _ in range(GRID_SIZE)]
    gs = GridState(0, 0, 0, True)
    with open(path, "rb") as fh:
        for w in fh.read():
            gs = grid_reader(grid, gs, w)
    return find_middle(gs.area, grid)


def main():
    path = sys.argv[1] if len(sys.argv) > 1 else "input.txt"
    print(get_middle(path))


if __name__ == "__main__":
    main()