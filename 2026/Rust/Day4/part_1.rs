use std::fs;

fn find_shortest(bc: &[u8]) -> usize {
    let n = bc.len();
    let mut v = 1usize;
    let mut p = 0usize;
    loop {
        if p >= v {
            return v;
        }
        let mut i = p;
        let mut c = 63u8;
        let mut advance_v = false;
        while i < n {
            let w = bc[i];
            if w == 63 {
                i += v;
                continue;
            }
            if c == 63 || c == w {
                c = w;
                i += v;
                continue;
            }
            advance_v = true;
            break;
        }
        if advance_v {
            v += 1;
            p = 0;
        } else if i >= n {
            p += 1;
        }
    }
}

fn main() {
    let data = fs::read("input.txt").unwrap();
    let mut total = 0usize;
    for line in data.split(|&b| b == b'\n') {
        if !line.is_empty() {
            total += find_shortest(line);
        }
    }
    println!("result = {}", total);
}
