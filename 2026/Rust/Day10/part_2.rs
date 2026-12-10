use std::cmp::Ordering;
use std::collections::{BinaryHeap, HashMap, HashSet, VecDeque};
use std::env;
use std::fs;

type Coord = (i32, i32);
type GridMap = HashMap<Coord, u8>;
type DistMap = HashMap<Coord, i64>;

const DIRS: [Coord; 4] = [(1, 0), (-1, 0), (0, 1), (0, -1)];

pub fn solve_part_two(input: &str) -> i64 {
    solve(input, solve_block_2)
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

#[derive(Eq, PartialEq)]
struct AStarNode {
    f_score: i64,
    dist: i64,
    positions: Vec<Coord>,
}

impl Ord for AStarNode {
    fn cmp(&self, other: &Self) -> Ordering {
        // Min-heap behavior: lower f_score has higher priority.
        other
            .f_score
            .cmp(&self.f_score)
            .then_with(|| other.dist.cmp(&self.dist))
    }
}

impl PartialOrd for AStarNode {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

fn state_key(positions: &[Coord]) -> String {
    let mut out = String::with_capacity(positions.len() * 8);
    for (x, y) in positions {
        out.push_str(&format!("{},{};", x, y));
    }
    out
}

fn solve_block_2(block: &str) -> i64 {
    // A* search over simultaneous robot positions.
    let grid = parse_grid(block);
    let robots = find_robots(&grid);
    let area_dists = area_distances(&grid);

    let heuristic = |positions: &[Coord]| -> i64 {
        let mut best: i64 = 0;
        let count = positions.len().min(area_dists.len());
        for i in 0..count {
            if let Some(&d) = area_dists[i].get(&positions[i]) {
                if d > best {
                    best = d;
                }
            }
        }
        best
    };

    let mut open_set: BinaryHeap<AStarNode> = BinaryHeap::new();
    let mut seen: HashSet<String> = HashSet::new();

    let start_positions = robots.clone();
    let start_h = heuristic(&start_positions);
    open_set.push(AStarNode {
        f_score: start_h,
        dist: 0,
        positions: start_positions,
    });

    while let Some(current) = open_set.pop() {
        let k = state_key(&current.positions);
        if !seen.insert(k) {
            continue;
        }

        if current.positions.iter().all(|pos| grid.get(pos) == Some(&b'S')) {
            return current.dist;
        }

        for (dx, dy) in DIRS {
            let next_positions: Vec<Coord> = current
                .positions
                .iter()
                .map(|&(x, y)| {
                    let candidate: Coord = (x + dx, y + dy);
                    let cell = *grid.get(&candidate).unwrap_or(&b'#');
                    if cell != b'#' {
                        candidate
                    } else {
                        (x, y)
                    }
                })
                .collect();

            if !seen.contains(&state_key(&next_positions)) {
                let next_dist = current.dist + 1;
                let f_score = next_dist + heuristic(&next_positions);
                open_set.push(AStarNode {
                    f_score,
                    dist: next_dist,
                    positions: next_positions,
                });
            }
        }
    }

    panic!("no valid path found");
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

fn get_all(grid: &GridMap, ch: u8) -> Vec<Coord> {
    let mut matches: Vec<Coord> = grid
        .iter()
        .filter_map(|(&pos, &val)| if val == ch { Some(pos) } else { None })
        .collect();
    matches.sort_by_key(|p| p.0);
    matches
}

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
    println!("{}", solve_part_two(&input));
}