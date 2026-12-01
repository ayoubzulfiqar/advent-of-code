use std::collections::HashSet;
use std::fs;

#[derive(Clone, Copy)]
enum Button {
    App(usize),
    Mult(usize),
    Div(usize),
    Sub(usize, usize),
    Oct,
    Bksp,
}

fn parse_buttons(text: &str) -> Vec<Button> {
    let mut out = Vec::new();
    for seg in text.split('[') {
        let Some(end) = seg.find(']') else { continue; };
        let s = seg[..end].trim();
        if s.is_empty() { continue; }
        if let Some(rest) = s.strip_prefix('*') {
            out.push(Button::Mult(rest.trim().parse().unwrap()));
        } else if let Some(rest) = s.strip_prefix('/') {
            out.push(Button::Div(rest.trim().parse().unwrap()));
        } else if s == "oct" {
            out.push(Button::Oct);
        } else if s == "bksp" {
            out.push(Button::Bksp);
        } else if let Some((a, b)) = s.split_once("->") {
            out.push(Button::Sub(a.trim().parse().unwrap(), b.trim().parse().unwrap()));
        } else {
            out.push(Button::App(s.parse().unwrap()));
        }
    }
    out
}

fn apply_button(btn: Button, y: usize) -> usize {
    match btn {
        Button::App(x) => 10 * y + x,
        Button::Mult(x) => x * y,
        Button::Div(x) => y / x,
        Button::Sub(x, repl) => {
            fn sub(c: usize, x: usize, repl: usize) -> usize { if c == x { repl } else { c } }
            if y < 10 { return sub(y, x, repl); }
            if y < 100 {
                let (q0, d0) = (y / 10, y % 10);
                return sub(d0, x, repl) + 10 * sub(q0, x, repl);
            }
            if y < 1000 {
                let (q0, d0) = (y / 10, y % 10);
                let (q1, d1) = (q0 / 10, q0 % 10);
                return sub(d0, x, repl) + 10 * sub(d1, x, repl) + 100 * sub(q1, x, repl);
            }
            if y < 10000 {
                let (q0, d0) = (y / 10, y % 10);
                let (q1, d1) = (q0 / 10, q0 % 10);
                let (q2, d2) = (q1 / 10, q1 % 10);
                return sub(d0, x, repl) + 10 * sub(d1, x, repl) + 100 * sub(d2, x, repl) + 1000 * sub(q2, x, repl);
            }
            panic!("{}", y);
        }
        Button::Oct => (0..5).map(|k| ((y >> (3 * k)) & 7) * 10usize.pow(k as u32)).sum(),
        Button::Bksp => y / 10,
    }
}

fn all_threes(buttons: &[Button]) -> Vec<usize> {
    let mut nums = vec![0usize];
    for _ in 0..3 {
        let mut next = Vec::new();
        for &b in buttons {
            for &n in &nums {
                next.push(apply_button(b, n));
            }
        }
        nums = next;
    }
    nums
}

fn main() {
    let text = fs::read_to_string("input.txt").unwrap();
    let buttons = parse_buttons(&text);
    let nums = all_threes(&buttons);
    let set: HashSet<usize> = nums.into_iter().collect();
    let res: usize = set.iter().sum();
    println!("result = {}", res);
}
