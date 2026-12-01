import re

LIMIT = 10000

class Button:
    pass

def parse_button(s):
    s = s.strip()
    if s.startswith('*'):
        return ('mult', int(s[1:]))
    if s.startswith('/'):
        return ('div', int(s[1:]))
    if s == 'oct':
        return ('oct',)
    if s == 'bksp':
        return ('bksp',)
    if '->' in s:
        a, b = s.split('->')
        return ('sub', int(a), int(b))
    return ('app', int(s))

def apply_button(btn, y):
    kind = btn[0]
    if kind == 'app':
        return 10 * y + btn[1]
    if kind == 'mult':
        return btn[1] * y
    if kind == 'div':
        return y // btn[1]
    if kind == 'sub':
        x, repl = btn[1], btn[2]
        def sub(c):
            return repl if c == x else c
        if y < 10:
            return sub(y)
        if y < 100:
            q0, d0 = divmod(y, 10)
            return sub(d0) + 10 * sub(q0)
        if y < 1000:
            q0, d0 = divmod(y, 10)
            q1, d1 = divmod(q0, 10)
            return sub(d0) + 10 * sub(d1) + 100 * sub(q1)
        if y < 10000:
            q0, d0 = divmod(y, 10)
            q1, d1 = divmod(q0, 10)
            q2, d2 = divmod(q1, 10)
            return sub(d0) + 10 * sub(d1) + 100 * sub(d2) + 1000 * sub(q2)
        raise ValueError(y)
    if kind == 'oct':
        return sum(((y >> (3 * k)) & 7) * (10 ** k) for k in range(5))
    if kind == 'bksp':
        return y // 10

def parse_buttons(text):
    return [parse_button(m.group(1)) for m in re.finditer(r'\[([^\]]*)\]', text)]

def all_threes(buttons):
    nums = [0]
    for _ in range(3):
        nums = [apply_button(b, n) for b in buttons for n in nums]
    return nums

def all_numbers(buttons):
    seen = bytearray(LIMIT)
    to_see = [0] * LIMIT
    seen[0] = 1
    pos = 1
    tot = 0
    while pos != 0:
        pos -= 1
        x = to_see[pos]
        for b in buttons:
            y = apply_button(b, x)
            if y >= LIMIT:
                continue
            if seen[y]:
                continue
            seen[y] = 1
            to_see[pos] = y
            pos += 1
        tot += x
    return tot

def main():
    text = open("input.txt").read()
    buttons = parse_buttons(text)
    res = sum(set(all_threes(buttons)))
    print(f"result = {res}")

if __name__ == "__main__":
    main()
