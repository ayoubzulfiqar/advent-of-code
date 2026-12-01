package main

import (
	"fmt"
	"os"
)

func divFloor(a, b int) int {
	q := a / b
	if a%b != 0 && ((a < 0) != (b < 0)) {
		q--
	}
	return q
}

func main() {
	data, _ := os.ReadFile("input.txt")
	vec := make([]byte, 1<<16)
	grid := []int{}
	x, y := 0, 0
	for _, w := range data {
		if w == '\n' {
			x = 0; y++
		} else if w == '#' {
			coords := (x << 8) | y
			vec[coords] = 1
			grid = append(grid, coords)
			x++
		} else if w == '.' {
			x++
		}
	}
	// Haskell grid is built in reverse encounter order
	for i, j := 0, len(grid)-1; i < j; i, j = i+1, j-1 {
		grid[i], grid[j] = grid[j], grid[i]
	}
	total := 0
	n := len(grid)
	for gi := 0; gi < n; gi++ {
		p0 := grid[gi]
		x0 := p0 >> 8
		y0 := p0 & 255
		parity0 := (x0 - y0) & 1
		for gj := gi + 1; gj < n; gj++ {
			p_ := grid[gj]
			x1 := p_ >> 8
			y1 := p_ & 255
			if ((x1 - y1) & 1) != parity0 {
				continue
			}
			dx := x0 - x1
			dy := y0 - y1
			diff := divFloor(dy-dx, 2)
			if x1 >= x0 {
				continue
			}
			x2 := x1 - diff
			y2 := y0 - diff
			x3 := x0 + diff
			y3 := y1 + diff
			if x2 < 0 || y2 < 0 || x3 < 0 || y3 < 0 || x2 > 255 || y2 > 255 || x3 > 255 || y3 > 255 {
				continue
			}
			p2 := (x2 << 8) | y2
			p3 := (x3 << 8) | y3
			if vec[p2] == 0 {
				continue
			}
			if vec[p3] == 1 {
				total++
			}
		}
	}
	fmt.Printf("result = %d\n", total)
}
