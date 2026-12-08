use std::env;
use std::fs;

// calcRound l n = floor(x) + 1
//   where c = n - l,  x = (-1 + sqrt(8c + 1)) / 2
fn calc_round(l: i64, n: i64) -> i64 {
    let c = (n - l) as f64;
    let x = (-1.0 + (8.0 * c + 1.0).sqrt()) / 2.0;
    x.floor() as i64 + 1
}

/// `[a..b]` — empty when `b < a`. Rust's `RangeInclusive` is_empty() returns
/// `start > end`, so this matches Haskell's empty range exactly.
fn range(from: i64, to: i64) -> Vec<i64> {
    (from..=to).collect()
}

fn do_reverse(mut lst: Vec<i64>, reversed: bool) -> Vec<i64> {
    if reversed {
        lst.reverse();
    }
    lst
}

// recurseFind — faithful translation of the Haskell:
//
//   recurseFind l start end reversed
//     | start < l && end < l  = doReverse [start .. end]
//     | start < l && reversed = recurseFind l l end reversed ++ doReverse [start .. l-1]
//     | start < l             = doReverse [start .. l-1] ++ recurseFind l l end reversed
//     | ns == ne              = recurseFind l newStart newEnd (not reversed)
//     | reversed              = recurseFind l oe end reversed ++ recurseFind l start (oe-1) reversed
//     | otherwise             = recurseFind l start (oe-1) reversed ++ recurseFind l oe end reversed
fn recurse_find(l: i64, start: i64, end: i64, reversed: bool) -> Vec<i64> {
    if start < l && end < l {
        return do_reverse(range(start, end), reversed);
    }
    if start < l && reversed {
        let mut acc = recurse_find(l, l, end, reversed);
        acc.append(&mut do_reverse(range(start, l - 1), reversed));
        return acc;
    }
    if start < l {
        let mut acc = do_reverse(range(start, l - 1), reversed);
        acc.append(&mut recurse_find(l, l, end, reversed));
        return acc;
    }

    let ns = calc_round(l, start);
    let ne = calc_round(l, end);
    if ns == ne {
        let os = l + ns * (ns - 1) / 2;
        let js = start - os;
        let je = end - os;
        let new_start = 2 * ns - 2 - je;
        let new_end = 2 * ns - 2 - js; // == ne - 1 - js + ns - 1 when ns == ne
        return recurse_find(l, new_start, new_end, !reversed);
    }

    let oe = l + ne * (ne - 1) / 2;
    if reversed {
        let mut acc = recurse_find(l, oe, end, reversed);
        acc.append(&mut recurse_find(l, start, oe - 1, reversed));
        acc
    } else {
        let mut acc = recurse_find(l, start, oe - 1, reversed);
        acc.append(&mut recurse_find(l, oe, end, reversed));
        acc
    }
}

// ─────────────────────────────────────────────────────────────────────────────
// Parser.
//   "Seed: <non-newline>\n"
//   "Password start: <digits>\n"
//   "Password length: <digits>"  (optionally followed by '\n', or EOF)
//
// EOF after the final number is accepted — many inputs (including this one)
// have no trailing newline. The Haskell original asserts `char '\n'`
// unconditionally and would crash here.
// ─────────────────────────────────────────────────────────────────────────────
fn parse_seed(input: &[u8]) -> (Vec<u8>, i64, i64) {
    let mut pos = 0usize;

    let expect = |pos: &mut usize, prefix: &[u8]| {
        if !input[*pos..].starts_with(prefix) {
            panic!(
                "expected {:?} at {}",
                String::from_utf8_lossy(prefix),
                pos
            );
        }
        *pos += prefix.len();
    };

    let parse_i64 = |bytes: &[u8]| -> i64 {
        std::str::from_utf8(bytes).unwrap().parse().unwrap()
    };

    // ── Seed line ──────────────────────────────────────────────────────────
    expect(&mut pos, b"Seed: ");
    let seed_start = pos;
    while pos < input.len() && input[pos] != b'\n' {
        pos += 1;
    }
    if pos >= input.len() {
        panic!("expected newline after seed at {}", pos);
    }
    let seed = input[seed_start..pos].to_vec();
    pos += 1;

    // ── Password start line ────────────────────────────────────────────────
    expect(&mut pos, b"Password start: ");
    let digits_start = pos;
    while pos < input.len() && input[pos].is_ascii_digit() {
        pos += 1;
    }
    if pos == digits_start {
        panic!("expected digits for password start at {}", digits_start);
    }
    let start = parse_i64(&input[digits_start..pos]);

    if pos >= input.len() || input[pos] != b'\n' {
        panic!("expected newline after start at {}", pos);
    }
    pos += 1;

    // ── Password length line ───────────────────────────────────────────────
    expect(&mut pos, b"Password length: ");
    let digits_start = pos;
    while pos < input.len() && input[pos].is_ascii_digit() {
        pos += 1;
    }
    if pos == digits_start {
        panic!("expected digits for password length at {}", digits_start);
    }
    let length = parse_i64(&input[digits_start..pos]);

    // Accept '\n' or EOF — reject only stray trailing characters.
    if pos < input.len() && input[pos] != b'\n' {
        panic!("expected newline or EOF after length at {}", pos);
    }

    (seed, start, length)
}

fn find_hard_pass(offset: i64, input: &[u8]) -> String {
    let (seed, start_raw, length) = parse_seed(input);
    let start = start_raw + offset;
    let l = seed.len() as i64;
    let char_map = recurse_find(l, start - 1, start + length - 2, false);

    let mut out = String::with_capacity(char_map.len());
    for idx in char_map {
        out.push(seed[idx as usize] as char);
    }
    out
}

fn main() {
    let path = env::args().nth(1).unwrap_or_else(|| "input.txt".to_string());
    let data = fs::read(&path).expect("read input");
    println!("{}", find_hard_pass(0, &data));
}