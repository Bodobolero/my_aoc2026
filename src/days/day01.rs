use itertools::Itertools;

pub const INPUT: &str = include_str!("../../inputs/day01.txt");
pub const EXAMPLE: &str = include_str!("../../inputs/day01_example.txt");

pub fn run(mode: Option<&str>) {
    match mode {
        Some("example") => {
            println!("--- Day 01 (Example) ---");
            println!("Part 1: {}", part1(EXAMPLE));
            println!("Part 2: {}", part2(EXAMPLE));
        }
        Some("input") => {
            println!("--- Day 01 (Echter Input) ---");
            println!("Part 1: {}", part1(INPUT));
            println!("Part 2: {}", part2(INPUT));
        }
        _ => {
            println!("--- Day 01 ---");
            println!("Part 1 Answer: {}", part1(INPUT));
            println!("Part 2 Answer: {}\n", part2(INPUT));
        }
    }
}

pub fn part1(input: &str) -> usize {
    let counts = count_occurrences(input);
    counts
        .iter()
        .enumerate()
        .filter(|&(_, &count)| count > 0)
        .k_largest_by_key(3, |&(_, &count)| count)
        .map(|(value, _)| value)
        .product()
}

pub fn part2(input: &str) -> usize {
    let counts = count_occurrences(input);
    counts
        .iter()
        .enumerate()
        .filter(|&(_, &count)| count > 0)
        .k_smallest_by_key(3, |&(_, &count)| count)
        .map(|(value, _)| value)
        .product()
}

/// Counts how often each value (0..1000) occurs.
/// `u16` is enough for the puzzle input (at most 1977 lines).
fn count_occurrences(input: &str) -> [u16; 1000] {
    let mut counts = [0u16; 1000];
    let mut value = 0usize;
    let mut in_number = false;
    for &b in input.as_bytes() {
        match b {
            b'0'..=b'9' => {
                value = value * 10 + (b - b'0') as usize;
                in_number = true;
            }
            _ if in_number => {
                counts[value] += 1;
                value = 0;
                in_number = false;
            }
            _ => {}
        }
    }
    if in_number {
        counts[value] += 1;
    }
    counts
}
