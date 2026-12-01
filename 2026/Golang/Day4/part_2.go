package main

import (
	"fmt"
	"os"
)

func findShortest(bc []byte) int {
	n := len(bc)
	v := 1
	p := 0
	for {
		if p >= v {
			return v
		}
		i := p
		c := byte(63)
		advance := false
		for i < n {
			w := bc[i]
			if w == 63 {
				i += v
				continue
			}
			if c == 63 || c == w {
				c = w
				i += v
				continue
			}
			advance = true
			break
		}
		if advance {
			v++
			p = 0
		} else if i >= n {
			p++
		}
	}
}

func main() {
	data, _ := os.ReadFile("input.txt")
	filtered := []byte{}
	for _, b := range data {
		if b != '\n' {
			filtered = append(filtered, b)
		}
	}
	fmt.Printf("result = %d\n", findShortest(filtered))
}
