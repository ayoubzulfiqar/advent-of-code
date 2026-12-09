
package main

import (
    "fmt"
    "math/bits"
    "os"
    "strings"
)

func charIdx(c byte) int {
    switch c {
    case '.': return 0
    case '|': return 1
    case '-': return 2
    case 'F': return 3
    case '7': return 4
    case 'L': return 5
    case 'J': return 6
    case '#': return 7
    default:  return 7
    }
}

const (
    mPU = 0x1B; mPD = 0x63; mPL = 0xD3; mPR = 0xAB
    mDU = 0xE5; mDD = 0x9D; mDL = 0x2D; mDR = 0x55
    mFU = 0xE5; mFD = 0x63; mFL = 0xD3; mFR = 0x55
    mSU = 0xE5; mSD = 0x63; mSL = 0x2D; mSR = 0xAB
    mLU = 0x1B; mLD = 0x9D; mLL = 0xD3; mLR = 0x55
    mJU = 0x1B; mJD = 0x9D; mJL = 0x2D; mJR = 0xAB
)

var shapeChars = [6]byte{'|', '-', 'F', '7', 'L', 'J'}

var optionTable [4096]byte

func init() {
    for up := 0; up < 8; up++ {
        for down := 0; down < 8; down++ {
            for left := 0; left < 8; left++ {
                for right := 0; right < 8; right++ {
                    idx := (up << 9) | (down << 6) | (left << 3) | right
                    var mask byte
                    if (mPU>>up)&1 == 1 && (mPD>>down)&1 == 1 && (mPL>>left)&1 == 1 && (mPR>>right)&1 == 1 { mask |= 1 }
                    if (mDU>>up)&1 == 1 && (mDD>>down)&1 == 1 && (mDL>>left)&1 == 1 && (mDR>>right)&1 == 1 { mask |= 2 }
                    if (mFU>>up)&1 == 1 && (mFD>>down)&1 == 1 && (mFL>>left)&1 == 1 && (mFR>>right)&1 == 1 { mask |= 4 }
                    if (mSU>>up)&1 == 1 && (mSD>>down)&1 == 1 && (mSL>>left)&1 == 1 && (mSR>>right)&1 == 1 { mask |= 8 }
                    if (mLU>>up)&1 == 1 && (mLD>>down)&1 == 1 && (mLL>>left)&1 == 1 && (mLR>>right)&1 == 1 { mask |= 16 }
                    if (mJU>>up)&1 == 1 && (mJD>>down)&1 == 1 && (mJL>>left)&1 == 1 && (mJR>>right)&1 == 1 { mask |= 32 }
                    optionTable[idx] = mask
                }
            }
        }
    }
}

func getOptionsMask(grid [][]byte, x, y, height, width int) byte {
    up, down, left, right := 7, 7, 7, 7
    if y > 0        { up    = charIdx(grid[y-1][x]) }
    if y < height-1 { down  = charIdx(grid[y+1][x]) }
    if x > 0        { left  = charIdx(grid[y][x-1]) }
    if x < width-1  { right = charIdx(grid[y][x+1]) }
    return optionTable[(up<<9)|(down<<6)|(left<<3)|right]
}

func nextLocation(grid [][]byte, x, y, px, py int) (int, int) {
    nx, ny := 0, 0
    switch grid[y][x] {
    case '|':
        if py == y-1      { ny = y + 1; nx = x }
        else if py == y+1 { ny = y - 1; nx = x }
    case '-':
        if px == x-1      { ny = y; nx = x + 1 }
        else if px == x+1 { ny = y; nx = x - 1 }
    case 'F':
        if py == y+1 { ny = y; nx = x + 1 }
        else if py == y { ny = y + 1; nx = x }
    case '7':
        if py == y+1 { ny = y; nx = x - 1 }
        else if py == y { ny = y + 1; nx = x }
    case 'L':
        if py == y-1 { ny = y; nx = x + 1 }
        else if py == y { ny = y - 1; nx = x }
    case 'J':
        if py == y-1 { ny = y; nx = x - 1 }
        else if py == y { ny = y - 1; nx = x }
    }
    return nx, ny
}

func checkComplete(grid [][]byte) bool {
    count := 0
    height := len(grid)
    width := len(grid[0])
    for y := 0; y < height; y++ {
        for x := 0; x < width; x++ {
            c := grid[y][x]
            if c == '.' { return false }
            if c == '#' { continue }
            count++
        }
    }
    x, y, px, py := 0, 0, 0, 1
    verifyCount := 0
    limit := count*2 + 10
    for {
        nx, ny := nextLocation(grid, x, y, px, py)
        if nx < 0 || nx >= width || ny < 0 || ny >= height { return false }
        px, py = x, y
        x, y = nx, ny
        verifyCount++
        if x == 0 && y == 0 { break }
        if verifyCount > limit { return false }
    }
    return count == verifyCount
}

func createsLoop(grid [][]byte, startx, starty int) bool {
    height := len(grid)
    width := len(grid[0])
    x, y := startx, starty
    var px, py int
    switch grid[y][x] {
    case '|': px, py = x, y+1
    case '-': px, py = x+1, y
    case 'F': px, py = x+1, y
    case '7': px, py = x, y+1
    case 'L': px, py = x, y-1
    case 'J': px, py = x, y-1
    default: return false
    }
    limit := height * width * 2
    steps := 0
    for {
        nx, ny := nextLocation(grid, x, y, px, py)
        if nx < 0 || nx >= width || ny < 0 || ny >= height { return false }
        if nx == startx && ny == starty { return !checkComplete(grid) }
        if grid[ny][nx] == '.' { return false }
        px, py = x, y
        x, y = nx, ny
        steps++
        if steps > limit { return false }
    }
}

func updateGrid(grid [][]byte) (bool, bool) {
    updated := false
    height := len(grid)
    width := len(grid[0])
    for y := 0; y < height; y++ {
        for x := 0; x < width; x++ {
            if grid[y][x] != '.' { continue }
            mask := getOptionsMask(grid, x, y, height, width)
            if mask == 0 { return updated, false }
            if bits.OnesCount8(mask) == 1 {
                grid[y][x] = shapeChars[bits.TrailingZeros8(mask)]
                updated = true
                if (x != 0 || y != 0) && createsLoop(grid, x, y) {
                    return updated, false
                }
            }
        }
    }
    return updated, true
}

func calculateMs(grid [][]byte) int {
    total := 0
    for y := 0; y < len(grid); y++ {
        for x := 0; x < len(grid[y]); x++ {
            var v int
            switch grid[y][x] {
            case '|': v = 2
            case '-': v = 3
            case 'F': v = 5
            case '7': v = 7
            case 'L': v = 11
            case 'J': v = 13
            default:  continue
            }
            total += v * ((y + 1) + x*1000)
        }
    }
    return total
}

func createGrid(input []string) [][]byte {
    height := len(input)
    width := len(input[0])
    out := make([][]byte, height)
    for i := 0; i < height; i++ {
        out[i] = make([]byte, width)
        copy(out[i], input[i])
    }
    return out
}

func copyGrid(grid [][]byte) [][]byte {
    out := make([][]byte, len(grid))
    for i := range grid {
        out[i] = make([]byte, len(grid[i]))
        copy(out[i], grid[i])
    }
    return out
}

func completeCircuit(grid [][]byte) int {
    updating := true
    for updating {
        var valid bool
        updating, valid = updateGrid(grid)
        if !valid { return 0 }
    }
    if checkComplete(grid) {
        return calculateMs(grid)
    }
    height := len(grid)
    width := len(grid[0])
    attempted := false
    for possibilities := 2; possibilities <= 6; possibilities++ {
        for y := 0; y < height; y++ {
            for x := 0; x < width; x++ {
                if grid[y][x] != '.' { continue }
                mask := getOptionsMask(grid, x, y, height, width)
                if mask == 0 { return 0 }
                if bits.OnesCount8(mask) != possibilities { continue }
                for i := 0; i < 6; i++ {
                    if mask&(1<<uint(i)) == 0 { continue }
                    attempted = true
                    newGrid := copyGrid(grid)
                    newGrid[y][x] = shapeChars[i]
                    if r := completeCircuit(newGrid); r != 0 {
                        return r
                    }
                }
                if attempted { return 0 }
            }
        }
    }
    return 0
}

func main() {
    data, err := os.ReadFile("input.txt")
    if err != nil {
        fmt.Fprintln(os.Stderr, "could not read input.txt:", err)
        os.Exit(1)
    }
    input := strings.ReplaceAll(string(data), "\r", "")
    raw := strings.Split(strings.TrimRight(input, "\n"), "\n")
    var lines []string
    for _, l := range raw {
        if l != "" { lines = append(lines, l) }
    }
    if len(lines) == 0 {
        fmt.Fprintln(os.Stderr, "empty input")
        os.Exit(1)
    }
    grid := createGrid(lines)
    // Match Odin's main: pre-propagate, then completeCircuit.
    working := true
    for working {
        working, _ = updateGrid(grid)
    }
    fmt.Println(completeCircuit(grid))
}