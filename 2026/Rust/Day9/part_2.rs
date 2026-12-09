use std::fs;
use std::process;

#[inline]
fn char_idx(c: u8) -> usize {
    match c {
        b'.' => 0,
        b'|' => 1,
        b'-' => 2,
        b'F' => 3,
        b'7' => 4,
        b'L' => 5,
        b'J' => 6,
        b'#' => 7,
        _ => 7,
    }
}

const M_PU: u8 = 0x1B;
const M_PD: u8 = 0x63;
const M_PL: u8 = 0xD3;
const M_PR: u8 = 0xAB;

const M_DU: u8 = 0xE5;
const M_DD: u8 = 0x9D;
const M_DL: u8 = 0x2D;
const M_DR: u8 = 0x55;

const M_FU: u8 = 0xE5;
const M_FD: u8 = 0x63;
const M_FL: u8 = 0xD3;
const M_FR: u8 = 0x55;

const M_SU: u8 = 0xE5;
const M_SD: u8 = 0x63;
const M_SL: u8 = 0x2D;
const M_SR: u8 = 0xAB;

const M_LU: u8 = 0x1B;
const M_LD: u8 = 0x9D;
const M_LL: u8 = 0xD3;
const M_LR: u8 = 0x55;

const M_JU: u8 = 0x1B;
const M_JD: u8 = 0x9D;
const M_JL: u8 = 0x2D;
const M_JR: u8 = 0xAB;

const SHAPE_CHARS: [u8; 6] = [b'|', b'-', b'F', b'7', b'L', b'J'];

const fn build_option_table() -> [u8; 4096] {
    let mut table = [0u8; 4096];
    let mut up = 0usize;
    while up < 8 {
        let mut down = 0usize;
        while down < 8 {
            let mut left = 0usize;
            while left < 8 {
                let mut right = 0usize;
                while right < 8 {
                    let idx = (up << 9) | (down << 6) | (left << 3) | right;
                    let mut mask = 0u8;

                    if ((M_PU >> up) & 1) == 1
                        && ((M_PD >> down) & 1) == 1
                        && ((M_PL >> left) & 1) == 1
                        && ((M_PR >> right) & 1) == 1
                    {
                        mask |= 1;
                    }
                    if ((M_DU >> up) & 1) == 1
                        && ((M_DD >> down) & 1) == 1
                        && ((M_DL >> left) & 1) == 1
                        && ((M_DR >> right) & 1) == 1
                    {
                        mask |= 2;
                    }
                    if ((M_FU >> up) & 1) == 1
                        && ((M_FD >> down) & 1) == 1
                        && ((M_FL >> left) & 1) == 1
                        && ((M_FR >> right) & 1) == 1
                    {
                        mask |= 4;
                    }
                    if ((M_SU >> up) & 1) == 1
                        && ((M_SD >> down) & 1) == 1
                        && ((M_SL >> left) & 1) == 1
                        && ((M_SR >> right) & 1) == 1
                    {
                        mask |= 8;
                    }
                    if ((M_LU >> up) & 1) == 1
                        && ((M_LD >> down) & 1) == 1
                        && ((M_LL >> left) & 1) == 1
                        && ((M_LR >> right) & 1) == 1
                    {
                        mask |= 16;
                    }
                    if ((M_JU >> up) & 1) == 1
                        && ((M_JD >> down) & 1) == 1
                        && ((M_JL >> left) & 1) == 1
                        && ((M_JR >> right) & 1) == 1
                    {
                        mask |= 32;
                    }

                    table[idx] = mask;
                    right += 1;
                }
                left += 1;
            }
            down += 1;
        }
        up += 1;
    }
    table
}

static OPTION_TABLE: [u8; 4096] = build_option_table();

fn get_options_mask(grid: &[Vec<u8>], x: usize, y: usize, height: usize, width: usize) -> u8 {
    let up = if y > 0 { char_idx(grid[y - 1][x]) } else { 7 };
    let down = if y + 1 < height {
        char_idx(grid[y + 1][x])
    } else {
        7
    };
    let left = if x > 0 { char_idx(grid[y][x - 1]) } else { 7 };
    let right = if x + 1 < width {
        char_idx(grid[y][x + 1])
    } else {
        7
    };

    OPTION_TABLE[(up << 9) | (down << 6) | (left << 3) | right]
}

fn next_location(
    grid: &[Vec<u8>],
    x: isize,
    y: isize,
    px: isize,
    py: isize,
) -> (isize, isize) {
    let mut nx = 0isize;
    let mut ny = 0isize;

    match grid[y as usize][x as usize] {
        b'|' => {
            if py == y - 1 {
                ny = y + 1;
                nx = x;
            } else if py == y + 1 {
                ny = y - 1;
                nx = x;
            }
        }
        b'-' => {
            if px == x - 1 {
                ny = y;
                nx = x + 1;
            } else if px == x + 1 {
                ny = y;
                nx = x - 1;
            }
        }
        b'F' => {
            if py == y + 1 {
                ny = y;
                nx = x + 1;
            } else if py == y {
                ny = y + 1;
                nx = x;
            }
        }
        b'7' => {
            if py == y + 1 {
                ny = y;
                nx = x - 1;
            } else if py == y {
                ny = y + 1;
                nx = x;
            }
        }
        b'L' => {
            if py == y - 1 {
                ny = y;
                nx = x + 1;
            } else if py == y {
                ny = y - 1;
                nx = x;
            }
        }
        b'J' => {
            if py == y - 1 {
                ny = y;
                nx = x - 1;
            } else if py == y {
                ny = y - 1;
                nx = x;
            }
        }
        _ => {}
    }

    (nx, ny)
}

fn check_complete(grid: &[Vec<u8>]) -> bool {
    let height = grid.len();
    let width = grid[0].len();
    let mut count = 0usize;

    for row in grid {
        for &c in row {
            if c == b'.' {
                return false;
            }
            if c == b'#' {
                continue;
            }
            count += 1;
        }
    }

    let mut x = 0isize;
    let mut y = 0isize;
    let mut px = 0isize;
    let mut py = 1isize;
    let mut verify_count = 0usize;
    let limit = count * 2 + 10;

    loop {
        let (nx, ny) = next_location(grid, x, y, px, py);
        if nx < 0 || nx >= width as isize || ny < 0 || ny >= height as isize {
            return false;
        }
        px = x;
        py = y;
        x = nx;
        y = ny;
        verify_count += 1;

        if x == 0 && y == 0 {
            break;
        }
        if verify_count > limit {
            return false;
        }
    }

    count == verify_count
}

fn creates_loop(grid: &[Vec<u8>], startx: usize, starty: usize) -> bool {
    let height = grid.len();
    let width = grid[0].len();
    let mut x = startx as isize;
    let mut y = starty as isize;

    let (mut px, mut py) = match grid[starty][startx] {
        b'|' => (x, y + 1),
        b'-' => (x + 1, y),
        b'F' => (x + 1, y),
        b'7' => (x, y + 1),
        b'L' => (x, y - 1),
        b'J' => (x, y - 1),
        _ => return false,
    };

    let limit = height * width * 2;
    let mut steps = 0usize;

    loop {
        let (nx, ny) = next_location(grid, x, y, px, py);
        if nx < 0 || nx >= width as isize || ny < 0 || ny >= height as isize {
            return false;
        }
        if nx == startx as isize && ny == starty as isize {
            return !check_complete(grid);
        }
        if grid[ny as usize][nx as usize] == b'.' {
            return false;
        }
        px = x;
        py = y;
        x = nx;
        y = ny;
        steps += 1;

        if steps > limit {
            return false;
        }
    }
}

fn update_grid(grid: &mut [Vec<u8>]) -> (bool, bool) {
    let mut updated = false;
    let height = grid.len();
    let width = grid[0].len();

    for y in 0..height {
        for x in 0..width {
            if grid[y][x] != b'.' {
                continue;
            }
            let mask = get_options_mask(grid, x, y, height, width);
            if mask == 0 {
                return (updated, false);
            }
            if mask.count_ones() == 1 {
                let bit_idx = mask.trailing_zeros() as usize;
                grid[y][x] = SHAPE_CHARS[bit_idx];
                updated = true;

                if (x != 0 || y != 0) && creates_loop(grid, x, y) {
                    return (updated, false);
                }
            }
        }
    }

    (updated, true)
}

fn calculate_ms(grid: &[Vec<u8>]) -> i64 {
    let mut total = 0i64;
    for (y, row) in grid.iter().enumerate() {
        for (x, &c) in row.iter().enumerate() {
            let v: i64 = match c {
                b'|' => 2,
                b'-' => 3,
                b'F' => 5,
                b'7' => 7,
                b'L' => 11,
                b'J' => 13,
                _ => continue,
            };
            let weight = ((y + 1) as i64) + (x as i64) * 1000;
            total += v * weight;
        }
    }
    total
}

fn create_grid(input: &[&str]) -> Vec<Vec<u8>> {
    input.iter().map(|line| line.as_bytes().to_vec()).collect()
}

fn copy_grid(grid: &[Vec<u8>]) -> Vec<Vec<u8>> {
    grid.iter().map(|row| row.clone()).collect()
}

fn complete_circuit(grid: &mut [Vec<u8>]) -> i64 {
    let mut updating = true;
    while updating {
        let (did_update, valid) = update_grid(grid);
        if !valid {
            return 0;
        }
        updating = did_update;
    }

    if check_complete(grid) {
        return calculate_ms(grid);
    }

    let height = grid.len();
    let width = grid[0].len();
    let mut attempted = false;

    for possibilities in 2..=6u32 {
        for y in 0..height {
            for x in 0..width {
                if grid[y][x] != b'.' {
                    continue;
                }
                let mask = get_options_mask(grid, x, y, height, width);
                if mask == 0 {
                    return 0;
                }
                if mask.count_ones() != possibilities {
                    continue;
                }
                for i in 0..6usize {
                    if (mask & (1u8 << i)) == 0 {
                        continue;
                    }
                    attempted = true;
                    let mut new_grid = copy_grid(grid);
                    new_grid[y][x] = SHAPE_CHARS[i];
                    let r = complete_circuit(&mut new_grid);
                    if r != 0 {
                        return r;
                    }
                }
                if attempted {
                    return 0;
                }
            }
        }
    }

    0
}

fn main() {
    let data = match fs::read_to_string("input.txt") {
        Ok(d) => d,
        Err(err) => {
            eprintln!("could not read input.txt: {err}");
            process::exit(1);
        }
    };

    let normalized = data.replace('\r', "");
    let lines: Vec<&str> = normalized
        .trim_end_matches('\n')
        .split('\n')
        .filter(|l| !l.is_empty())
        .collect();

    if lines.is_empty() {
        eprintln!("empty input");
        process::exit(1);
    }

    let mut grid = create_grid(&lines);
    let mut working = true;
    while working {
        let (did_update, _) = update_grid(&mut grid);
        working = did_update;
    }

    println!("{}", complete_circuit(&mut grid));
}