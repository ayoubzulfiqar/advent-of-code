package main

import (
	"fmt"
	"os"
	"strconv"
	"strings"
)

type Button struct {
	kind string
	a, b int
}

const LIMIT = 10000

func parseButtons(text string) []Button {
	var out []Button
	for _, seg := range strings.Split(text, "[") {
		end := strings.Index(seg, "]")
		if end < 0 {
			continue
		}
		s := strings.TrimSpace(seg[:end])
		if s == "" {
			continue
		}
		if strings.HasPrefix(s, "*") {
			v, _ := strconv.Atoi(strings.TrimSpace(s[1:]))
			out = append(out, Button{"mult", v, 0})
		} else if strings.HasPrefix(s, "/") {
			v, _ := strconv.Atoi(strings.TrimSpace(s[1:]))
			out = append(out, Button{"div", v, 0})
		} else if s == "oct" {
			out = append(out, Button{"oct", 0, 0})
		} else if s == "bksp" {
			out = append(out, Button{"bksp", 0, 0})
		} else if strings.Contains(s, "->") {
			parts := strings.Split(s, "->")
			a, _ := strconv.Atoi(strings.TrimSpace(parts[0]))
			b, _ := strconv.Atoi(strings.TrimSpace(parts[1]))
			out = append(out, Button{"sub", a, b})
		} else {
			v, _ := strconv.Atoi(s)
			out = append(out, Button{"app", v, 0})
		}
	}
	return out
}

func subDigit(c, x, repl int) int {
	if c == x {
		return repl
	}
	return c
}

func applyButton(b Button, y int) int {
	switch b.kind {
	case "app":
		return 10*y + b.a
	case "mult":
		return b.a * y
	case "div":
		return y / b.a
	case "sub":
		x, repl := b.a, b.b
		if y < 10 {
			return subDigit(y, x, repl)
		}
		if y < 100 {
			q0, d0 := y/10, y%10
			return subDigit(d0, x, repl) + 10*subDigit(q0, x, repl)
		}
		if y < 1000 {
			q0, d0 := y/10, y%10
			q1, d1 := q0/10, q0%10
			return subDigit(d0, x, repl) + 10*subDigit(d1, x, repl) + 100*subDigit(q1, x, repl)
		}
		if y < 10000 {
			q0, d0 := y/10, y%10
			q1, d1 := q0/10, q0%10
			q2, d2 := q1/10, q1%10
			return subDigit(d0, x, repl) + 10*subDigit(d1, x, repl) + 100*subDigit(d2, x, repl) + 1000*subDigit(q2, x, repl)
		}
		panic(fmt.Sprintf("%d", y))
	case "oct":
		res := 0
		for k := 0; k < 5; k++ {
			res += ((y >> (3 * k)) & 7) * pow10(k)
		}
		return res
	case "bksp":
		return y / 10
	}
	panic("bad button")
}

func pow10(k int) int {
	r := 1
	for i := 0; i < k; i++ {
		r *= 10
	}
	return r
}

func allThrees(buttons []Button) []int {
	nums := []int{0}
	for i := 0; i < 3; i++ {
		var next []int
		for _, b := range buttons {
			for _, n := range nums {
				next = append(next, applyButton(b, n))
			}
		}
		nums = next
	}
	return nums
}

func main() {
	data, _ := os.ReadFile("input.txt")
	buttons := parseButtons(string(data))
	nums := allThrees(buttons)
	set := map[int]bool{}
	for _, n := range nums {
		set[n] = true
	}
	total := 0
	for n := range set {
		total += n
	}
	fmt.Printf("result = %d\n", total)
}
