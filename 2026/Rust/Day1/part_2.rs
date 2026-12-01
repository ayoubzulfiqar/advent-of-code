use std::fs;

fn main() {
    let data = fs::read("input.txt").unwrap();
    let mut ids = [0i64; 1000];
    let mut cur: i64 = 0;
    for &w in &data {
        if w == b'\n' { ids[cur as usize] += 1; cur = 0; }
        else { cur = cur * 10 + (w as i64 - 48); }
    }
    let big = i64::MAX;
    let mut h: (usize, i64) = (0, big);
    let mut m: (usize, i64) = (0, big);
    let mut l: (usize, i64) = (0, big);
    for p in (0..1000).rev() {
        let c = ids[p];
        if c == 0 { continue; }
        let (_, ch) = h; let (_, cm) = m; let (_, cl) = l;
        if c > cl { continue; }
        if c > cm { l = (p, c); }
        else if c > ch { l = m; m = (p, c); }
        else { l = m; m = h; h = (p, c); }
    }
    println!("result = {}", h.0 * m.0 * l.0);
}
