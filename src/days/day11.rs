pub const INPUT: &str = include_str!("../../inputs/day11.txt");
pub const EXAMPLE: &str = include_str!("../../inputs/day11_example.txt");

pub fn run(mode: Option<&str>) {
    match mode {
        Some("example") => {
            println!("--- Day 11 (Example) ---");
            println!("Part 1: {}", part1(EXAMPLE));
            println!("Part 2: {}", part2(EXAMPLE));
        }
        Some("input") => {
            println!("--- Day 11 (Echter Input) ---");
            println!("Part 1: {}", part1(INPUT));
            println!("Part 2: {}", part2(INPUT));
        }
        _ => {
            println!("--- Day 11 ---");
            println!("Part 1 Answer: {}", part1(INPUT));
            println!("Part 2 Answer: {}\n", part2(INPUT));
        }
    }
}

#[derive(Clone, Copy, Debug)]
pub enum Condition {
    None,
    Lower(i64),   // applies if acc < value
    Greater(i64), // applies if acc > value
}

/// Every instruction has the form `acc = delta + multiplier * acc`
/// (multiplier is 1 for `acc + X` and `X + acc`, -1 for `X - acc`).
#[derive(Clone, Copy, Debug)]
pub struct Instruction {
    pub multiplier: i64,
    pub delta: i64,
    pub cond: Condition,
}

impl Instruction {
    fn apply(&self, acc: i64) -> i64 {
        let holds = match self.cond {
            Condition::None => true,
            Condition::Lower(c) => acc < c,
            Condition::Greater(c) => acc > c,
        };
        if holds {
            self.delta + self.multiplier * acc
        } else {
            acc
        }
    }
}

pub fn parse(input: &str) -> Vec<Instruction> {
    input
        .lines()
        .map(|line| {
            let mut parts = line.split(' ');
            let operand1 = parts.nth(2).unwrap();
            let operator = parts.next().unwrap();
            let operand2 = parts.next().unwrap();

            let (delta, multiplier) = match (operator, operand1 == "acc") {
                ("+", true) => (operand2.parse().unwrap(), 1),     // acc + X
                ("+", false) => (operand1.parse().unwrap(), 1),    // X + acc
                ("-", true) => (-operand2.parse::<i64>().unwrap(), 1), // acc - X
                ("-", false) => (operand1.parse().unwrap(), -1),   // X - acc
                _ => panic!("unknown operator in line: {line}"),
            };

            let cond = match parts.nth(2) {
                None => Condition::None,
                Some(cmp) => {
                    let value = parts.next().unwrap().parse::<i64>().unwrap();
                    if cmp == "<" {
                        Condition::Lower(value)
                    } else {
                        Condition::Greater(value)
                    }
                }
            };

            Instruction {
                multiplier,
                delta,
                cond,
            }
        })
        .collect()
}

pub fn part1(input: &str) -> i64 {
    parse(input)
        .iter()
        .fold(2026, |acc, instruction| instruction.apply(acc))
}

/// Splits the preimage of [start, end] into two lists:
/// `unchanged` (x whose condition is false, so f(x) = x) and
/// `changed` (x whose condition is true, so f(x) = delta + multiplier * x).
/// Each list receives at most one interval per input interval, and both
/// stay sorted if the inputs are sorted and disjoint (`changed` is in
/// reverse order when multiplier == -1; see `part2`).
fn split_preimage(
    i: &Instruction,
    start: i64,
    end: i64,
    unchanged: &mut Vec<(i64, i64)>,
    changed: &mut Vec<(i64, i64)>,
) {
    let (a, b) = ((start - i.delta) / i.multiplier, (end - i.delta) / i.multiplier);
    let image = (a.min(b), a.max(b)); // x with f(x) in [start, end]

    match i.cond {
        Condition::None => changed.push(image),
        Condition::Lower(c) => {
            if end >= c {
                unchanged.push((start.max(c), end));
            }
            if image.0 < c {
                changed.push((image.0, image.1.min(c - 1)));
            }
        }
        Condition::Greater(c) => {
            if start <= c {
                unchanged.push((start, end.min(c)));
            }
            if image.1 > c {
                changed.push((image.0.max(c + 1), image.1));
            }
        }
    }
}

/// Merges two sorted, disjoint lists of intervals into `out`,
/// coalescing overlapping or adjacent intervals.
fn merge_sorted(a: &[(i64, i64)], b: &[(i64, i64)], out: &mut Vec<(i64, i64)>) {
    let (mut ia, mut ib) = (0, 0);
    while ia < a.len() || ib < b.len() {
        let next = if ib >= b.len() || (ia < a.len() && a[ia].0 <= b[ib].0) {
            ia += 1;
            a[ia - 1]
        } else {
            ib += 1;
            b[ib - 1]
        };
        match out.last_mut() {
            Some(last) if next.0 <= last.1 + 1 => last.1 = last.1.max(next.1),
            _ => out.push(next),
        }
    }
}

pub fn part2(input: &str) -> i64 {
    let instructions = parse(input);
    let mut results: Vec<(i64, i64)> = vec![(2026, 2026)];
    // Reused across iterations: no per-instruction allocation.
    let mut unchanged: Vec<(i64, i64)> = Vec::new();
    let mut changed: Vec<(i64, i64)> = Vec::new();

    for i in instructions.iter().rev() {
        unchanged.clear();
        changed.clear();
        for &(start, end) in &results {
            split_preimage(i, start, end, &mut unchanged, &mut changed);
        }
        // A negative multiplier reverses the order of the preimages.
        if i.multiplier < 0 {
            changed.reverse();
        }
        results.clear();
        merge_sorted(&unchanged, &changed, &mut results);
    }
    results.iter().map(|&(start, end)| end - start + 1).sum()
}

// idea to make it scalable: store intervals in results instead of individiual numbers
