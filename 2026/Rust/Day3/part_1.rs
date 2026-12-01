use std::fs;

fn main() {
    let data = fs::read("input.txt").unwrap();
    let mut vec = [0u8; 1 << 16];
    let mut grid: Vec<i32> = Vec::new();
    let (mut x, mut y) = (0i32, 0i32);
    for &w in &data {
        if w == b'\n' { x = 0; y += 1; }
        else if w == b'#' {
            let coords = (x << 8) | y;
            vec[coords as usize] = 1;
            grid.push(coords);
            x += 1;
        } else if w == b'.' { x += 1; }
    }
    let mut c: i64 = 0;
    let n = grid.len();
    for i in 0..n {
        let p = grid[i];
        let py = p & 255;
        for j in (i + 1)..n {
            let q = grid[j];
            if (q & 255) != py { continue; }
            let dx = (p - q) >> 8;
            if dx > py { continue; }
            if vec[(p - dx) as usize] == 1 && vec[(q - dx) as usize] == 1 {
                c += 1;
            }
        }
    }
    println!("result = {}", c);
}
