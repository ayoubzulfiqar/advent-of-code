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
	case w == 10: // '\n'
		grid[f][t] = struct{}{}
		grid[t][f] = struct{}{}
		return GridState{0, 0, area2, true}
	case w == 44: // ','
		grid[f][t] = struct{}{}
		grid[t][f] = struct{}{}
		return GridState{f, 0, area2, toFrom}
	case w == 45: // '-'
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
			sort.Ints(nbrs) // IntSet.toList is sorted
			cs = append(cs, corner{p, nbrs})
		}
	}
	panic(fmt.Sprintf("no corner found (only %d)", len(cs)))
}

func findMiddle(area int, grid []map[int]struct{}) int {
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
	}
	fromFirst[0] = []int{ca}
	fromFirst[1] = append([]int{}, na...)

	firstPass := func(startPos int) ([]int, int, int, []int) {
		pos := startPos
		for {
			toSee := fromFirst[pos]
			if len(toSee) == 0 {
				panic(fmt.Sprintf("firstPass: empty frontier at %d", pos))
			}
			containsCB, containsCC := false, false
			for _, x := range toSee {
				if x == cb {
					containsCB = true
				}
				if x == cc {
					containsCC = true
				}
			}
			if containsCB {
				return toSee, pos, cb, nb
			}
			if containsCC {
				return toSee, pos, cc, nc
			}
			pn := map[int]struct{}{}
			for _, x := range toSee {
				for n2 := range grid[x] {
					pn[n2] = struct{}{}
				}
			}
			nexts := make([]int, 0, len(pn))
			for n2 := range pn {
				if seenFirst[n2] == 0 {
					nexts = append(nexts, n2)
				}
			}
			sort.Ints(nexts)
			for _, n2 := range nexts {
				seenFirst[n2] = 1
			}
			fromFirst[pos+1] = nexts
			pos++
		}
	}

	secondPass := func(startPos, goal int) []int {
		pos := startPos
		for {
			toSee := fromSecond[pos]
			if pos == goal {
				return toSee
			}
			if len(toSee) == 0 {
				panic(fmt.Sprintf("secondPass: empty frontier at %d, goal=%d", pos, goal))
			}
			pn := map[int]struct{}{}
			for _, x := range toSee {
				for n2 := range grid[x] {
					pn[n2] = struct{}{}
				}
			}
			nexts := make([]int, 0, len(pn))
			for n2 := range pn {
				if seenSecond[n2] == 0 {
					nexts = append(nexts, n2)
				}
			}
			sort.Ints(nexts)
			for _, n2 := range nexts {
				seenSecond[n2] = 1
			}
			fromSecond[pos+1] = nexts
			pos++
		}
	}

	firstDiag, pos, c, n := firstPass(1)
	fromSecond[0] = []int{c}
	seenSecond[c] = 1
	for _, p := range n {
		seenSecond[p] = 1
	}
	fromSecond[1] = append([]int{}, n...)
	secondDiag := secondPass(1, pos)

	seen2 := make(map[int]struct{}, len(secondDiag))
	for _, x := range secondDiag {
		seen2[x] = struct{}{}
	}
	inter := make([]int, 0, 1)
	for _, x := range firstDiag {
		if _, ok := seen2[x]; ok {
			inter = append(inter, x)
		}
	}
	if len(inter) == 1 {
		return inter[0]
	}
	panic(fmt.Sprintf("%v doesn't have exactly one member", inter))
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
	fmt.Println(findMiddle(gs.area, grid))
}