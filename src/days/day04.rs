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

fn test_pattern(barcode: &[u8], pattern: &[u8]) -> bool {
    println!(
        "testing pattern '{}' for barcode '{}'",
        std::str::from_utf8(pattern).unwrap(),
        std::str::from_utf8(barcode).unwrap()
    );
    let mut idx_pattern = 0;
    for b in barcode {
        if *b != b'?' && *b != pattern[idx_pattern] {
            return false;
        }
        idx_pattern += 1;
        idx_pattern %= pattern.len();
        // println!("idx_pattern {}", idx_pattern);
    }
    // println!("!!!match!!!");
    true
}

fn instruction_cost(barcode: &[u8]) -> usize {
    // println!("new barcode: {}", std::str::from_utf8(barcode).unwrap());
    // brute force: all combinations of distinct chars in each line until we have a match
    // complexity: 4k lines
    // each line: 6^8 variations max (6 colours, 8 positions)
    // since for those positions we have a non? we only have one choice, brute force wins
    // determine candidate chars
    let mut candidates: Vec<u8> = Vec::new();
    'outer: for b in barcode {
        if *b == b'?' {
            continue;
        }
        for c in &candidates {
            if *b == *c {
                continue 'outer;
            }
        }
        candidates.push(*b);
    }
    // println!("candidates: {}", std::str::from_utf8(&candidates).unwrap());
    let mut patterns: Vec<Vec<u8>> = Vec::new();
    patterns.push(Vec::new());
    let mut length = 0usize;
    loop {
        for i in 0..patterns.len() {
            if barcode[length] == b'?' {
                for c in candidates.iter().skip(1) {
                    let mut new_pattern = patterns[i].clone();
                    new_pattern.push(*c);
                    patterns.push(new_pattern);
                }
                if candidates.is_empty() {
                    patterns[i].push(b'b');
                } else {
                    patterns[i].push(candidates[0]);
                }
            } else {
                patterns[i].push(barcode[length]);
            }
        }
        for pattern in &patterns {
            if test_pattern(barcode, pattern) {
                return pattern.len();
            }
        }
        length += 1;
    }
}

pub fn part1(input: &str) -> usize {
    input
        .lines()
        .map(|line| instruction_cost(line.as_bytes()))
        .sum()
}

pub fn part2(input: &str) -> usize {
    let barcode: Vec<u8> = input
        .as_bytes()
        .iter()
        .filter(|c| **c != b'\n')
        .copied()
        .collect();
    instruction_cost(&barcode)
}

//Alternative for part 1
// idea: for each line
// - collect the set of unique chars (except ?)
// - all the distinct chars MUST be part of the pattern
// - start with the first char
//       - if it is NOT a ? use the char that matches and add it to the pattern
//       - if it is a ? try all chars in distinct set
// - iterate with rest of chars until all distinct chars are used at least once
// - if all distinct chars are used, try to repeat the pattern
// - if it doesn't yet match we can
// - a) extend the pattern by repeating a char from distinct set
// - b) set back to use other options for all combinations of ? (which we should try first because shortest pattern wins
