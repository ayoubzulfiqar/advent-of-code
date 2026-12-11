use num_bigint::BigInt;
use std::fs;

#[derive(Clone)]
struct Part1Instruction {
    add: bool,
    x: BigInt,
    cond: Option<char>,
    y: BigInt,
}

fn part1_timer<T: std::fmt::Display>(name: &str, f: impl FnOnce() -> T) -> T {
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

fn part1_read_input() -> Vec<Part1Instruction> {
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

        program.push(Part1Instruction {
            add,
            x,
            cond,
            y,
        });
    }

    program
}

fn part1_solve(data: Vec<Part1Instruction>) -> BigInt {
    let mut acc = BigInt::from(2026);

    for ins in data.iter() {
        let skip = match ins.cond {
            Some('<') => !(acc < ins.y),
            Some('>') => !(acc > ins.y),
            None => false,
        };

        if skip {
            continue;
        }

        acc = if ins.add {
            acc.clone() + ins.x.clone()
        } else {
            ins.x.clone() - acc.clone()
        };
    }

    acc
}

fn part1_main() {
    let input_data = part1_read_input();

    part1_timer("part_1", || part1_solve(input_data));
}

fn main() {
    part1_main();
}