use regex::Regex;
use std::sync::LazyLock;
pub const INPUT: &str = include_str!("../../inputs/day05.txt");
pub const EXAMPLE: &str = include_str!("../../inputs/day05_example.txt");
use std::collections::HashSet;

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

const PATTERNS: &[&str] = &[
    r"\[(?<digit>\d)\]",           // append
    r"\[\*(?<number>\d+)\]",       // multiply
    r"\[/(?<number>\d+)\]",        // divide
    r"\[(?<from>\d)->(?<to>\d)\]", // replace
    r"\[oct\]",                    // octalize
    r"\[bksp\]",                   // truncate
];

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

pub fn parse_commands(input: &str) -> Vec<Command> {
    static COMMAND_RES: LazyLock<Vec<Regex>> = LazyLock::new(|| {
        PATTERNS
            .iter()
            .map(|p| Regex::new(p).expect("Invalid individual Regex"))
            .collect()
    });
    input
        .split_whitespace()
        .map(|cmd_str| {
            if let Some(caps) = COMMAND_RES[0].captures(cmd_str) {
                return Command::AppendDigit {
                    digit: caps.name("digit").unwrap().as_str().parse().unwrap(),
                };
            }
            if let Some(caps) = COMMAND_RES[1].captures(cmd_str) {
                return Command::Multiply {
                    number: caps.name("number").unwrap().as_str().parse().unwrap(),
                };
            }
            if let Some(caps) = COMMAND_RES[2].captures(cmd_str) {
                return Command::Divide {
                    number: caps.name("number").unwrap().as_str().parse().unwrap(),
                };
            }
            if let Some(caps) = COMMAND_RES[3].captures(cmd_str) {
                return Command::Replace {
                    from: caps.name("from").unwrap().as_str().parse().unwrap(),
                    to: caps.name("to").unwrap().as_str().parse().unwrap(),
                };
            }
            if COMMAND_RES[4].is_match(cmd_str) {
                return Command::Octalize;
            }
            if COMMAND_RES[5].is_match(cmd_str) {
                return Command::TruncateDigit;
            }
            panic!("invalid patterns or invalid input");
        })
        .collect::<Vec<Command>>()
}

pub fn part1(input: &str) -> u64 {
    let commands = parse_commands(input);
    let mut unique_numbers: HashSet<u64> = HashSet::from([0]);
    for _ in 0..3 {
        let mut new_set: HashSet<u64> = HashSet::new();
        for num in unique_numbers.iter() {
            for cmd in &commands {
                new_set.insert(apply_command(*num, cmd));
            }
        }
        unique_numbers.extend(new_set);
    }
    // determine numbers reachable with 1 button press
    // then for those numbers with 1 button press continue pressing every possible second button and add those to a second set
    // then for the union of the first two sets press third button and add those reachable to the third set
    // then combine all sets
    // then compute the sum
    unique_numbers.iter().sum()
}

pub fn part2(input: &str) -> u64 {
    let commands = parse_commands(input);
    let mut unique_numbers: HashSet<u64> = HashSet::from([0]);
    loop {
        let mut found_one = false;
        let mut new_set: HashSet<u64> = HashSet::new();
        for num in unique_numbers.iter() {
            for cmd in &commands {
                let candidate = apply_command(*num, cmd);
                if candidate < 10000 && !unique_numbers.contains(&candidate) {
                    found_one = true;
                    new_set.insert(candidate);
                }
            }
        }
        unique_numbers.extend(new_set);
        if !found_one {
            break;
        }
    }
    // determine numbers reachable with 1 button press
    // then for those numbers with 1 button press continue pressing every possible second button and add those to a second set
    // then for the union of the first two sets press third button and add those reachable to the third set
    // then combine all sets
    // then compute the sum
    unique_numbers.iter().sum()
}
