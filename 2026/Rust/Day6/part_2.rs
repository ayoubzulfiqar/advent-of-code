// Rust port of Day6.solve2
use std::env;
use std::fs;

const GRID_SIZE: usize = 2027;

#[derive(Copy, Clone)]
struct GridState {
    from: u32,
    to: u32,
    area: u32,
    to_from: bool,
}

fn grid_reader(grid: &mut [Vec<u32>], gs: GridState, w: u8) -> GridState {
    let f = gs.from;
    let t = gs.to;
    let a = gs.area;
    let area2 = a.max(f).max(t);

    let add_edge = |grid: &mut [Vec<u32>], a: u32, b: u32| {
        if !grid[a as usize].contains(&b) {
            grid[a as usize].push(b);
        }
    };

    match w {
        10 => {
            add_edge(grid, f, t);
            add_edge(grid, t, f);
            GridState { from: 0, to: 0, area: area2, to_from: true }
        }
        44 => {
            add_edge(grid, f, t);
            add_edge(grid, t, f);
            GridState { from: f, to: 0, area: area2, to_from: gs.to_from }
        }
        45 => GridState { from: f, to: 0, area: a, to_from: false },
        b'0'..=b'9' => {
            if gs.to_from {
                GridState {
                    from: 10 * f + (w as u32 - 48),
                    to: 0,
                    area: a,
                    to_from: true,
                }
            } else {
                GridState {
                    from: f,
                    to: 10 * t + (w as u32 - 48),
                    area: a,
                    to_from: false,
                }
            }
        }
        _ => panic!("character: {} not recognised", w),
    }
}

fn find_corner(area: u32, grid: &[Vec<u32>]) -> Vec<(u32, Vec<u32>)> {
    let mut cs: Vec<(u32, Vec<u32>)> = Vec::with_capacity(4);
    for p in 1..=area {
        if cs.len() == 4 {
            return cs;
        }
        let s = &grid[p as usize];
        if s.len() == 2 {
            let mut ns = s.clone();
            ns.sort_unstable();
            cs.push((p, ns));
        }
    }
    panic!("no corner found (only {})", cs.len());
}

fn expand(to_see: &[u32], seen: &mut [u8], grid: &[Vec<u32>]) -> Vec<u32> {
    let mut pn: Vec<u32> = Vec::new();
    for &x in to_see {
        for &n in &grid[x as usize] {
            if !pn.contains(&n) {
                pn.push(n);
            }
        }
    }
    let mut nexts: Vec<u32> = pn.into_iter().filter(|&n| seen[n as usize] == 0).collect();
    for &n in &nexts {
        seen[n as usize] = 1;
    }
    nexts.sort_unstable();
    nexts
}

fn pass(
    from: &mut [Vec<u32>],
    to: &mut [i64],
    seen: &mut [u8],
    grid: &[Vec<u32>],
    start_pos: usize,
) {
    let mut pos = start_pos;
    loop {
        if from[pos].is_empty() {
            return;
        }
        let to_see = std::mem::take(&mut from[pos]);
        let nexts = expand(&to_see, seen, grid);
        for &n in &nexts {
            to[n as usize] = (pos + 1) as i64;
        }
        from[pos + 1] = nexts;
        pos += 1;
    }
}

fn build_double_grid(
    area: u32,
    grid: &[Vec<u32>],
    to_first: &mut [i64],
    to_second: &mut [i64],
) {
    let corners = find_corner(area, grid);

    let mut from_first: Vec<Vec<u32>> = vec![Vec::new(); area as usize + 1];
    let mut seen_first = vec![0u8; area as usize + 1];
    let mut from_second: Vec<Vec<u32>> = vec![Vec::new(); area as usize + 1];
    let mut seen_second = vec![0u8; area as usize + 1];

    let (ca, na) = corners[0].clone();
    let (cb, nb) = corners[1].clone();
    let (cc, nc) = corners[2].clone();

    seen_first[ca as usize] = 1;
    for &p in &na {
        seen_first[p as usize] = 1;
        to_first[p as usize] = 1;
    }
    from_first[0] = vec![ca];
    from_first[1] = na;
    to_first[ca as usize] = 0;

    pass(&mut from_first, to_first, &mut seen_first, grid, 1);

    let pb = to_first[cb as usize];
    let pc = to_first[cc as usize];
    let (c, n) = if pb <= pc { (cb, nb) } else { (cc, nc) };

    seen_second[c as usize] = 1;
    for &p in &n {
        seen_second[p as usize] = 1;
        to_second[p as usize] = 1;
    }
    from_second[0] = vec![c];
    from_second[1] = n;
    to_second[c as usize] = 0;
    pass(&mut from_second, to_second, &mut seen_second, grid, 1);
}

fn find_coords(is_test: bool, area: u32, grid: &[Vec<u32>]) -> (i64, i64) {
    let mut to_first = vec![0i64; area as usize + 1];
    let mut to_second = vec![0i64; area as usize + 1];
    build_double_grid(area, grid, &mut to_first, &mut to_second);

    let pa1 = to_first[1];
    let pa2 = to_first[2];
    let pb1 = to_second[1];
    let pb2 = to_second[2];

    let (x1, y1, x2, y2, goal): (i64, i64, i64, i64, usize) = if is_test {
        (11, 20, 10, 22, 7)
    } else {
        (47, 30, 29, 59, 2026)
    };

    let ss: [(i64, i64); 4] = [(1, 1), (1, -1), (-1, 1), (-1, -1)];
    let dx = x2 - x1;
    let dy = y2 - y1;

    let pick_signs = |target: i64| -> (i64, i64) {
        let mut found: Option<(i64, i64)> = None;
        for &(sx, sy) in &ss {
            if sx * dx + sy * dy == target {
                if found.is_some() {
                    panic!("signs not found (multiple matches)");
                }
                found = Some((sx, sy));
            }
        }
        match found {
            Some(s) => s,
            None => panic!("signs not found"),
        }
    };

    let (sax, say) = pick_signs(pa2 - pa1);
    let (sbx, sby) = pick_signs(pb2 - pb1);

    let da = sax * x1 + say * y1 - pa1;
    let db = sbx * x1 + sby * y1 - pb1;

    if !((sbx == -sax && sby == say) || (sbx == sax && sby == -say)) {
        panic!("the pairs don't match");
    }

    let dag = to_first[goal];
    let dbg = to_second[goal];

    // i64 >> 1 == arithmetic shift == Haskell's `div 2` for negatives.
    let (x, y) = if sax == sbx {
        (
            (sax * (da + db + dag + dbg)) >> 1,
            (say * (dag - dbg + da - db)) >> 1,
        )
    } else {
        (
            (sax * (dag - dbg + da - db)) >> 1,
            (say * (da + db + dag + dbg)) >> 1,
        )
    };
    (x, y)
}

fn main() {
    let path = env::args().nth(1).unwrap_or_else(|| "input.txt".to_string());
    let data = fs::read(&path).expect("read input");
    let mut grid: Vec<Vec<u32>> = vec![Vec::new(); GRID_SIZE];
    let mut gs = GridState { from: 0, to: 0, area: 0, to_from: true };
    for &w in &data {
        gs = grid_reader(&mut grid, gs, w);
    }
    let (x, y) = find_coords(false, gs.area, &grid);
    println!("{}, {}", x, y);
}