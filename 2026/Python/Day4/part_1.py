def find_shortest(bc: bytes) -> int:
    n = len(bc)
    v = 1
    p = 0
    while True:
        if p >= v:
            return v
        i = p
        c = 63
        advance = False
        while i < n:
            w = bc[i]
            if w == 63:
                i += v
                continue
            if c == 63 or c == w:
                c = w
                i += v
                continue
            advance = True
            break
        if advance:
            v += 1
            p = 0
        elif i >= n:
            p += 1

def main():
    data = open("input.txt", "rb").read()
    total = sum(find_shortest(line) for line in data.split(b"\n") if line)
    print(f"result = {total}")

if __name__ == "__main__":
    main()
