def main():
    data = open("input.txt", "rb").read()
    col = {114: 0, 111: 1, 121: 2, 103: 3, 98: 4, 118: 5}
    p = 0
    l = 0
    for w in data:
        if w == 10:
            continue
        pp = col[w]
        dp = pp - p + (6 if pp <= p else 0)
        p = pp
        l += dp
    print(f"result = {l}")

if __name__ == "__main__":
    main()
