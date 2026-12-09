import sys

# Increase recursion depth slightly to safely handle deep backtracking if the grid is large
sys.setrecursionlimit(2000)

def char_idx(c: str) -> int:
    return {'.': 0, '|': 1, '-': 2, 'F': 3, '7': 4, 'L': 5, 'J': 6}.get(c, 7)

# Per-trace allowed-neighbor bitmasks
mPU, mPD, mPL, mPR = 0x1B, 0x63, 0xD3, 0xAB
mDU, mDD, mDL, mDR = 0xE5, 0x9D, 0x2D, 0x55
mFU, mFD, mFL, mFR = 0xE5, 0x63, 0xD3, 0x55
mSU, mSD, mSL, mSR = 0xE5, 0x63, 0x2D, 0xAB
mLU, mLD, mLL, mLR = 0x1B, 0x9D, 0xD3, 0x55
mJU, mJD, mJL, mJR = 0x1B, 0x9D, 0x2D, 0xAB

shape_chars = ['|', '-', 'F', '7', 'L', 'J']

# Precompute option_table
option_table = [0] * 4096
for up in range(8):
    for down in range(8):
        for left in range(8):
            for right in range(8):
                idx = (up << 9) | (down << 6) | (left << 3) | right
                mask = 0
                if ((mPU >> up) & 1) and ((mPD >> down) & 1) and ((mPL >> left) & 1) and ((mPR >> right) & 1): mask |= 1
                if ((mDU >> up) & 1) and ((mDD >> down) & 1) and ((mDL >> left) & 1) and ((mDR >> right) & 1): mask |= 2
                if ((mFU >> up) & 1) and ((mFD >> down) & 1) and ((mFL >> left) & 1) and ((mFR >> right) & 1): mask |= 4
                if ((mSU >> up) & 1) and ((mSD >> down) & 1) and ((mSL >> left) & 1) and ((mSR >> right) & 1): mask |= 8
                if ((mLU >> up) & 1) and ((mLD >> down) & 1) and ((mLL >> left) & 1) and ((mLR >> right) & 1): mask |= 16
                if ((mJU >> up) & 1) and ((mJD >> down) & 1) and ((mJL >> left) & 1) and ((mJR >> right) & 1): mask |= 32
                option_table[idx] = mask

def get_options_mask(grid: list, x: int, y: int, height: int, width: int) -> int:
    up = down = left = right = 7
    if y > 0: up = char_idx(grid[y-1][x])
    if y < height - 1: down = char_idx(grid[y+1][x])
    if x > 0: left = char_idx(grid[y][x-1])
    if x < width - 1: right = char_idx(grid[y][x+1])
    return option_table[(up << 9) | (down << 6) | (left << 3) | right]

def next_location(grid: list, x: int, y: int, px: int, py: int) -> tuple:
    c = grid[y][x]
    if c == '|':
        if py == y - 1: return x, y + 1
        if py == y + 1: return x, y - 1
    elif c == '-':
        if px == x - 1: return x + 1, y
        if px == x + 1: return x - 1, y
    elif c == 'F':
        if py == y + 1: return x + 1, y
        if py == y: return x, y + 1
    elif c == '7':
        if py == y + 1: return x - 1, y
        if py == y: return x, y + 1
    elif c == 'L':
        if py == y - 1: return x + 1, y
        if py == y: return x, y - 1
    elif c == 'J':
        if py == y - 1: return x - 1, y
        if py == y: return x, y - 1
    return 0, 0

def check_complete(grid: list) -> bool:
    count = 0
    height = len(grid)
    width = len(grid[0])
    for y in range(height):
        for x in range(width):
            c = grid[y][x]
            if c == '.': return False
            if c == '#': continue
            count += 1
    
    x, y, px, py = 0, 0, 0, 1
    verify_count = 0
    limit = count * 2 + 10
    while True:
        nx, ny = next_location(grid, x, y, px, py)
        if nx < 0 or nx >= width or ny < 0 or ny >= height: return False
        px, py = x, y
        x, y = nx, ny
        verify_count += 1
        if x == 0 and y == 0: break
        if verify_count > limit: return False
    return count == verify_count

def creates_loop(grid: list, startx: int, starty: int) -> bool:
    height = len(grid)
    width = len(grid[0])
    x, y = startx, starty
    c = grid[y][x]
    if c == '|': px, py = x, y + 1
    elif c == '-': px, py = x + 1, y
    elif c == 'F': px, py = x + 1, y
    elif c == '7': px, py = x, y + 1
    elif c == 'L': px, py = x, y - 1
    elif c == 'J': px, py = x, y - 1
    else: return False
    
    limit = height * width * 2
    steps = 0
    while True:
        nx, ny = next_location(grid, x, y, px, py)
        if nx < 0 or nx >= width or ny < 0 or ny >= height: return False
        if nx == startx and ny == starty: return not check_complete(grid)
        if grid[ny][nx] == '.': return False
        px, py = x, y
        x, y = nx, ny
        steps += 1
        if steps > limit: return False

def update_grid(grid: list) -> tuple:
    updated = False
    height = len(grid)
    width = len(grid[0])
    for y in range(height):
        for x in range(width):
            if grid[y][x] != '.': continue
            mask = get_options_mask(grid, x, y, height, width)
            if mask == 0: return updated, False
            
            # Check if exactly one bit is set (equivalent to bits.OnesCount8(mask) == 1)
            if (mask & (mask - 1)) == 0:
                # Find trailing zeros (equivalent to bits.TrailingZeros8)
                tz = (mask & -mask).bit_length() - 1
                grid[y][x] = shape_chars[tz]
                updated = True
                if (x != 0 or y != 0) and creates_loop(grid, x, y):
                    return updated, False
    return updated, True

def calculate_ms(grid: list) -> int:
    total = 0
    for y in range(len(grid)):
        for x in range(len(grid[y])):
            c = grid[y][x]
            if c == '|': v = 2
            elif c == '-': v = 3
            elif c == 'F': v = 5
            elif c == '7': v = 7
            elif c == 'L': v = 11
            elif c == 'J': v = 13
            else: continue
            total += v * ((y + 1) + x * 1000)
    return total

def create_grid(lines: list) -> list:
    return [list(line) for line in lines]

def copy_grid(grid: list) -> list:
    return [row[:] for row in grid]

def complete_circuit(grid: list) -> int:
    updating = True
    while updating:
        updating, valid = update_grid(grid)
        if not valid: return 0
    
    if check_complete(grid):
        return calculate_ms(grid)
    
    height = len(grid)
    width = len(grid[0])
    
    for possibilities in range(2, 7):
        for y in range(height):
            for x in range(width):
                if grid[y][x] != '.': continue
                mask = get_options_mask(grid, x, y, height, width)
                if mask == 0: return 0
                
                # Count set bits (equivalent to bits.OnesCount8)
                if bin(mask).count('1') != possibilities: continue
                
                attempted = False
                for i in range(6):
                    if (mask & (1 << i)) == 0: continue
                    attempted = True
                    new_grid = copy_grid(grid)
                    new_grid[y][x] = shape_chars[i]
                    r = complete_circuit(new_grid)
                    if r != 0:
                        return r
                
                # Match Go's aggressive backtracking heuristic: 
                # if we attempted a branch for this cell and it failed, abandon entirely.
                if attempted: return 0
                
    return 0

def main():
    try:
        with open("input.txt", "r", encoding="utf-8") as f:
            data = f.read()
    except FileNotFoundError:
        print("could not read input.txt: [Errno 2] No such file or directory", file=sys.stderr)
        sys.exit(1)
    except Exception as e:
        print(f"could not read input.txt: {e}", file=sys.stderr)
        sys.exit(1)
    
    input_str = data.replace("\r", "")
    raw = input_str.rstrip("\n").split("\n")
    lines = [l for l in raw if l != ""]
    
    if not lines:
        print("empty input", file=sys.stderr)
        sys.exit(1)
        
    grid = create_grid(lines)
    
    working = True
    while working:
        working, _ = update_grid(grid)
        
    print(complete_circuit(grid))

if __name__ == "__main__":
    main()