package main

import (
	"fmt"
	"os"
	"sort"
	"strings"
)

type coord struct {
	x int
	y int
}

var dirs = []coord{
	{1, 0},
	{-1, 0},
	{0, 1},
	{0, -1},
}

func solvePartOne(input string) int64 {
	return solve(input, solveBlock1)
}

func solve(input string, solveBlock func(string) int64) int64 {
	normalized := strings.TrimSpace(strings.ReplaceAll(input, "\r\n", "\n"))
	if normalized == "" {
		return 0
	}

	blocks := strings.Split(normalized, "\n\n")
	var res int64 = 1
	for _, block := range blocks {
		if strings.TrimSpace(block) == "" {
			continue
		}
		res *= solveBlock(block)
	}
	return res
}

func solveBlock1(input string) int64 {
	grid := parseGrid(input)
	areaDistances := areaDistances(grid)
	robots := findRobots(grid)

	var total int64
	count := len(robots)
	if len(areaDistances) < count {
		count = len(areaDistances)
	}
	for i := 0; i < count; i++ {
		total += areaDistances[i][robots[i]]
	}
	return total
}

func findRobots(grid map[coord]byte) []coord {
	return getAll(grid, '@')
}

func areaDistances(grid map[coord]byte) []map[coord]int64 {
	starts := getAll(grid, 'S')
	res := make([]map[coord]int64, len(starts))
	for i, pos := range starts {
		res[i] = bfsDist(grid, pos)
	}
	return res
}

// Finds all occurrences of ch in grid in horizontally ascending order (by x).
func getAll(grid map[coord]byte, ch byte) []coord {
	var matches []coord
	for k, v := range grid {
		if v == ch {
			matches = append(matches, k)
		}
	}
	sort.Slice(matches, func(i, j int) bool {
		return matches[i].x < matches[j].x
	})
	return matches
}

// Precomputes shortest distances from start to every accessible position in grid.
func bfsDist(grid map[coord]byte, start coord) map[coord]int64 {
	type queueItem struct {
		pos  coord
		dist int64
	}

	queue := []queueItem{{pos: start, dist: 0}}
	seen := make(map[coord]bool)
	res := make(map[coord]int64)

	for len(queue) > 0 {
		curr := queue[0]
		queue = queue[1:]

		if seen[curr.pos] {
			continue
		}
		seen[curr.pos] = true
		res[curr.pos] = curr.dist

		for _, dir := range dirs {
			next := coord{x: curr.pos.x + dir.x, y: curr.pos.y + dir.y}
			cell, ok := grid[next]
			if !ok {
				cell = '#'
			}
			if cell != '#' && !seen[next] {
				queue = append(queue, queueItem{pos: next, dist: curr.dist + 1})
			}
		}
	}
	return res
}

func parseGrid(input string) map[coord]byte {
	rawLines := strings.Split(input, "\n")
	var lines []string
	for _, line := range rawLines {
		if line != "" {
			lines = append(lines, line)
		}
	}

	crow := len(lines)
	ccol := 0
	if crow > 0 {
		ccol = len(lines[0])
	}

	res := make(map[coord]byte, crow*ccol)
	for irow := 0; irow < crow; irow++ {
		for icol := 0; icol < ccol; icol++ {
			res[coord{x: icol, y: irow}] = lines[irow][icol]
		}
	}
	return res
}

func main() {
	path := "input.txt"
	if len(os.Args) > 1 {
		path = os.Args[1]
	}
	data, err := os.ReadFile(path)
	if err != nil {
		fmt.Fprintf(os.Stderr, "error reading %s: %v\n", path, err)
		os.Exit(1)
	}
	fmt.Println(solvePartOne(string(data)))
}