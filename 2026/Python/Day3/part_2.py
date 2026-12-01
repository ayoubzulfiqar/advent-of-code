def main():
    data = open("input.txt", "rb").read()
    vec = bytearray(1 << 16)
    grid = []
    x = 0; y = 0
    for w in data:
        if w == 10:
            x = 0; y += 1
        elif w == 35:
            coords = (x << 8) | y
            vec[coords] = 1
            grid.append(coords)
            x += 1
        elif w == 46:
            x += 1
    def find_more(ps):
        total = 0
        if not ps:
            return 0
        x0 = ps[0] >> 8
        y0 = ps[0] & 255
        rest = ps[1:]
        for p_ in rest:
            x1 = p_ >> 8
            y1 = p_ & 255
            dx = x0 - x1
            dy = y0 - y1
            diff = (dy - dx) // 2
            if x1 >= x0:
                continue
            x2 = x1 - diff
            y2 = y0 - diff
            x3 = x0 + diff
            y3 = y1 + diff
            if x2 < 0:
                continue
            p2 = (x2 << 8) | y2
            p3 = (x3 << 8) | y3
            if vec[p2] == 0:
                continue
            if vec[p3] == 1:
                total += 1
        total += find_more(rest)
        return total
    grid.reverse()
    evens = [p for p in grid if ((p >> 8) - (p & 255)) % 2 == 0]
    odds = [p for p in grid if ((p >> 8) - (p & 255)) % 2 != 0]
    res = find_more(evens) + find_more(odds)
    print(f"result = {res}")

if __name__ == "__main__":
    main()
