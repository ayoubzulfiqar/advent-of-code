// triangular-spiral password, offset 10^14.
package main

import (
	"fmt"
	"math"
	"os"
	"strings"
)

const magicNumber int64 = 100000000000000

func calcRound(l, n int64) int64 {
	c := float64(n - l)
	x := (-1 + math.Sqrt(8*c+1)) / 2
	return int64(math.Floor(x)) + 1
}

func intRange(from, to int64) []int64 {
	if to < from {
		return nil
	}
	r := make([]int64, int(to-from+1))
	for i := range r {
		r[i] = from + int64(i)
	}
	return r
}

func doReverse(lst []int64, reversed bool) []int64 {
	if !reversed {
		return lst
	}
	out := make([]int64, len(lst))
	for i, v := range lst {
		out[len(lst)-1-i] = v
	}
	return out
}

func concat(a, b []int64) []int64 {
	out := make([]int64, 0, len(a)+len(b))
	out = append(out, a...)
	out = append(out, b...)
	return out
}

func recurseFind(l, start, end int64, reversed bool) []int64 {
	if start < l && end < l {
		return doReverse(intRange(start, end), reversed)
	}
	if start < l && reversed {
		return concat(
			recurseFind(l, l, end, reversed),
			doReverse(intRange(start, l-1), reversed),
		)
	}
	if start < l {
		return concat(
			doReverse(intRange(start, l-1), reversed),
			recurseFind(l, l, end, reversed),
		)
	}
	ns := calcRound(l, start)
	ne := calcRound(l, end)
	if ns == ne {
		os := l + ns*(ns-1)/2
		js := start - os
		je := end - os
		newStart := 2*ns - 2 - je
		newEnd := 2*ns - 2 - js
		return recurseFind(l, newStart, newEnd, !reversed)
	}
	oe := l + ne*(ne-1)/2
	if reversed {
		return concat(
			recurseFind(l, oe, end, reversed),
			recurseFind(l, start, oe-1, reversed),
		)
	}
	return concat(
		recurseFind(l, start, oe-1, reversed),
		recurseFind(l, oe, end, reversed),
	)
}

func parsePositiveInt(s []byte) int64 {
	var n int64
	for _, b := range s {
		n = n*10 + int64(b-'0')
	}
	return n
}

func parseSeed(input []byte) (seed []byte, start, length int64) {
	pos := 0

	expectPrefix := func(p string) {
		if pos+len(p) > len(input) || string(input[pos:pos+len(p)]) != p {
			panic(fmt.Sprintf("expected %q at %d", p, pos))
		}
		pos += len(p)
	}

	expectPrefix("Seed: ")
	seedStart := pos
	for pos < len(input) && input[pos] != '\n' {
		pos++
	}
	if pos >= len(input) {
		panic(fmt.Sprintf("expected newline after seed at %d", pos))
	}
	seed = append([]byte(nil), input[seedStart:pos]...)
	pos++

	expectPrefix("Password start: ")
	digitsStart := pos
	for pos < len(input) && input[pos] >= '0' && input[pos] <= '9' {
		pos++
	}
	if pos == digitsStart {
		panic(fmt.Sprintf("expected digits for password start at %d", digitsStart))
	}
	start = parsePositiveInt(input[digitsStart:pos])

	if pos >= len(input) || input[pos] != '\n' {
		panic(fmt.Sprintf("expected newline after start at %d", pos))
	}
	pos++

	expectPrefix("Password length: ")
	digitsStart = pos
	for pos < len(input) && input[pos] >= '0' && input[pos] <= '9' {
		pos++
	}
	if pos == digitsStart {
		panic(fmt.Sprintf("expected digits for password length at %d", digitsStart))
	}
	length = parsePositiveInt(input[digitsStart:pos])

	if pos < len(input) && input[pos] != '\n' {
		panic(fmt.Sprintf("expected newline or EOF after length at %d", pos))
	}

	return
}

func findHardPass(offset int64, input []byte) string {
	seed, start, length := parseSeed(input)
	start += offset
	l := int64(len(seed))
	charMap := recurseFind(l, start-1, start+length-2, false)

	var buf strings.Builder
	buf.Grow(len(charMap))
	for _, idx := range charMap {
		buf.WriteByte(seed[idx])
	}
	return buf.String()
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
	fmt.Println(findHardPass(magicNumber, data))
}