package main

import (
	"fmt"
	"math"
	"math/big"
	"os"
	"sort"
	"strings"
	"time"
)

type Part2Instruction struct {
	add  bool
	x    *big.Int
	cond string
	y    *big.Int
}

type Part2Range struct {
	lo *big.Int
	hi *big.Int
}

func part2Timer(name string, fn func() *big.Int) *big.Int {
	start := time.Now()
	result := fn()
	elapsed := time.Since(start)

	fmt.Printf("[%s] Result: %s\n", name, result.String())

	duration := elapsed.Seconds()

	units := []struct {
		name       string
		threshold  float64
		multiplier float64
	}{
		{"ns", 1e-6, 1e9},
		{"us", 1e-3, 1e6},
		{"ms", 1.0, 1e3},
		{"s", math.Inf(1), 1.0},
	}

	for _, u := range units {
		if duration < u.threshold {
			fmt.Printf("[%s] Time: %.4f %s\n", name, duration*u.multiplier, u.name)
			break
		}
	}

	return result
}

func part2ReadInput() []Part2Instruction {
	content, err := os.ReadFile("input.txt")
	if err != nil {
		panic(err)
	}

	program := []Part2Instruction{}

	for _, rawLine := range strings.Split(strings.TrimSpace(string(content)), "\n") {
		line := strings.TrimSpace(rawLine)
		if line == "" {
			continue
		}

		parts := strings.Fields(line)

		add := parts[2] == "acc"

		xStr := parts[2]
		if add {
			xStr = parts[4]
		}

		x, ok := new(big.Int).SetString(xStr, 10)
		if !ok {
			panic(fmt.Sprintf("invalid integer: %s", xStr))
		}

		cond := ""
		y := big.NewInt(0)

		if len(parts) > 5 {
			cond = parts[7]

			y, ok = new(big.Int).SetString(parts[8], 10)
			if !ok {
				panic(fmt.Sprintf("invalid integer: %s", parts[8]))
			}
		}

		program = append(program, Part2Instruction{
			add:  add,
			x:    x,
			cond: cond,
			y:    y,
		})
	}

	return program
}

func part2CloneBig(x *big.Int) *big.Int {
	return new(big.Int).Set(x)
}

func part2MaxBig(a, b *big.Int) *big.Int {
	if a.Cmp(b) >= 0 {
		return part2CloneBig(a)
	}
	return part2CloneBig(b)
}

func part2MinBig(a, b *big.Int) *big.Int {
	if a.Cmp(b) <= 0 {
		return part2CloneBig(a)
	}
	return part2CloneBig(b)
}

func part2MergeRanges(ranges []Part2Range) []Part2Range {
	sorted := make([]Part2Range, len(ranges))
	copy(sorted, ranges)

	sort.Slice(sorted, func(i, j int) bool {
		cmp := sorted[i].lo.Cmp(sorted[j].lo)
		if cmp != 0 {
			return cmp < 0
		}
		return sorted[i].hi.Cmp(sorted[j].hi) < 0
	})

	merged := []Part2Range{}
	one := big.NewInt(1)

	for _, r := range sorted {
		if len(merged) > 0 {
			last := merged[len(merged)-1]
			limit := new(big.Int).Add(last.hi, one)

			if r.lo.Cmp(limit) <= 0 {
				if r.hi.Cmp(last.hi) > 0 {
					merged[len(merged)-1].hi = part2CloneBig(r.hi)
				}
				continue
			}
		}

		merged = append(merged, Part2Range{
			lo: part2CloneBig(r.lo),
			hi: part2CloneBig(r.hi),
		})
	}

	return merged
}

func part2Solve(data []Part2Instruction) *big.Int {
	bound := new(big.Int).Exp(big.NewInt(10), big.NewInt(30), nil)
	one := big.NewInt(1)

	ranges := []Part2Range{
		{
			lo: big.NewInt(2026),
			hi: big.NewInt(2026),
		},
	}

	for i := len(data) - 1; i >= 0; i-- {
		ins := data[i]

		loC := new(big.Int).Neg(bound)
		hiC := part2CloneBig(bound)

		if ins.cond == "<" {
			hiC = new(big.Int).Sub(ins.y, one)
		} else if ins.cond == ">" {
			loC = new(big.Int).Add(ins.y, one)
		}

		found := []Part2Range{}

		for _, r := range ranges {
			var pa, pb *big.Int

			if ins.add {
				pa = new(big.Int).Sub(r.lo, ins.x)
				pb = new(big.Int).Sub(r.hi, ins.x)
			} else {
				pa = new(big.Int).Sub(ins.x, r.hi)
				pb = new(big.Int).Sub(ins.x, r.lo)
			}

			lo := part2MaxBig(pa, loC)
			hi := part2MinBig(pb, hiC)

			if lo.Cmp(hi) <= 0 {
				found = append(found, Part2Range{
					lo: lo,
					hi: hi,
				})
			}

			if ins.cond == "<" {
				lo2 := part2MaxBig(r.lo, ins.y)
				if lo2.Cmp(r.hi) <= 0 {
					found = append(found, Part2Range{
						lo: lo2,
						hi: part2CloneBig(r.hi),
					})
				}
			}

			if ins.cond == ">" {
				hi2 := part2MinBig(r.hi, ins.y)
				if r.lo.Cmp(hi2) <= 0 {
					found = append(found, Part2Range{
						lo: part2CloneBig(r.lo),
						hi: hi2,
					})
				}
			}
		}

		ranges = part2MergeRanges(found)
	}

	total := big.NewInt(0)

	for _, r := range ranges {
		size := new(big.Int).Sub(r.hi, r.lo)
		size.Add(size, one)
		total.Add(total, size)
	}

	return total
}

func part2Main() {
	inputData := part2ReadInput()

	part2Timer("part_2", func() *big.Int {
		return part2Solve(inputData)
	})
}

func main() {
	part2Main()
}