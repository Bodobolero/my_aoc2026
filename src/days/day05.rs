use bitvec::vec::BitVec;
use std::collections::HashSet;

pub const INPUT: &str = include_str!("../../inputs/day05.txt");
pub const EXAMPLE: &str = include_str!("../../inputs/day05_example.txt");

pub fn run(mode: Option<&str>) {
    match mode {
        Some("example") => {
            println!("--- Day 05 (Example) ---");
            println!("Part 1: {}", part1(EXAMPLE));
            println!("Part 2: {}", part2(EXAMPLE));
        }
        Some("input") => {
            println!("--- Day 05 (Echter Input) ---");
            println!("Part 1: {}", part1(INPUT));
            println!("Part 2: {}", part2(INPUT));
        }
        _ => {
            println!("--- Day 05 ---");
            println!("Part 1 Answer: {}", part1(INPUT));
            println!("Part 2 Answer: {}\n", part2(INPUT));
        }
    }
}

#[derive(Debug)]
pub enum Command {
    AppendDigit { digit: u64 },
    Multiply { number: u64 },
    Divide { number: u64 },
    Replace { from: u64, to: u64 },
    Octalize,
    TruncateDigit,
}

fn replace_digit_u64(mut n: u64, from: u64, to: u64) -> Option<u64> {
    if n == 0 {
        return Some(if from == 0 { to } else { 0 });
    }

    let mut result: u64 = 0;
    let mut place: u64 = 1;

    while n > 0 {
        let mut digit = n % 10;
        if digit == from {
            digit = to;
        }

        let term = digit.checked_mul(place)?;
        result = result.checked_add(term)?;

        n /= 10;
        if n > 0 {
            place = place.checked_mul(10)?;
        }
    }

    Some(result)
}

fn to_octal_digits_u64(mut n: u64) -> Option<u64> {
    let mut result: u64 = 0;
    let mut place: u64 = 1;

    while n > 0 {
        // Extract the lowest base-8 digit (equivalent to `n % 8`)
        let rem = n & 7;

        let term = rem.checked_mul(place)?;
        result = result.checked_add(term)?;

        // Advance to the next base-8 digit (equivalent to `n /= 8`)
        n >>= 3;
        if n > 0 {
            place = place.checked_mul(10)?;
        }
    }

    Some(result)
}

pub fn apply_command(old: u64, command: &Command) -> u64 {
    match command {
        Command::AppendDigit { digit } => {
            if old == 0 {
                *digit
            } else {
                old * 10 + digit
            }
        }
        Command::Multiply { number } => old * number,
        Command::Divide { number } => old / number,
        Command::Replace { from, to } => replace_digit_u64(old, *from, *to).unwrap(),
        Command::Octalize => to_octal_digits_u64(old).unwrap(),
        Command::TruncateDigit => old / 10,
    }
}

/// Parses one bracketed token such as `[7]`, `[*9]`, `[/2]`, `[1->9]`, `[oct]`, `[bksp]`.
fn parse_command(token: &str) -> Option<Command> {
    let body = token.strip_prefix('[')?.strip_suffix(']')?;
    match body {
        "oct" => Some(Command::Octalize),
        "bksp" => Some(Command::TruncateDigit),
        _ => {
            if let Some(n) = body.strip_prefix('*') {
                Some(Command::Multiply { number: n.parse().ok()? })
            } else if let Some(n) = body.strip_prefix('/') {
                Some(Command::Divide { number: n.parse().ok()? })
            } else if let Some((from, to)) = body.split_once("->") {
                Some(Command::Replace {
                    from: from.parse().ok()?,
                    to: to.parse().ok()?,
                })
            } else if let [d @ b'0'..=b'9'] = body.as_bytes() {
                Some(Command::AppendDigit {
                    digit: u64::from(d - b'0'),
                })
            } else {
                None
            }
        }
    }
}

pub fn parse_commands(input: &str) -> Vec<Command> {
    input
        .split_whitespace()
        .map(|token| parse_command(token).unwrap_or_else(|| panic!("invalid token: {token}")))
        .collect()
}

/// Sums every value reachable from 0 within `max_presses` button presses,
/// discarding values `>= bound`. Breadth-first: each value is expanded once.
fn reachable_sum(commands: &[Command], bound: u64, max_presses: usize) -> u64 {
    let mut seen = HashSet::from([0]);
    let mut frontier = vec![0];

    for _ in 0..max_presses {
        frontier = frontier
            .iter()
            .flat_map(|&n| commands.iter().map(move |cmd| apply_command(n, cmd)))
            .filter(|&n| n < bound && seen.insert(n))
            .collect();

        if frontier.is_empty() {
            break;
        }
    }

    seen.iter().sum()
}

pub fn part1(input: &str) -> u64 {
    reachable_sum(&parse_commands(input), u64::MAX, 3)
}

/// Same search as `reachable_sum` for a known bound, using one bit per value.
fn reachable_sum_bitset(commands: &[Command], bound: usize) -> u64 {
    let mut seen: BitVec = BitVec::repeat(false, bound);
    seen.set(0, true);
    let mut frontier = vec![0];

    while !frontier.is_empty() {
        frontier = frontier
            .iter()
            .flat_map(|&n| commands.iter().map(move |cmd| apply_command(n, cmd)))
            .filter(|&n| (n as usize) < bound && !seen.replace(n as usize, true))
            .collect();
    }

    seen.iter_ones().map(|i| i as u64).sum()
}

pub fn part2(input: &str) -> u64 {
    reachable_sum_bitset(&parse_commands(input), 10_000)
}
