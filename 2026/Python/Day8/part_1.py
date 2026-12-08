#!/usr/bin/env python3
import math
import sys


# calcRound l n = floor(x) + 1
#   where c = n - l,  x = (-1 + sqrt(8c + 1)) / 2
def calc_round(l: int, n: int) -> int:
    c = float(n - l)
    x = (-1 + math.sqrt(8 * c + 1)) / 2
    return math.floor(x) + 1


def do_reverse(lst, reversed: bool):
    return lst[::-1] if reversed else lst


def recurse_find(l: int, start: int, end: int, reversed: bool):
    #   recurseFind l start end reversed
    #     | start < l && end < l  = doReverse [start .. end]
    #     | start < l && reversed = recurseFind l l end reversed ++ doReverse [start .. l-1]
    #     | start < l             = doReverse [start .. l-1] ++ recurseFind l l end reversed
    #     | ns == ne              = recurseFind l newStart newEnd (not reversed)
    #     | reversed              = recurseFind l oe end reversed ++ recurseFind l start (oe-1) reversed
    #     | otherwise             = recurseFind l start (oe-1) reversed ++ recurseFind l oe end reversed
    if start < l and end < l:
        return do_reverse(list(range(start, end + 1)), reversed)
    if start < l and reversed:
        return (recurse_find(l, l, end, reversed)
                + do_reverse(list(range(start, l)), reversed))
    if start < l:
        return (do_reverse(list(range(start, l)), reversed)
                + recurse_find(l, l, end, reversed))

    ns = calc_round(l, start)
    ne = calc_round(l, end)
    if ns == ne:
        os = l + ns * (ns - 1) // 2
        js = start - os
        je = end - os
        new_start = 2 * ns - 2 - je
        new_end = 2 * ns - 2 - js  # == ne - 1 - js + ns - 1 when ns == ne
        return recurse_find(l, new_start, new_end, not reversed)

    oe = l + ne * (ne - 1) // 2
    if reversed:
        return (recurse_find(l, oe, end, reversed)
                + recurse_find(l, start, oe - 1, reversed))
    return (recurse_find(l, start, oe - 1, reversed)
            + recurse_find(l, oe, end, reversed))


def _expect(input_bytes: bytes, pos: int, prefix: bytes) -> int:
    if not input_bytes.startswith(prefix, pos):
        raise RuntimeError(f"expected {prefix!r} at {pos}")
    return pos + len(prefix)


def parse_seed(input_bytes: bytes):
    """Parse:
        Seed: <non-newline>\\n
        Password start: <digits>\\n
        Password length: <digits>  (trailing '\\n' or EOF)

    Accepts EOF after the final number — many inputs (including this one) have
    no trailing newline. The Haskell original asserts `char '\\n'` unconditionally
    and would crash on such input.
    """
    pos = 0

    # ── Seed line ──────────────────────────────────────────────────────────
    pos = _expect(input_bytes, pos, b"Seed: ")
    seed_start = pos
    while pos < len(input_bytes) and input_bytes[pos] != 0x0A:
        pos += 1
    if pos >= len(input_bytes):
        raise RuntimeError(f"expected newline after seed at {pos}")
    seed = input_bytes[seed_start:pos]
    pos += 1  # consume '\n'

    # ── Password start line ────────────────────────────────────────────────
    pos = _expect(input_bytes, pos, b"Password start: ")
    digits_start = pos
    while pos < len(input_bytes) and 0x30 <= input_bytes[pos] <= 0x39:
        pos += 1
    if pos == digits_start:
        raise RuntimeError(f"expected digits for password start at {digits_start}")
    start = int(input_bytes[digits_start:pos])

    if pos >= len(input_bytes) or input_bytes[pos] != 0x0A:
        raise RuntimeError(f"expected newline after start at {pos}")
    pos += 1

    # ── Password length line ───────────────────────────────────────────────
    pos = _expect(input_bytes, pos, b"Password length: ")
    digits_start = pos
    while pos < len(input_bytes) and 0x30 <= input_bytes[pos] <= 0x39:
        pos += 1
    if pos == digits_start:
        raise RuntimeError(f"expected digits for password length at {digits_start}")
    length = int(input_bytes[digits_start:pos])

    # Accept '\n' or EOF (reject stray trailing characters).
    if pos < len(input_bytes) and input_bytes[pos] != 0x0A:
        raise RuntimeError(f"expected newline or EOF after length at {pos}")

    return seed, start, length


def find_hard_pass(offset: int, input_bytes: bytes) -> str:
    seed, start, length = parse_seed(input_bytes)
    start += offset
    l = len(seed)
    char_map = recurse_find(l, start - 1, start + length - 2, False)
    return "".join(chr(seed[i]) for i in char_map)


def main():
    path = sys.argv[1] if len(sys.argv) > 1 else "input.txt"
    with open(path, "rb") as fh:
        data = fh.read()
    print(find_hard_pass(0, data))


if __name__ == "__main__":
    main()