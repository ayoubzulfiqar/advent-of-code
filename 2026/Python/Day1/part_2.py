import sys

def main():
    with open("input.txt", "rb") as f:
        data = f.read()
    ids = [0] * 1000
    cur = 0
    for w in data:
        if w == 10:
            ids[cur] += 1
            cur = 0
        else:
            cur = cur * 10 + (w - 48)
    BIG = 1 << 62
    h = (0, BIG); m = (0, BIG); l = (0, BIG)
    for p in range(999, -1, -1):
        c = ids[p]
        if c == 0:
            continue
        if c > l[1]:
            continue
        if c > m[1]:
            l = (p, c)
        elif c > h[1]:
            l = m; m = (p, c)
        else:
            l = m; m = h; h = (p, c)
    print(f"result = {h[0] * m[0] * l[0]}")

if __name__ == "__main__":
    main()
