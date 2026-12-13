pub const INPUT: &str = include_str!("../../inputs/day09.txt");
pub const EXAMPLE: &str = include_str!("../../inputs/day09_example.txt");

pub fn run(mode: Option<&str>) {
    match mode {
        Some("example") => {
            println!("--- Day 09 (Example) ---");
            println!("Part 1: {}", part1(EXAMPLE));
            println!("Part 2: {}", part2(EXAMPLE));
        }
        Some("input") => {
            println!("--- Day 09 (Echter Input) ---");
            println!("Part 1: {}", part1(INPUT));
            println!("Part 2: {}", part2(INPUT));
        }
        _ => {
            println!("--- Day 09 ---");
            println!("Part 1 Answer: {}", part1(INPUT));
            println!("Part 2 Answer: {}\n", part2(INPUT));
        }
    }
}

#[derive(Clone, Copy)]
pub struct Connector {
    left: bool,
    top: bool,
    right: bool,
    bottom: bool,
}

const CONNECTORS: [Connector; 256] = {
    let mut connectors = [Connector {
        top: false,
        bottom: false,
        left: false,
        right: false,
    }; 256];
    // connectors[b'#' as usize] = Connector {
    //     left: false,
    //     top: false,
    //     right: false,
    //     bottom: false,
    // };
    connectors[b'|' as usize] = Connector {
        left: false,
        top: true,
        right: false,
        bottom: true,
    };
    connectors[b'-' as usize] = Connector {
        left: true,
        top: false,
        right: true,
        bottom: false,
    };
    connectors[b'F' as usize] = Connector {
        left: false,
        top: false,
        right: true,
        bottom: true,
    };
    connectors[b'7' as usize] = Connector {
        left: true,
        top: false,
        right: false,
        bottom: true,
    };
    connectors[b'L' as usize] = Connector {
        left: false,
        top: true,
        right: true,
        bottom: false,
    };
    connectors[b'J' as usize] = Connector {
        left: true,
        top: true,
        right: false,
        bottom: false,
    };
    connectors[b'.' as usize] = Connector {
        left: true,
        top: true,
        right: true,
        bottom: true,
    };
    connectors
};

pub fn print(slices: &Vec<Vec<u8>>) {
    println!();
    for slice in slices {
        println!("{}", String::from_utf8_lossy(slice));
    }
}

const TILE_COST: [usize; 256] = {
    let mut table = [0usize; 256];
    table[b'|' as usize] = 2;
    table[b'-' as usize] = 3;
    table[b'F' as usize] = 5;
    table[b'7' as usize] = 7;
    table[b'L' as usize] = 11;
    table[b'J' as usize] = 13;
    table[b'.' as usize] = 0;
    table
};

pub fn print_cost(tiles: &[Vec<u8>]) -> usize {
    let mut cost = 0;
    for i in 0..tiles.len() {
        // i indexes rows
        for j in 0..tiles[0].len() {
            // j indexes columns
            if tiles[i][j] == b'.' {
                continue;
            }
            let factor = 1 + i + j * 1000;
            cost += TILE_COST[tiles[i][j] as usize] * factor;
        }
    }
    cost
}

pub fn fix_trace(pos: (usize, usize), tiles: &[Vec<u8>], connectors: &[Connector]) -> Option<u8> {
    let mut top_is_trace = false;
    let top = if pos.0 == 0 {
        false
    } else {
        let tile = tiles[pos.0 - 1][pos.1];
        if tile != b'.' {
            top_is_trace = true;
        }
        connectors[tile as usize].bottom
    };
    let mut bottom_is_trace = false;
    let bottom = if pos.0 == tiles.len() - 1 {
        false
    } else {
        let tile = tiles[pos.0 + 1][pos.1];
        if tile != b'.' {
            bottom_is_trace = true;
        }
        connectors[tile as usize].top
    };
    let mut left_is_trace = false;
    let left = if pos.1 == 0 {
        false
    } else {
        let tile = tiles[pos.0][pos.1 - 1];
        if tile != b'.' {
            left_is_trace = true;
        }
        connectors[tile as usize].right
    };
    let mut right_is_trace = false;
    let right = if pos.1 == tiles[0].len() - 1 {
        false
    } else {
        let tile = tiles[pos.0][pos.1 + 1];
        if tile != b'.' {
            right_is_trace = true;
        }
        connectors[tile as usize].left
    };
    match (
        top,
        bottom,
        left,
        right,
        top_is_trace,
        bottom_is_trace,
        left_is_trace,
        right_is_trace,
    ) {
        (true, true, _, _, true, true, _, _) => Some(b'|'),
        (true, _, false, false, _, _, _, _) => Some(b'|'),
        (_, true, false, false, _, _, _, _) => Some(b'|'),
        (_, _, true, true, _, _, true, true) => Some(b'-'),
        (false, false, true, _, _, _, _, _) => Some(b'-'),
        (false, false, _, true, _, _, _, _) => Some(b'-'),
        (false, true, false, true, _, _, _, _) => Some(b'F'),
        (_, true, _, true, _, true, _, true) => Some(b'F'),
        (false, true, true, false, _, _, _, _) => Some(b'7'),
        (_, true, true, _, _, true, true, _) => Some(b'7'),
        (true, false, false, true, _, _, _, _) => Some(b'L'),
        (true, _, _, true, true, _, _, true) => Some(b'L'),
        (true, false, true, false, _, _, _, _) => Some(b'J'),
        (true, _, true, _, true, _, true, _) => Some(b'J'),
        _ => {
            // println!(
            //     " Cannot fix ({},{}) - (top: {top} bottom: {bottom} left: {left} right: {right})",
            //     pos.0, pos.1
            // );
            None
        }
    }
}

pub fn fix_traces(tiles: &mut [Vec<u8>]) {
    let mut fixed = true;
    // print(&tiles);
    while fixed {
        fixed = false;
        for i in 0..tiles.len() {
            // i indexes rows
            for j in 0..tiles[0].len() {
                // j indexes columns
                if tiles[i][j] != b'.' {
                    continue;
                }
                if let Some(new) = fix_trace((i, j), &tiles, &CONNECTORS) {
                    tiles[i][j] = new;
                    fixed = true;
                }
            }
        }
        // print(&tiles);
    }
}

pub fn part1(input: &str) -> usize {
    let mut tiles: Vec<Vec<u8>> = input
        .lines()
        .map(|line| Vec::from(line.as_bytes()))
        .collect();
    fix_traces(&mut tiles);
    print_cost(&tiles)
}

pub fn part2(input: &str) -> i64 {
    input
        .lines()
        .map(|line| line.parse::<i64>().unwrap_or(0) * 2)
        .sum()
}
