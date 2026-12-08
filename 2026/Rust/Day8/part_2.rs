use std::env;
use std::fs;

const MAGIC_NUMBER: i64 = 100_000_000_000_000;

fn calc_round(l: i64, n: i64) -> i64 {
    let c = (n - l) as f64;
    let x = (-1.0 + (8.0 * c + 1.0).sqrt()) / 2.0;
    x.floor() as i64 + 1
}

fn range(from: i64, to: i64) -> Vec<i64> {
    (from..=to).collect()
}

fn do_reverse(mut lst: Vec<i64>, reversed: bool) -> Vec<i64> {
    if reversed {
        lst.reverse();
    }
    lst
}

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
        let new_end = 2 * ns - 2 - js;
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

    expect(&mut pos, b"Password length: ");
    let digits_start = pos;
    while pos < input.len() && input[pos].is_ascii_digit() {
        pos += 1;
    }
    if pos == digits_start {
        panic!("expected digits for password length at {}", digits_start);
    }
    let length = parse_i64(&input[digits_start..pos]);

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
    println!("{}", find_hard_pass(MAGIC_NUMBER, &data));
}