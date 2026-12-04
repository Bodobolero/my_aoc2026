pub const INPUT: &str = include_str!("../../inputs/day04.txt");
pub const EXAMPLE: &str = include_str!("../../inputs/day04_example.txt");

pub fn run(mode: Option<&str>) {
    match mode {
        Some("example") => {
            println!("--- Day 04 (Example) ---");
            println!("Part 1: {}", part1(EXAMPLE));
            println!("Part 2: {}", part2(EXAMPLE));
        }
        Some("input") => {
            println!("--- Day 04 (Echter Input) ---");
            println!("Part 1: {}", part1(INPUT));
            println!("Part 2: {}", part2(INPUT));
        }
        _ => {
            println!("--- Day 04 ---");
            println!("Part 1 Answer: {}", part1(INPUT));
            println!("Part 2 Answer: {}\n", part2(INPUT));
        }
    }
}

pub fn part1(input: &str) -> usize {
    let mut slots = Vec::new();
    input
        .lines()
        .map(|line| shortest_period(line.as_bytes(), &mut slots))
        .sum()
}

/// A period `len` works iff every residue class (index mod `len`) sees at most
/// one distinct known colour. `slots` is reused across candidate lengths.
fn period_is_consistent(barcode: &[u8], len: usize, slots: &mut Vec<u8>) -> bool {
    slots.clear();
    slots.resize(len, b'?');
    for chunk in barcode.chunks(len) {
        for (slot, &b) in slots.iter_mut().zip(chunk) {
            if b == b'?' {
                continue;
            }
            if *slot == b'?' {
                *slot = b;
            } else if *slot != b {
                return false;
            }
        }
    }
    true
}

/// Smallest instruction length whose repetition matches `barcode`.
fn shortest_period(barcode: &[u8], slots: &mut Vec<u8>) -> usize {
    (1..=barcode.len())
        .find(|&len| period_is_consistent(barcode, len, slots))
        .unwrap_or(0)
}

pub fn part2(input: &str) -> usize {
    let barcode: Vec<u8> = input.lines().flat_map(str::bytes).collect();
    shortest_period(&barcode, &mut Vec::new())
}
