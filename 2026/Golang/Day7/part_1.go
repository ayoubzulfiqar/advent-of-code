// Go port of Day7.solve1 — Gaussian elimination over 2D point vectors,
// solved for "SHOVEL".
package main

import (
	"fmt"
	"math/big"
	"os"
	"strings"
)

type Row struct {
	Coefs  map[int]*big.Rat
	Rx, Ry *big.Rat
}

func newZero() *big.Rat        { return new(big.Rat) }
func newInt(n int64) *big.Rat  { return big.NewRat(n, 1) }
func cloneRat(r *big.Rat) *big.Rat { return new(big.Rat).Set(r) }

// intify matches Haskell: `foldr (\c i -> (i << 8) + ord c) 0`.
func intify(s string) int {
	i := 0
	for k := 0; k < len(s); k++ {
		i = (i << 8) + int(s[k])
	}
	return i
}

// ─────────────────────────────────────────────────────────────────────────────
// Line-level parser (FlatParse equivalent).
// ─────────────────────────────────────────────────────────────────────────────

type LineParser struct {
	s   string
	pos int
}

func (p *LineParser) atEnd() bool { return p.pos >= len(p.s) }

func (p *LineParser) next() byte {
	b := p.s[p.pos]
	p.pos++
	return b
}

func (p *LineParser) expect(str string) {
	if !strings.HasPrefix(p.s[p.pos:], str) {
		panic(fmt.Sprintf("expected %q at %d in %q", str, p.pos, p.s))
	}
	p.pos += len(str)
}

func (p *LineParser) tryConsume(str string) bool {
	if strings.HasPrefix(p.s[p.pos:], str) {
		p.pos += len(str)
		return true
	}
	return false
}

func (p *LineParser) expectEnd() {
	if p.pos < len(p.s) {
		panic(fmt.Sprintf("trailing: %q at %d in %q", p.s[p.pos:], p.pos, p.s))
	}
}

func (p *LineParser) parseDecimal() int64 {
	start := p.pos
	for p.pos < len(p.s) {
		c := p.s[p.pos]
		if c < '0' || c > '9' {
			break
		}
		p.pos++
	}
	if start == p.pos {
		panic(fmt.Sprintf("expected digits at %d in %q", start, p.s))
	}
	var n int64
	for k := start; k < p.pos; k++ {
		n = n*10 + int64(p.s[k]-'0')
	}
	return n
}

func (p *LineParser) parsePosNeg() int64 {
	if p.atEnd() {
		panic("eof in parsePosNeg")
	}
	c := p.next()
	var sign int64
	switch c {
	case '+':
		sign = 1
	case '-':
		sign = -1
	default:
		panic(fmt.Sprintf("unrecognised sign: %d", c))
	}
	return sign * p.parseDecimal()
}

func (p *LineParser) parsePoint() int {
	start := p.pos
	for p.pos < len(p.s) {
		c := p.s[p.pos]
		if c == ' ' || c == '\n' {
			break
		}
		p.pos++
	}
	if start == p.pos {
		panic(fmt.Sprintf("expected point at %d in %q", start, p.s))
	}
	word := p.s[start:p.pos]
	if p.pos < len(p.s) {
		c := p.s[p.pos]
		if c == ' ' || c == '\n' {
			p.pos++
		}
	}
	return intify(word)
}

// ─────────────────────────────────────────────────────────────────────────────
// parseLine — mirrors the FlatParse `switch`:
//   "<P> is at X,Y"          -> P = (X, Y)
//   "<P> is between A and B" -> P = (A + B) / 2
//   "<P> is X,Y from Q"      -> P = Q + (X, Y)
// ─────────────────────────────────────────────────────────────────────────────

func parseLine(line string) *Row {
	p := &LineParser{s: line}
	point := p.parsePoint()
	p.expect("is ")

	addTo := func(m map[int]*big.Rat, k int, v *big.Rat) {
		if old, ok := m[k]; ok {
			m[k] = new(big.Rat).Add(old, v)
		} else {
			m[k] = cloneRat(v)
		}
	}

	if p.tryConsume("at ") {
		x := p.parseDecimal()
		p.expect(",")
		y := p.parseDecimal()
		p.expectEnd()
		return &Row{
			Coefs: map[int]*big.Rat{point: newInt(1)},
			Rx:    newInt(x),
			Ry:    newInt(y),
		}
	}

	if p.tryConsume("between ") {
		p1 := p.parsePoint()
		p.expect("and ")
		p2 := p.parsePoint()
		p.expectEnd()
		m := map[int]*big.Rat{}
		addTo(m, point, newInt(2))
		addTo(m, p1, newInt(-1))
		addTo(m, p2, newInt(-1))
		for k, v := range m {
			if v.Sign() == 0 {
				delete(m, k)
			}
		}
		return &Row{Coefs: m, Rx: newInt(0), Ry: newInt(0)}
	}

	x := p.parsePosNeg()
	p.expect(",")
	y := p.parsePosNeg()
	p.expect(" from ")
	from := p.parsePoint()
	p.expectEnd()
	m := map[int]*big.Rat{}
	addTo(m, point, newInt(1))
	addTo(m, from, newInt(-1))
	for k, v := range m {
		if v.Sign() == 0 {
			delete(m, k)
		}
	}
	return &Row{Coefs: m, Rx: newInt(x), Ry: newInt(y)}
}

// ─────────────────────────────────────────────────────────────────────────────
// reduce — insert one equation, eliminating against any existing pivot at the
// same key first. Mutates `system` in place.
// ─────────────────────────────────────────────────────────────────────────────

func reduce(system map[int]*Row, newRow *Row) map[int]*Row {
	coefs := make(map[int]*big.Rat, len(newRow.Coefs))
	for k, v := range newRow.Coefs {
		coefs[k] = cloneRat(v)
	}
	rx := cloneRat(newRow.Rx)
	ry := cloneRat(newRow.Ry)

	for {
		if len(coefs) == 0 {
			if rx.Sign() == 0 && ry.Sign() == 0 {
				return system
			}
			panic(fmt.Sprintf("non-null rhs: (%s, %s)", rx.RatString(), ry.RatString()))
		}

		pos := -1
		for k := range coefs {
			if pos == -1 || k < pos {
				pos = k
			}
		}
		coef := coefs[pos]
		if coef.Sign() == 0 {
			delete(coefs, pos)
			continue
		}

		existing, ok := system[pos]
		if !ok {
			normalized := make(map[int]*big.Rat, len(coefs))
			for k, v := range coefs {
				normalized[k] = new(big.Rat).Quo(v, coef)
			}
			system[pos] = &Row{
				Coefs: normalized,
				Rx:    new(big.Rat).Quo(rx, coef),
				Ry:    new(big.Rat).Quo(ry, coef),
			}
			return system
		}

		next := make(map[int]*big.Rat, len(coefs))
		for k, v := range coefs {
			next[k] = cloneRat(v)
		}
		for k, v := range existing.Coefs {
			prod := new(big.Rat).Mul(coef, v)
			if cur, ok := next[k]; ok {
				diff := new(big.Rat).Sub(cur, prod)
				if diff.Sign() == 0 {
					delete(next, k)
				} else {
					next[k] = diff
				}
			} else if prod.Sign() != 0 {
				next[k] = new(big.Rat).Neg(prod)
			}
		}
		coefs = next
		rx = new(big.Rat).Sub(rx, new(big.Rat).Mul(coef, existing.Rx))
		ry = new(big.Rat).Sub(ry, new(big.Rat).Mul(coef, existing.Ry))
	}
}

// ─────────────────────────────────────────────────────────────────────────────
// solveFor — back-substitute `pos` through the reduced system.
// ─────────────────────────────────────────────────────────────────────────────

func solveFor(system map[int]*Row, pos int) (*big.Rat, *big.Rat, bool) {
	coefs := map[int]*big.Rat{pos: newInt(1)}
	rx := newInt(0)
	ry := newInt(0)

	for {
		if len(coefs) == 0 {
			return new(big.Rat).Neg(rx), new(big.Rat).Neg(ry), true
		}
		minPos := -1
		for k := range coefs {
			if minPos == -1 || k < minPos {
				minPos = k
			}
		}
		coef := coefs[minPos]
		row, ok := system[minPos]
		if !ok {
			return nil, nil, false
		}

		next := make(map[int]*big.Rat, len(coefs))
		for k, v := range coefs {
			next[k] = cloneRat(v)
		}
		for k, v := range row.Coefs {
			prod := new(big.Rat).Mul(coef, v)
			if cur, ok := next[k]; ok {
				diff := new(big.Rat).Sub(cur, prod)
				if diff.Sign() == 0 {
					delete(next, k)
				} else {
					next[k] = diff
				}
			} else if prod.Sign() != 0 {
				next[k] = new(big.Rat).Neg(prod)
			}
		}
		coefs = next
		rx = new(big.Rat).Sub(rx, new(big.Rat).Mul(coef, row.Rx))
		ry = new(big.Rat).Sub(ry, new(big.Rat).Mul(coef, row.Ry))
	}
}

// ─────────────────────────────────────────────────────────────────────────────
// Driver
// ─────────────────────────────────────────────────────────────────────────────

func parseSystem(input string) map[int]*Row {
	system := map[int]*Row{}
	for _, line := range strings.Split(input, "\n") {
		line = strings.TrimSuffix(line, "\r")
		if line == "" {
			continue
		}
		reduce(system, parseLine(line))
	}
	return system
}

func getResult(path, dest string) (int64, int64) {
	data, err := os.ReadFile(path)
	if err != nil {
		panic(err)
	}
	system := parseSystem(string(data))
	goal := intify(dest)

	x, y, ok := solveFor(system, goal)
	if !ok {
		panic(fmt.Sprintf("couldn't solve system for: %s", dest))
	}
	if !x.IsInt() || !y.IsInt() {
		panic(fmt.Sprintf("non integral solution: (%s, %s)", x.RatString(), y.RatString()))
	}
	return x.Num().Int64(), y.Num().Int64()
}

func main() {
	path := "input.txt"
	if len(os.Args) > 1 {
		path = os.Args[1]
	}
	x, y := getResult(path, "SHOVEL")
	fmt.Printf("%d, %d\n", x, y)
}