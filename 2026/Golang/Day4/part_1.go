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
	total := 0
	for _, line := range splitLines(data) {
		if len(line) > 0 {
			total += findShortest(line)
		}
	}
	fmt.Printf("result = %d\n", total)
}

func splitLines(data []byte) [][]byte {
	var lines [][]byte
	start := 0
	for i := 0; i < len(data); i++ {
		if data[i] == '\n' {
			lines = append(lines, data[start:i])
			start = i + 1
		}
	}
	if start <= len(data) {
		lines = append(lines, data[start:])
	}
	return lines
}
