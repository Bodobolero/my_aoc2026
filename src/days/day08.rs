pub const INPUT: &str = include_str!("../../inputs/day08.txt");
pub const EXAMPLE: &str = include_str!("../../inputs/day08_example.txt");

pub fn run(mode: Option<&str>) {
    match mode {
        Some("example") => {
            println!("--- Day 08 (Example) ---");
            println!("Part 1: {}", part1(EXAMPLE));
            println!("Part 2: {}", part2(EXAMPLE));
        }
        Some("input") => {
            println!("--- Day 08 (Echter Input) ---");
            println!("Part 1: {}", part1(INPUT));
            println!("Part 2: {}", part2(INPUT));
        }
        _ => {
            println!("--- Day 08 ---");
            println!("Part 1 Answer: {}", part1(INPUT));
            println!("Part 2 Answer: {}\n", part2(INPUT));
        }
    }
}

/// Maps position `p` of the extended string back to an index in the seed.
///
/// Step `n` appends a block of `n` letters starting at `T(n-1) + len`,
/// where `T(n) = n(n+1)/2`. Offset `j` in that block copies source index `2n-2-j`.
/// Repeat until the position falls inside the seed.
fn source_index(mut p: u64, len: u64) -> usize {
    while p >= len {
        let q = p - len;
        // m = largest integer with T(m) <= q, found via integer sqrt
        let m = ((8 * q + 1).isqrt() - 1) / 2;
        let j = q - m * (m + 1) / 2;
        p = 2 * m - j;
    }
    p as usize
}

pub fn common(input: &str, base: u64) -> String {
    let mut lines = input.lines();
    let seed = lines.next().unwrap().split(' ').nth(1).unwrap().as_bytes();
    let start: u64 = lines
        .next()
        .unwrap()
        .split(' ')
        .nth(2)
        .unwrap()
        .parse()
        .unwrap();
    let length: u64 = lines
        .next()
        .unwrap()
        .split(' ')
        .nth(2)
        .unwrap()
        .parse()
        .unwrap();
    let len = seed.len() as u64;
    let first = base + start - 1;
    (first..first + length)
        .map(|pos| seed[source_index(pos, len)] as char)
        .collect()
}

pub fn part1(input: &str) -> String {
    common(input, 0)
}

pub fn part2(input: &str) -> String {
    common(input, 100_000_000_000_000)
}
