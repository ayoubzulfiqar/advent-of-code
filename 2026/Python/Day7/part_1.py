#!/usr/bin/env python3
# Python port of Day7.solve1 — Gaussian elimination over 2D point vectors,
# solved for "SHOVEL".
import sys
from fractions import Fraction


class Row:
    __slots__ = ("coefs", "rx", "ry")

    def __init__(self, coefs, rx, ry):
        self.coefs = coefs  # dict[int, Fraction]
        self.rx = rx        # Fraction
        self.ry = ry        # Fraction


def intify(s: str) -> int:
    """Match Haskell: foldr (\\c i -> (i << 8) + ord c) 0.
    foldr and foldl agree here — the recurrence is associative."""
    i = 0
    for c in s:
        i = (i << 8) + ord(c)
    return i


# ─────────────────────────────────────────────────────────────────────────────
# Line parser (FlatParse equivalent).
# ─────────────────────────────────────────────────────────────────────────────
class LineParser:
    __slots__ = ("s", "pos")

    def __init__(self, s: str):
        self.s = s
        self.pos = 0

    def at_end(self) -> bool:
        return self.pos >= len(self.s)

    def expect(self, tok: str) -> None:
        if not self.s.startswith(tok, self.pos):
            raise RuntimeError(
                f'expected "{tok}" at {self.pos} in "{self.s}"'
            )
        self.pos += len(tok)

    def try_consume(self, tok: str) -> bool:
        if self.s.startswith(tok, self.pos):
            self.pos += len(tok)
            return True
        return False

    def expect_end(self) -> None:
        if self.pos < len(self.s):
            raise RuntimeError(
                f'trailing: "{self.s[self.pos:]}" at {self.pos} in "{self.s}"'
            )

    def parse_decimal(self) -> int:
        start = self.pos
        while self.pos < len(self.s) and self.s[self.pos].isdigit():
            self.pos += 1
        if start == self.pos:
            raise RuntimeError(
                f'expected digits at {start} in "{self.s}"'
            )
        return int(self.s[start:self.pos])

    def parse_pos_neg(self) -> int:
        if self.at_end():
            raise RuntimeError("eof in parse_pos_neg")
        c = self.s[self.pos]
        self.pos += 1
        if c == "+":
            sign = 1
        elif c == "-":
            sign = -1
        else:
            raise RuntimeError(f"unrecognised sign: {c!r}")
        return sign * self.parse_decimal()

    def parse_point(self) -> int:
        start = self.pos
        while self.pos < len(self.s):
            c = self.s[self.pos]
            if c == " " or c == "\n":
                break
            self.pos += 1
        if start == self.pos:
            raise RuntimeError(
                f'expected point at {start} in "{self.s}"'
            )
        word = self.s[start:self.pos]
        if self.pos < len(self.s) and self.s[self.pos] in (" ", "\n"):
            self.pos += 1
        return intify(word)


# ─────────────────────────────────────────────────────────────────────────────
# parse_line — mirrors the FlatParse `switch`:
#   "<P> is at X,Y"          -> P = (X, Y)
#   "<P> is between A and B" -> P = (A + B) / 2
#   "<P> is X,Y from Q"      -> P = Q + (X, Y)
# ─────────────────────────────────────────────────────────────────────────────
def parse_line(line: str) -> Row:
    p = LineParser(line)
    point = p.parse_point()
    p.expect("is ")

    def add_to(m, k, v):
        m[k] = m.get(k, Fraction(0)) + v

    if p.try_consume("at "):
        x = p.parse_decimal()
        p.expect(",")
        y = p.parse_decimal()
        p.expect_end()
        return Row({point: Fraction(1)}, Fraction(x), Fraction(y))

    if p.try_consume("between "):
        p1 = p.parse_point()
        p.expect("and ")
        p2 = p.parse_point()
        p.expect_end()
        m = {}
        add_to(m, point, Fraction(2))
        add_to(m, p1, Fraction(-1))
        add_to(m, p2, Fraction(-1))
        m = {k: v for k, v in m.items() if v != 0}
        return Row(m, Fraction(0), Fraction(0))

    x = p.parse_pos_neg()
    p.expect(",")
    y = p.parse_pos_neg()
    p.expect(" from ")
    frm = p.parse_point()
    p.expect_end()
    m = {}
    add_to(m, point, Fraction(1))
    add_to(m, frm, Fraction(-1))
    m = {k: v for k, v in m.items() if v != 0}
    return Row(m, Fraction(x), Fraction(y))


# ─────────────────────────────────────────────────────────────────────────────
# reduce — insert one equation, eliminating against any existing pivot at the
# same key first. Mutates `system` in place.
# ─────────────────────────────────────────────────────────────────────────────
def reduce(system: dict, new_row: Row) -> dict:
    coefs = dict(new_row.coefs)
    rx, ry = new_row.rx, new_row.ry

    while True:
        if not coefs:
            if rx == 0 and ry == 0:
                return system
            raise RuntimeError(f"non-null rhs: ({rx}, {ry})")

        pos = min(coefs.keys())
        coef = coefs[pos]
        if coef == 0:
            del coefs[pos]
            continue

        existing = system.get(pos)
        if existing is None:
            normalized = {k: v / coef for k, v in coefs.items()}
            system[pos] = Row(normalized, rx / coef, ry / coef)
            return system

        next_coefs = dict(coefs)
        for k, v in existing.coefs.items():
            diff = next_coefs.get(k, Fraction(0)) - coef * v
            if diff == 0:
                next_coefs.pop(k, None)
            else:
                next_coefs[k] = diff
        coefs = next_coefs
        rx = rx - coef * existing.rx
        ry = ry - coef * existing.ry


# ─────────────────────────────────────────────────────────────────────────────
# solve_for — back-substitute `pos` through the reduced system.
# ─────────────────────────────────────────────────────────────────────────────
def solve_for(system: dict, pos: int):
    coefs = {pos: Fraction(1)}
    rx, ry = Fraction(0), Fraction(0)

    while True:
        if not coefs:
            return -rx, -ry
        p = min(coefs.keys())
        coef = coefs[p]
        row = system.get(p)
        if row is None:
            return None

        next_coefs = dict(coefs)
        for k, v in row.coefs.items():
            diff = next_coefs.get(k, Fraction(0)) - coef * v
            if diff == 0:
                next_coefs.pop(k, None)
            else:
                next_coefs[k] = diff
        coefs = next_coefs
        rx = rx - coef * row.rx
        ry = ry - coef * row.ry


# ─────────────────────────────────────────────────────────────────────────────
# Driver
# ─────────────────────────────────────────────────────────────────────────────
def parse_system(text: str) -> dict:
    system = {}
    for line in text.split("\n"):
        line = line.rstrip("\r")
        if not line:
            continue
        reduce(system, parse_line(line))
    return system


def get_result(path: str, dest: str):
    with open(path, "r", encoding="ascii") as fh:
        text = fh.read()
    system = parse_system(text)
    goal = intify(dest)

    result = solve_for(system, goal)
    if result is None:
        raise RuntimeError(f"couldn't solve system for: {dest}")
    x, y = result
    if x.denominator == 1 and y.denominator == 1:
        return int(x), int(y)
    raise RuntimeError(f"non integral solution: ({x}, {y})")


def main():
    path = sys.argv[1] if len(sys.argv) > 1 else "input.txt"
    x, y = get_result(path, "SHOVEL")
    print(f"{x}, {y}")


if __name__ == "__main__":
    main()