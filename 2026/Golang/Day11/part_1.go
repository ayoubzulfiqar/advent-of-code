package main

import (
	"fmt"
	"math"
	"math/big"
	"os"
	"strings"
	"time"
)

type Part1Instruction struct {
	add  bool
	x    *big.Int
	cond string
	y    *big.Int
}

func part1Timer(name string, fn func() *big.Int) *big.Int {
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

func part1ReadInput() []Part1Instruction {
	content, err := os.ReadFile("input.txt")
	if err != nil {
		panic(err)
	}

	program := []Part1Instruction{}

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

		program = append(program, Part1Instruction{
			add:  add,
			x:    x,
			cond: cond,
			y:    y,
		})
	}

	return program
}

func part1Solve(data []Part1Instruction) *big.Int {
	acc := big.NewInt(2026)

	for _, ins := range data {
		if (ins.cond == "<" && acc.Cmp(ins.y) >= 0) ||
			(ins.cond == ">" && acc.Cmp(ins.y) <= 0) {
			continue
		}

		next := new(big.Int)

		if ins.add {
			next.Add(acc, ins.x)
		} else {
			next.Sub(ins.x, acc)
		}

		acc = next
	}

	return acc
}

func part1Main() {
	inputData := part1ReadInput()

	part1Timer("part_1", func() *big.Int {
		return part1Solve(inputData)
	})
}

func main() {
	part1Main()
}