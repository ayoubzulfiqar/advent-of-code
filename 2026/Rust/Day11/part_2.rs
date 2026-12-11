use num_bigint::BigInt;
use std::fs;

#[derive(Clone)]
struct Part2Instruction {
    add: bool,
    x: BigInt,
    cond: Option<char>,
    y: BigInt,
}

fn part2_timer<T: std::fmt::Display>(name: &str, f: impl FnOnce() -> T) -> T {
    let start = std::time::Instant::now();
    let result = f();
    let duration = start.elapsed().as_secs_f64();

    println!("[{}] Result: {}", name, result);

    let time_units = [
        ("ns", 1e-6, 1e9),
        ("us", 1e-3, 1e6),
        ("ms", 1.0, 1e3),
        ("s", f64::INFINITY, 1.0),
    ];

    for (unit, threshold, multiplier) in time_units.iter() {
        if duration < *threshold {
            println!(
                "[{}] Time: {:.4} {}",
                name,
                duration * *multiplier,
                unit
            );
            break;
        }
    }

    result
}

fn part2_read_input() -> Vec<Part2Instruction> {
    let content = fs::read_to_string("input.txt").expect("failed to read input.txt");

    let mut program = Vec::new();

    for raw_line in content.trim().lines() {
        let line = raw_line.trim();
        if line.is_empty() {
            continue;
        }

        let parts: Vec<&str> = line.split_whitespace().collect();

        let add = parts[2] == "acc";

        let x_str = if add { parts[4] } else { parts[2] };

        let x: BigInt = x_str.parse().expect("invalid integer");

        let mut cond = None;
        let mut y = BigInt::from(0);

        if parts.len() > 5 {
            cond = parts[7].chars().next();
            y = parts[8].parse().expect("invalid integer");
        }

        program.push(Part2Instruction {
            add,
            x,
            cond,
            y,
        });
    }

    program
}

fn part2_max_big(a: &BigInt, b: &BigInt) -> BigInt {
    if a.cmp(b).is_ge() {
        a.clone()
    } else {
        b.clone()
    }
}

fn part2_min_big(a: &BigInt, b: &BigInt) -> BigInt {
    if a.cmp(b).is_le() {
        a.clone()
    } else {
        b.clone()
    }
}

fn part2_merge_ranges(ranges: Vec<(BigInt, BigInt)>) -> Vec<(BigInt, BigInt)> {
    let mut sorted = ranges;

    sorted.sort_by(|a, b| {
        a.0.cmp(&b.0)
            .then_with(|| a.1.cmp(&b.1))
    });

    let mut merged: Vec<(BigInt, BigInt)> = Vec::new();
    let one = BigInt::from(1);

    for (a, b) in sorted {
        let len = merged.len();

        if len > 0 {
            let limit = merged[len - 1].1.clone() + one.clone();

            if a.cmp(&limit).is_le() {
                if b.cmp(&merged[len - 1].1).is_gt() {
                    merged[len - 1].1 = b;
                }
                continue;
            }
        }

        merged.push((a, b));
    }

    merged
}

fn part2_solve(data: Vec<Part2Instruction>) -> BigInt {
    let bound: BigInt = "1000000000000000000000000000000"
        .parse()
        .expect("invalid bound");

    let one = BigInt::from(1);

    let mut ranges: Vec<(BigInt, BigInt)> = vec![(
        BigInt::from(2026),
        BigInt::from(2026),
    )];

    for ins in data.iter().rev() {
        let mut lo_c = BigInt::from(0) - bound.clone();
        let mut hi_c = bound.clone();

        if let Some('<') = ins.cond {
            hi_c = ins.y.clone() - one.clone();
        } else if let Some('>') = ins.cond {
            lo_c = ins.y.clone() + one.clone();
        }

        let mut found: Vec<(BigInt, BigInt)> = Vec::new();

        for (a, b) in ranges.iter() {
            let (pa, pb) = if ins.add {
                (
                    a.clone() - ins.x.clone(),
                    b.clone() - ins.x.clone(),
                )
            } else {
                (
                    ins.x.clone() - b.clone(),
                    ins.x.clone() - a.clone(),
                )
            };

            let lo = part2_max_big(&pa, &lo_c);
            let hi = part2_min_big(&pb, &hi_c);

            if lo.cmp(&hi).is_le() {
                found.push((lo, hi));
            }

            if let Some('<') = ins.cond {
                let lo2 = part2_max_big(a, &ins.y);
                if lo2.cmp(b).is_le() {
                    found.push((lo2, b.clone()));
                }
            }

            if let Some('>') = ins.cond {
                let hi2 = part2_min_big(b, &ins.y);
                if a.cmp(&hi2).is_le() {
                    found.push((a.clone(), hi2));
                }
            }
        }

        ranges = part2_merge_ranges(found);
    }

    let mut total = BigInt::from(0);

    for (a, b) in ranges {
        let size = b - a;
        let size = size + one.clone();
        total = total + size;
    }

    total
}

fn part2_main() {
    let input_data = part2_read_input();

    part2_timer("part_2", || part2_solve(input_data));
}

fn main() {
    part2_main();
}