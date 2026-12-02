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

#[derive(Clone, Copy)]
pub enum Waypoint {
    Red = 0,
    Orange = 1,
    Yellow = 2,
    Green = 3,
    Blue = 4,
    Violet = 5,
}

fn byte_to_waypoint(b: u8) -> Waypoint {
    match b {
        b'r' => Waypoint::Red,
        b'o' => Waypoint::Orange,
        b'y' => Waypoint::Yellow,
        b'g' => Waypoint::Green,
        b'b' => Waypoint::Blue,
        b'v' => Waypoint::Violet,
        _ => panic!("invalid instruction"),
    }
}

pub fn part1(input: &str) -> i64 {
    // state machine is two dimensional array, if you are at position i and your target is position j then you go
    // x steps
    let states = [
        [6, 1, 2, 3, 4, 5],
        [5, 6, 1, 2, 3, 4],
        [4, 5, 6, 1, 2, 3],
        [3, 4, 5, 6, 1, 2],
        [2, 3, 4, 5, 6, 1],
        [1, 2, 3, 4, 5, 6],
    ];

    let mut distance = 0;
    let mut state = Waypoint::Red;
    for byte in input.as_bytes().iter() {
        let nextstate = byte_to_waypoint(*byte);
        distance += states[state as usize][nextstate as usize];
        state = nextstate;
    }
    distance
}

pub fn part2(input: &str) -> usize {
    let mut distance = 0;
    // count waypoints per color
    let mut occurrences = [0usize; 6];
    for byte in input.as_bytes().iter() {
        let wp = byte_to_waypoint(*byte);
        occurrences[wp as usize] += 1;
    }
    println!("{:?}", occurrences);
    let mut state = 0usize;

    let states = [
        [6, 1, 2, 3, 4, 5],
        [5, 6, 1, 2, 3, 4],
        [4, 5, 6, 1, 2, 3],
        [3, 4, 5, 6, 1, 2],
        [2, 3, 4, 5, 6, 1],
        [1, 2, 3, 4, 5, 6],
    ];

    // until all colors are empty
    loop {
        if occurrences.iter().sum::<usize>() == 0 {
            break;
        }
        let mut new_state = state as i32;
        while occurrences[new_state as usize] == 0 {
            new_state -= 1;
            if new_state < 0 {
                new_state = 5;
            }
        }
        distance += states[state][new_state as usize];
        state = new_state as usize;
        occurrences[state] -= 1;
        // multiply distance times count and add to distance
        distance += occurrences[state] * 6;
        // set color count to 0
        occurrences[state] = 0;
    }
    distance
}
