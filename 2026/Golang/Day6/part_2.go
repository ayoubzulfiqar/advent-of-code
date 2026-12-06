package main

import (
	"fmt"
	"os"
	"sort"
)

const gridSize = 2027

type GridState struct {
	from, to, area int
	toFrom         bool
}

func gridReader(grid []map[int]struct{}, gs GridState, w byte) GridState {
	f, t, a, toFrom := gs.from, gs.to, gs.area, gs.toFrom

	area2 := a
	if f > area2 {
		area2 = f
	}
	if t > area2 {
		area2 = t
	}

	switch {
	case w == 10:
		grid[f][t] = struct{}{}
		grid[t][f] = struct{}{}
		return GridState{0, 0, area2, true}
	case w == 44:
		grid[f][t] = struct{}{}
		grid[t][f] = struct{}{}
		return GridState{f, 0, area2, toFrom}
	case w == 45:
		return GridState{f, 0, a, false}
	case w >= 48 && w <= 57:
		if toFrom {
			return GridState{10*f + int(w) - 48, 0, a, true}
		}
		return GridState{f, 10*t + int(w) - 48, a, false}
	}
	panic(fmt.Sprintf("character: %d not recognised", w))
}

type corner struct {
	p         int
	neighbors []int
}

func findCorner(area int, grid []map[int]struct{}) []corner {
	cs := make([]corner, 0, 4)
	for p := 1; p <= area; p++ {
		if len(cs) == 4 {
			return cs
		}
		s := grid[p]
		if len(s) == 2 {
			nbrs := make([]int, 0, 2)
			for n := range s {
				nbrs = append(nbrs, n)
			}
			sort.Ints(nbrs)
			cs = append(cs, corner{p, nbrs})
		}
	}
	panic(fmt.Sprintf("no corner found (only %d)", len(cs)))
}

func buildDoubleGrid(area int, grid []map[int]struct{}, toFirst, toSecond []int) {
	corners := findCorner(area, grid)

	fromFirst := make([][]int, area+1)
	seenFirst := make([]int, area+1)
	fromSecond := make([][]int, area+1)
	seenSecond := make([]int, area+1)
	for i := range fromFirst {
		fromFirst[i] = []int{}
		fromSecond[i] = []int{}
	}

	ca, na := corners[0].p, corners[0].neighbors
	cb, nb := corners[1].p, corners[1].neighbors
	cc, nc := corners[2].p, corners[2].neighbors

	seenFirst[ca] = 1
	for _, p := range na {
		seenFirst[p] = 1
		toFirst[p] = 1
	}
	fromFirst[0] = []int{ca}
	fromFirst[1] = append([]int{}, na...)
	toFirst[ca] = 0

	pass := func(from [][]int, to, seen []int, startPos int) {
		pos := startPos
		for {
			toSee := from[pos]
			if len(toSee) == 0 {
				return
			}
			pn := map[int]struct{}{}
			for _, x := range toSee {
				for n2 := range grid[x] {
					pn[n2] = struct{}{}
				}
			}
			nexts := make([]int, 0, len(pn))
			for n2 := range pn {
				if seen[n2] == 0 {
					nexts = append(nexts, n2)
				}
			}
			sort.Ints(nexts)
			for _, n2 := range nexts {
				seen[n2] = 1
				to[n2] = pos + 1
			}
			from[pos+1] = nexts
			pos++
		}
	}

	pass(fromFirst, toFirst, seenFirst, 1)

	pb := toFirst[cb]
	pc := toFirst[cc]
	c, n := cb, nb
	if pb > pc {
		c, n = cc, nc
	}

	seenSecond[c] = 1
	for _, p := range n {
		seenSecond[p] = 1
		toSecond[p] = 1
	}
	fromSecond[0] = []int{c}
	fromSecond[1] = append([]int{}, n...)
	toSecond[c] = 0
	pass(fromSecond, toSecond, seenSecond, 1)
}

func findCoords(isTest bool, area int, grid []map[int]struct{}) (int, int) {
	toFirst := make([]int, area+1)
	toSecond := make([]int, area+1)
	buildDoubleGrid(area, grid, toFirst, toSecond)

	pa1, pa2 := toFirst[1], toFirst[2]
	pb1, pb2 := toSecond[1], toSecond[2]

	x1, y1, x2, y2 := 47, 30, 29, 59
	goal := 2026
	if isTest {
		x1, y1, x2, y2, goal = 11, 20, 10, 22, 7
	}

	type pair struct{ x, y int }
	ss := []pair{{1, 1}, {1, -1}, {-1, 1}, {-1, -1}}
	dx, dy := x2-x1, y2-y1

	pickSigns := func(target int) pair {
		var matches []pair
		for _, s := range ss {
			if s.x*dx+s.y*dy == target {
				matches = append(matches, s)
			}
		}
		if len(matches) != 1 {
			panic("signs not found")
		}
		return matches[0]
	}

	sa := pickSigns(pa2 - pa1)
	sb := pickSigns(pb2 - pb1)
	sax, say := sa.x, sa.y
	sbx, sby := sb.x, sb.y

	da := sax*x1 + say*y1 - pa1
	db := sbx*x1 + sby*y1 - pb1

	if !((sbx == -sax && sby == say) || (sbx == sax && sby == -say)) {
		panic("the pairs don't match")
	}

	dag := toFirst[goal]
	dbg := toSecond[goal]

	// Go's >> on signed int is arithmetic => == Haskell's `div 2` for any sign.
	var x, y int
	if sax == sbx {
		x = (sax * (da + db + dag + dbg)) >> 1
		y = (say * (dag - dbg + da - db)) >> 1
	} else {
		x = (sax * (dag - dbg + da - db)) >> 1
		y = (say * (da + db + dag + dbg)) >> 1
	}
	return x, y
}

func main() {
	path := "input.txt"
	if len(os.Args) > 1 {
		path = os.Args[1]
	}
	data, err := os.ReadFile(path)
	if err != nil {
		panic(err)
	}
	grid := make([]map[int]struct{}, gridSize)
	for i := range grid {
		grid[i] = map[int]struct{}{}
	}
	gs := GridState{0, 0, 0, true}
	for _, w := range data {
		gs = gridReader(grid, gs, w)
	}
	x, y := findCoords(false, gs.area, grid)
	fmt.Printf("%d, %d\n", x, y)
}