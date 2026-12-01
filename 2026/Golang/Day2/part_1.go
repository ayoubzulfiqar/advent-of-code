package main

import (
	"fmt"
	"os"
)

func colour(w byte) int {
	switch w {
	case 114:
		return 0
	case 111:
		return 1
	case 121:
		return 2
	case 103:
		return 3
	case 98:
		return 4
	case 118:
		return 5
	}
	return 0
}

func main() {
	data, _ := os.ReadFile("input.txt")
	p := 0
	l := 0
	for _, w := range data {
		if w == '\n' {
			continue
		}
		pp := colour(w)
		dp := pp - p
		if pp <= p {
			dp += 6
		}
		p = pp
		l += dp
	}
	fmt.Printf("result = %d\n", l)
}
