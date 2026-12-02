pub const INPUT: &str = include_str!("../../inputs/day02.txt");
pub const EXAMPLE: &str = include_str!("../../inputs/day02_example.txt");

pub fn run(mode: Option<&str>) {
    match mode {
        Some("example") => {
            println!("--- Day 02 (Example) ---");
            println!("Part 1: {}", part1(EXAMPLE));
            println!("Part 2: {}", part2(EXAMPLE));
        }
        Some("input") => {
            println!("--- Day 02 (Echter Input) ---");
            println!("Part 1: {}", part1(INPUT));
            println!("Part 2: {}", part2(INPUT));
        }
        _ => {
            println!("--- Day 02 ---");
            println!("Part 1 Answer: {}", part1(INPUT));
            println!("Part 2 Answer: {}\n", part2(INPUT));
        }
    }
}

/// Marks bytes that are not a colour letter.
const INVALID: u8 = u8::MAX;

/// Maps every byte to its colour index (r=0, o=1, y=2, g=3, b=4, v=5).
/// Built at compile time, so the hot loop is a single table load with no branching.
const COLOUR_INDEX: [u8; 256] = {
    let mut table = [INVALID; 256];
    table[b'r' as usize] = 0;
    table[b'o' as usize] = 1;
    table[b'y' as usize] = 2;
    table[b'g' as usize] = 3;
    table[b'b' as usize] = 4;
    table[b'v' as usize] = 5;
    table
};

#[inline]
fn colour_of(b: u8) -> usize {
    let index = COLOUR_INDEX[b as usize];
    assert!(index != INVALID, "invalid instruction");
    index as usize
}

/// Distance from colour `from` to the next waypoint of colour `to`.
/// Going to the same colour means a full lap of 6.
#[inline]
fn distance(from: usize, to: usize) -> usize {
    (to + 5 - from) % 6 + 1
}

pub fn part1(input: &str) -> i64 {
    let mut total = 0;
    let mut state = 0; // robot starts at red
    for &b in input.as_bytes() {
        let next = colour_of(b);
        total += distance(state, next) as i64;
        state = next;
    }
    total
}

pub fn part2(input: &str) -> usize {
    // count waypoints per colour
    let mut counts = [0usize; 6];
    for &b in input.as_bytes() {
        counts[colour_of(b)] += 1;
    }

    let mut remaining = input.len();
    let mut total = 0;
    let mut state = 0; // robot starts at red

    while remaining > 0 {
        // The furthest colour from `state` is the one just before it, walking backwards.
        // Starting at `state` itself covers the "same colour" case (distance 6).
        let mut next = state;
        while counts[next] == 0 {
            next = (next + 5) % 6;
        }

        // Use one instruction of this colour to move here...
        total += distance(state, next);
        counts[next] -= 1;
        // ...then every remaining instruction of this colour is a repeat, worth 6 each.
        total += counts[next] * 6;
        remaining -= counts[next] + 1;
        counts[next] = 0;

        state = next;
    }
    total
}
