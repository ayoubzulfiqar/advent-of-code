use std::fs;

#[inline]
fn colour(w: u8) -> i64 {
    match w {
        114 => 0, 111 => 1, 121 => 2, 103 => 3, 98 => 4, 118 => 5,
        _ => 0,
    }
}

fn main() {
    let data = fs::read("input.txt").unwrap();
    let mut p: i64 = 0;
    let mut l: i64 = 0;
    for &w in &data {
        if w == b'\n' { continue; }
        let pp = colour(w);
        if pp != 0 && (p == 0 || pp < p) {
            p = pp;
        }
        l += 1;
    }
    let res = if p == 0 { 6 * l } else { 6 * (l - 1) + p };
    println!("result = {}", res);
}
