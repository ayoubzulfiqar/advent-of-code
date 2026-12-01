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
    let mut total: i64 = 0;
    // evens
    for gi in 0..grid.len() {
        let p0 = grid[gi];
        let x0 = p0 >> 8;
        let y0 = p0 & 255;
        if ((x0 - y0) & 1) != 0 { continue; } // evens only first pass; we'll do both via parity check below by running twice
        // We'll handle parity by checking each grid's parity and only process matching; but need both parities summed.
        // Simpler: process all, but guard parity per p0 below.
    }
    // Actually do both parities in one nested loop with parity filter on p0
    let mut total2: i64 = 0;
    for gi in 0..grid.len() {
        let p0 = grid[gi];
        let x0 = p0 >> 8;
        let y0 = p0 & 255;
        let parity0 = (x0 - y0) & 1;
        for gj in (gi + 1)..grid.len() {
            let p_ = grid[gj];
            let x1 = p_ >> 8;
            let y1 = p_ & 255;
            if ((x1 - y1) & 1) != parity0 { continue; }
            let dx = x0 - x1;
            let dy = y0 - y1;
            let diff = (dy - dx).div_euclid(2);
            if x1 >= x0 { continue; }
            let x2 = x1 - diff;
            let y2 = y0 - diff;
            let x3 = x0 + diff;
            let y3 = y1 + diff;
            if x2 < 0 || y2 < 0 || x3 < 0 || y3 < 0 || x2 > 255 || y2 > 255 || x3 > 255 || y3 > 255 { continue; }
            let p2 = (x2 << 8) | y2;
            let p3 = (x3 << 8) | y3;
            if vec[p2 as usize] == 0 { continue; }
            if vec[p3 as usize] == 1 { total2 += 1; }
        }
    }
    // find_more also recurses on rest; above already covers all pairs gi<gj? Need all p0 with all p' in rest, which is gi<gj if grid order. But find_more(ps) called on ps (rest) recursively means for each starting element. Our double loop gi over all and gj>gi covers each unordered pair once with p0=grid[gi], p'=grid[gj]. Good.
    let _ = total;
    println!("result = {}", total2);
}
