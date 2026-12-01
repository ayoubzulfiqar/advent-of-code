import sys

def main():
    data = open("input.txt", "rb").read()
    vec = bytearray(1 << 16)
    grid = []
    x = 0; y = 0
    for w in data:
        if w == 10:
            x = 0; y += 1
        elif w == 35:  # #
            coords = (x << 8) | y
            vec[coords] = 1
            grid.append(coords)
            x += 1
        elif w == 46:  # .
            x += 1
        else:
            pass
    # findSquares
    c = 0
    # replicate countSquares
    remaining = list(grid)
    while remaining:
        p = remaining[0]
        rest = remaining[1:]
        py = p & 255
        # countSquaresLine
        qs = list(rest)
        while qs:
            q = qs.pop(0)
            if (q & 255) != py:
                continue
            dx = (p - q) >> 8
            if dx > py:
                continue
            if vec[p - dx] == 1 and vec[q - dx] == 1:
                c += 1
        remaining = rest
    print(f"result = {c}")

if __name__ == "__main__":
    main()
