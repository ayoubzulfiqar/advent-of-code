def main():
    data = open("input.txt", "rb").read()
    col = {114: 0, 111: 1, 121: 2, 103: 3, 98: 4, 118: 5}
    p = 0
    l = 0
    for w in data:
        if w == 10:
            continue
        pp = col[w]
        if pp != 0 and (p == 0 or pp < p):
            p = pp
        l += 1
    res = 6 * l if p == 0 else 6 * (l - 1) + p
    print(f"result = {res}")

if __name__ == "__main__":
    main()
