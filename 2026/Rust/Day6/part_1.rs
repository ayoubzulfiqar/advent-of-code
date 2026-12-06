// Rust port of Day6.solve1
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
            ns.sort_unstable(); // IntSet.toList order
            cs.push((p, ns));
        }
    }
    panic!("no corner found (only {})", cs.len());
}

/// Union neighbors of `to_see`, drop already-seen nodes, mark them seen, sort.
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

fn find_middle(area: u32, grid: &[Vec<u32>]) -> u32 {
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
    }
    from_first[0] = vec![ca];
    from_first[1] = na.clone();

    // --- first_pass ---
    let mut first_diag = Vec::new();
    let mut pos = 0usize;
    let mut c = 0u32;
    let mut n: Vec<u32> = Vec::new();

    let mut p = 1usize;
    loop {
        let to_see = &from_first[p];
        if to_see.is_empty() {
            panic!("firstPass: empty frontier at {}", p);
        }
        if to_see.contains(&cb) {
            first_diag = to_see.clone();
            pos = p;
            c = cb;
            n = nb.clone();
            break;
        }
        if to_see.contains(&cc) {
            first_diag = to_see.clone();
            pos = p;
            c = cc;
            n = nc.clone();
            break;
        }
        let to_see = std::mem::take(&mut from_first[p]);
        let nexts = expand(&to_see, &mut seen_first, grid);
        from_first[p + 1] = nexts;
        p += 1;
    }

    // --- second_pass ---
    from_second[0] = vec![c];
    seen_second[c as usize] = 1;
    for &p in &n {
        seen_second[p as usize] = 1;
    }
    from_second[1] = n.clone();

    let goal = pos;
    let mut second_diag: Vec<u32>;
    let mut p = 1usize;
    loop {
        if p == goal {
            second_diag = std::mem::take(&mut from_second[p]);
            break;
        }
        if from_second[p].is_empty() {
            panic!("secondPass: empty frontier at {}, goal={}", p, goal);
        }
        let to_see = std::mem::take(&mut from_second[p]);
        let nexts = expand(&to_see, &mut seen_second, grid);
        from_second[p + 1] = nexts;
        p += 1;
    }

    let mut matches = first_diag.iter().filter(|n| second_diag.contains(n));
    match (matches.next(), matches.next()) {
        (Some(&a), None) => a,
        _ => panic!("intersect doesn't have exactly one member"),
    }
}

fn main() {
    let path = env::args().nth(1).unwrap_or_else(|| "input.txt".to_string());
    let data = fs::read(&path).expect("read input");
    let mut grid: Vec<Vec<u32>> = vec![Vec::new(); GRID_SIZE];
    let mut gs = GridState { from: 0, to: 0, area: 0, to_from: true };
    for &w in &data {
        gs = grid_reader(&mut grid, gs, w);
    }
    println!("{}", find_middle(gs.area, &grid));
}