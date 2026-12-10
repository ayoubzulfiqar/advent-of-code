use std::collections::{HashMap, HashSet, VecDeque};
use std::env;
use std::fs;

type Coord = (i32, i32);
type GridMap = HashMap<Coord, u8>;
type DistMap = HashMap<Coord, i64>;

const DIRS: [Coord; 4] = [(1, 0), (-1, 0), (0, 1), (0, -1)];

pub fn solve_part_one(input: &str) -> i64 {
    solve(input, solve_block_1)
}

fn solve<F>(input: &str, mut solve_block: F) -> i64
where
    F: FnMut(&str) -> i64,
{
    let normalized = input.replace("\r\n", "\n");
    let trimmed = normalized.trim();
    if trimmed.is_empty() {
        return 0;
    }

    let mut res: i64 = 1;
    for block in trimmed.split("\n\n") {
        if block.trim().is_empty() {
            continue;
        }
        res *= solve_block(block);
    }
    res
}

fn solve_block_1(block: &str) -> i64 {
    let grid = parse_grid(block);
    let area_dists = area_distances(&grid);
    let robots = find_robots(&grid);

    let mut total: i64 = 0;
    let count = robots.len().min(area_dists.len());
    for i in 0..count {
        if let Some(&d) = area_dists[i].get(&robots[i]) {
            total += d;
        }
    }
    total
}

fn find_robots(grid: &GridMap) -> Vec<Coord> {
    get_all(grid, b'@')
}

fn area_distances(grid: &GridMap) -> Vec<DistMap> {
    get_all(grid, b'S')
        .into_iter()
        .map(|pos| bfs_dist(grid, pos))
        .collect()
}

// Finds all occurrences of ch in grid in horizontally ascending order (by x).
fn get_all(grid: &GridMap, ch: u8) -> Vec<Coord> {
    let mut matches: Vec<Coord> = grid
        .iter()
        .filter_map(|(&pos, &val)| if val == ch { Some(pos) } else { None })
        .collect();
    matches.sort_by_key(|p| p.0);
    matches
}

// Precomputes shortest distances from start to every accessible position in grid.
fn bfs_dist(grid: &GridMap, start: Coord) -> DistMap {
    let mut queue: VecDeque<(Coord, i64)> = VecDeque::new();
    let mut seen: HashSet<Coord> = HashSet::new();
    let mut res: DistMap = HashMap::new();

    queue.push_back((start, 0));
    while let Some((pos, dist)) = queue.pop_front() {
        if !seen.insert(pos) {
            continue;
        }
        res.insert(pos, dist);

        for (dx, dy) in DIRS {
            let next: Coord = (pos.0 + dx, pos.1 + dy);
            let cell = *grid.get(&next).unwrap_or(&b'#');
            if cell != b'#' && !seen.contains(&next) {
                queue.push_back((next, dist + 1));
            }
        }
    }
    res
}

fn parse_grid(block: &str) -> GridMap {
    let lines: Vec<&str> = block.split('\n').filter(|line| !line.is_empty()).collect();
    let crow = lines.len();
    let ccol = if crow > 0 { lines[0].len() } else { 0 };
    let mut res: GridMap = HashMap::with_capacity(crow * ccol);

    for (irow, line) in lines.iter().enumerate() {
        let bytes = line.as_bytes();
        for (icol, &ch) in bytes.iter().enumerate().take(ccol) {
            res.insert((icol as i32, irow as i32), ch);
        }
    }
    res
}

fn main() {
    let args: Vec<String> = env::args().collect();
    let path = if args.len() > 1 { &args[1] } else { "input.txt" };
    let input = fs::read_to_string(path).unwrap_or_else(|err| {
        eprintln!("error reading {}: {}", path, err);
        std::process::exit(1);
    });
    println!("{}", solve_part_one(&input));
}