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
        let dp = pp - p + if pp <= p { 6 } else { 0 };
        p = pp;
        l += dp;
    }
    println!("result = {}", l);
}
