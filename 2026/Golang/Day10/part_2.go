package main

import (
	"container/heap"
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

func solvePartTwo(input string) int64 {
	return solve(input, solveBlock2)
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

type astarNode struct {
	positions []coord
	dist      int64
	fScore    int64
}

type astarHeap []astarNode

func (h astarHeap) Len() int           { return len(h) }
func (h astarHeap) Less(i, j int) bool { return h[i].fScore < h[j].fScore }
func (h astarHeap) Swap(i, j int)      { h[i], h[j] = h[j], h[i] }

func (h *astarHeap) Push(x any) {
	*h = append(*h, x.(astarNode))
}

func (h *astarHeap) Pop() any {
	old := *h
	n := len(old)
	item := old[n-1]
	*h = old[:n-1]
	return item
}

func stateKey(positions []coord) string {
	var sb strings.Builder
	for _, r := range positions {
		fmt.Fprintf(&sb, "%d,%d;", r.x, r.y)
	}
	return sb.String()
}

func solveBlock2(input string) int64 {
	grid := parseGrid(input)
	robots := findRobots(grid)
	areaDistances := areaDistances(grid)

	heuristic := func(positions []coord) int64 {
		var best int64
		count := len(positions)
		if len(areaDistances) < count {
			count = len(areaDistances)
		}
		for i := 0; i < count; i++ {
			d := areaDistances[i][positions[i]]
			if d > best {
				best = d
			}
		}
		return best
	}

	openSet := &astarHeap{}
	heap.Init(openSet)
	seen := make(map[string]bool)

	startPositions := append([]coord(nil), robots...)
	heap.Push(openSet, astarNode{
		positions: startPositions,
		dist:      0,
		fScore:    heuristic(startPositions),
	})

	for openSet.Len() > 0 {
		curr := heap.Pop(openSet).(astarNode)
		k := stateKey(curr.positions)
		if seen[k] {
			continue
		}
		seen[k] = true

		allOnS := true
		for _, pos := range curr.positions {
			if grid[pos] != 'S' {
				allOnS = false
				break
			}
		}
		if allOnS {
			return curr.dist
		}

		for _, dir := range dirs {
			nextPositions := make([]coord, len(curr.positions))
			for i, pos := range curr.positions {
				candidate := coord{x: pos.x + dir.x, y: pos.y + dir.y}
				cell, ok := grid[candidate]
				if !ok {
					cell = '#'
				}
				if cell != '#' {
					nextPositions[i] = candidate
				} else {
					nextPositions[i] = pos
				}
			}

			if !seen[stateKey(nextPositions)] {
				nextDist := curr.dist + 1
				heap.Push(openSet, astarNode{
					positions: nextPositions,
					dist:      nextDist,
					fScore:    nextDist + heuristic(nextPositions),
				})
			}
		}
	}

	panic("no valid path found")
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
	fmt.Println(solvePartTwo(string(data)))
}