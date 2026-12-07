// Rust port of Day7.solve1 — Gaussian elimination over 2D point vectors,
// solved for "SHOVEL".
use std::collections::btree_map::Entry;
use std::collections::{BTreeMap, HashMap};
use std::env;
use std::fs;

use num_bigint::BigInt;
use num_rational::BigRational;
use num_traits::{One, Zero};

type Rat = BigRational;
type Coefs = BTreeMap<i64, Rat>;

struct Row {
    coefs: Coefs,
    rx: Rat,
    ry: Rat,
}

// ─────────────────────────────────────────────────────────────────────────────
// intify — matches Haskell: foldr (\c i -> (i << 8) + ord c) 0.
// wrap_shl/wrap_add match GHC's wrap-on-overflow Int in both debug & release.
// ─────────────────────────────────────────────────────────────────────────────
fn intify(s: &[u8]) -> i64 {
    let mut i: i64 = 0;
    for &c in s {
        i = i.wrapping_shl(8).wrapping_add(c as i64);
    }
    i
}

fn int_rat(n: i64) -> Rat {
    Rat::from_integer(BigInt::from(n))
}

fn add_to(m: &mut Coefs, k: i64, v: Rat) {
    match m.entry(k) {
        Entry::Occupied(mut e) => {
            *e.get_mut() += v;
        }
        Entry::Vacant(e) => {
            e.insert(v);
        }
    }
}

// ─────────────────────────────────────────────────────────────────────────────
// Line-level parser (FlatParse equivalent).
// ─────────────────────────────────────────────────────────────────────────────
struct LineParser<'a> {
    s: &'a [u8],
    pos: usize,
}

impl<'a> LineParser<'a> {
    fn new(s: &'a [u8]) -> Self {
        Self { s, pos: 0 }
    }

    fn at_end(&self) -> bool {
        self.pos >= self.s.len()
    }

    fn expect(&mut self, tok: &[u8]) {
        if !self.s[self.pos..].starts_with(tok) {
            panic!(
                "expected {:?} at {} in {:?}",
                String::from_utf8_lossy(tok),
                self.pos,
                String::from_utf8_lossy(self.s),
            );
        }
        self.pos += tok.len();
    }

    fn try_consume(&mut self, tok: &[u8]) -> bool {
        if self.s[self.pos..].starts_with(tok) {
            self.pos += tok.len();
            true
        } else {
            false
        }
    }

    fn expect_end(&self) {
        if self.pos < self.s.len() {
            panic!(
                "trailing: {:?} at {} in {:?}",
                String::from_utf8_lossy(&self.s[self.pos..]),
                self.pos,
                String::from_utf8_lossy(self.s),
            );
        }
    }

    fn parse_decimal(&mut self) -> i64 {
        let start = self.pos;
        while self.pos < self.s.len() && self.s[self.pos].is_ascii_digit() {
            self.pos += 1;
        }
        if start == self.pos {
            panic!("expected digits at {} in {:?}", start, String::from_utf8_lossy(self.s));
        }
        let mut n: i64 = 0;
        for &b in &self.s[start..self.pos] {
            n = n * 10 + (b - b'0') as i64;
        }
        n
    }

    fn parse_pos_neg(&mut self) -> i64 {
        if self.at_end() {
            panic!("eof in parse_pos_neg");
        }
        let c = self.s[self.pos];
        self.pos += 1;
        let sign: i64 = match c {
            b'+' => 1,
            b'-' => -1,
            _ => panic!("unrecognised sign: {}", c),
        };
        sign * self.parse_decimal()
    }

    fn parse_point(&mut self) -> i64 {
        let start = self.pos;
        while self.pos < self.s.len() {
            let c = self.s[self.pos];
            if c == b' ' || c == b'\n' {
                break;
            }
            self.pos += 1;
        }
        if start == self.pos {
            panic!("expected point at {} in {:?}", start, String::from_utf8_lossy(self.s));
        }
        let word = &self.s[start..self.pos];
        if self.pos < self.s.len() && (self.s[self.pos] == b' ' || self.s[self.pos] == b'\n') {
            self.pos += 1;
        }
        intify(word)
    }
}

// ─────────────────────────────────────────────────────────────────────────────
// parse_line — mirrors the FlatParse `switch`:
//   "<P> is at X,Y"          -> P = (X, Y)
//   "<P> is between A and B" -> P = (A + B) / 2
//   "<P> is X,Y from Q"      -> P = Q + (X, Y)
// ─────────────────────────────────────────────────────────────────────────────
fn parse_line(line: &[u8]) -> Row {
    let mut p = LineParser::new(line);
    let point = p.parse_point();
    p.expect(b"is ");

    if p.try_consume(b"at ") {
        let x = p.parse_decimal();
        p.expect(b",");
        let y = p.parse_decimal();
        p.expect_end();
        let mut coefs = Coefs::new();
        add_to(&mut coefs, point, Rat::one());
        return Row {
            coefs,
            rx: int_rat(x),
            ry: int_rat(y),
        };
    }

    if p.try_consume(b"between ") {
        let p1 = p.parse_point();
        p.expect(b"and ");
        let p2 = p.parse_point();
        p.expect_end();
        let mut coefs = Coefs::new();
        add_to(&mut coefs, point, int_rat(2));
        add_to(&mut coefs, p1, int_rat(-1));
        add_to(&mut coefs, p2, int_rat(-1));
        coefs.retain(|_, v| !v.is_zero());
        return Row {
            coefs,
            rx: Rat::zero(),
            ry: Rat::zero(),
        };
    }

    let x = p.parse_pos_neg();
    p.expect(b",");
    let y = p.parse_pos_neg();
    p.expect(b" from ");
    let from = p.parse_point();
    p.expect_end();
    let mut coefs = Coefs::new();
    add_to(&mut coefs, point, Rat::one());
    add_to(&mut coefs, from, int_rat(-1));
    coefs.retain(|_, v| !v.is_zero());
    Row {
        coefs,
        rx: int_rat(x),
        ry: int_rat(y),
    }
}

// ─────────────────────────────────────────────────────────────────────────────
// reduce — insert one equation, eliminating against any existing pivot at the
// same key first. Mutates `system` in place.
// ─────────────────────────────────────────────────────────────────────────────
fn reduce(system: &mut HashMap<i64, Row>, new_row: Row) {
    let mut coefs = new_row.coefs;
    let mut rx = new_row.rx;
    let mut ry = new_row.ry;

    loop {
        if coefs.is_empty() {
            if rx.is_zero() && ry.is_zero() {
                return;
            }
            panic!("non-null rhs: ({}, {})", rx, ry);
        }

        let (pos, coef) = coefs
            .first_key_value()
            .map(|(k, v)| (*k, v.clone()))
            .unwrap();

        if coef.is_zero() {
            coefs.remove(&pos);
            continue;
        }

        if let Some(existing) = system.get(&pos) {
            // Clone data out so the borrow of `system` ends before we mutate
            // `coefs`/`rx`/`ry`. Rows are tiny (≤ 4 entries), so this is cheap.
            let existing_coefs = existing.coefs.clone();
            let existing_rx = existing.rx.clone();
            let existing_ry = existing.ry.clone();

            let mut next = std::mem::take(&mut coefs);
            for (k, v) in &existing_coefs {
                let prod = &coef * v;
                match next.entry(*k) {
                    Entry::Occupied(mut e) => {
                        *e.get_mut() -= &prod;
                        if e.get().is_zero() {
                            e.remove();
                        }
                    }
                    Entry::Vacant(e) => {
                        e.insert(-prod);
                    }
                }
            }
            coefs = next;
            rx = rx - &coef * &existing_rx;
            ry = ry - &coef * &existing_ry;
        } else {
            let normalized: Coefs = coefs
                .iter()
                .map(|(k, v)| (*k, v / &coef))
                .collect();
            system.insert(
                pos,
                Row {
                    coefs: normalized,
                    rx: &rx / &coef,
                    ry: &ry / &coef,
                },
            );
            return;
        }
    }
}

// ─────────────────────────────────────────────────────────────────────────────
// solve_for — back-substitute `pos` through the reduced system.
// ─────────────────────────────────────────────────────────────────────────────
fn solve_for(system: &HashMap<i64, Row>, pos: i64) -> Option<(Rat, Rat)> {
    let mut coefs: Coefs = Coefs::new();
    coefs.insert(pos, Rat::one());
    let mut rx = Rat::zero();
    let mut ry = Rat::zero();

    loop {
        if coefs.is_empty() {
            return Some((-rx, -ry));
        }
        let (p, coef) = coefs
            .first_key_value()
            .map(|(k, v)| (*k, v.clone()))
            .unwrap();

        let row = system.get(&p)?;
        let row_coefs = row.coefs.clone();
        let row_rx = row.rx.clone();
        let row_ry = row.ry.clone();

        let mut next = std::mem::take(&mut coefs);
        for (k, v) in &row_coefs {
            let prod = &coef * v;
            match next.entry(*k) {
                Entry::Occupied(mut e) => {
                    *e.get_mut() -= &prod;
                    if e.get().is_zero() {
                        e.remove();
                    }
                }
                Entry::Vacant(e) => {
                    e.insert(-prod);
                }
            }
        }
        coefs = next;
        rx = rx - &coef * &row_rx;
        ry = ry - &coef * &row_ry;
    }
}

// ─────────────────────────────────────────────────────────────────────────────
// Driver
// ─────────────────────────────────────────────────────────────────────────────
fn parse_system(data: &[u8]) -> HashMap<i64, Row> {
    let mut system = HashMap::new();
    for raw_line in data.split(|&b| b == b'\n') {
        let line = if raw_line.last() == Some(&b'\r') {
            &raw_line[..raw_line.len() - 1]
        } else {
            raw_line
        };
        if line.is_empty() {
            continue;
        }
        reduce(&mut system, parse_line(line));
    }
    system
}

fn get_result(path: &str, dest: &str) -> (i64, i64) {
    let data = fs::read(path).expect("read input");
    let system = parse_system(&data);
    let goal = intify(dest.as_bytes());

    let (x, y) = solve_for(&system, goal)
        .unwrap_or_else(|| panic!("couldn't solve system for: {}", dest));
    if !x.is_integer() || !y.is_integer() {
        panic!("non integral solution: ({}, {})", x, y);
    }
    let xi: i64 = x.to_integer().try_into().expect("x overflow");
    let yi: i64 = y.to_integer().try_into().expect("y overflow");
    (xi, yi)
}

fn main() {
    let path = env::args().nth(1).unwrap_or_else(|| "input.txt".to_string());
    let (x, y) = get_result(&path, "SHOVEL");
    println!("{}, {}", x, y);
}