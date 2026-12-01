package main

import (
	"fmt"
	"os"
)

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
	c := 0
	n := len(grid)
	for i := 0; i < n; i++ {
		p := grid[i]
		py := p & 255
		for j := i + 1; j < n; j++ {
			q := grid[j]
			if (q & 255) != py {
				continue
			}
			dx := (p - q) >> 8
			if dx > py {
				continue
			}
			if vec[p-dx] == 1 && vec[q-dx] == 1 {
				c++
			}
		}
	}
	fmt.Printf("result = %d\n", c)
}
