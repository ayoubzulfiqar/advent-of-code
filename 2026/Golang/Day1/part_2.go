package main

import (
	"fmt"
	"os"
)

func main() {
	data, _ := os.ReadFile("input.txt")
	ids := make([]int, 1000)
	cur := 0
	for _, w := range data {
		if w == '\n' {
			ids[cur]++
			cur = 0
		} else {
			cur = cur*10 + int(w-'0')
		}
	}
	big := 1 << 62
	h := [2]int{0, big}
	m := [2]int{0, big}
	l := [2]int{0, big}
	for p := 999; p >= 0; p-- {
		c := ids[p]
		if c == 0 {
			continue
		}
		if c > l[1] {
			continue
		}
		if c > m[1] {
			l = [2]int{p, int(c)}
		} else if c > h[1] {
			l = m
			m = [2]int{p, int(c)}
		} else {
			l = m
			m = h
			h = [2]int{p, int(c)}
		}
	}
	fmt.Printf("result = %d\n", h[0]*m[0]*l[0])
}
