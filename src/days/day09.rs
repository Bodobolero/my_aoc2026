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

#[derive(Clone, Copy, Debug)]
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

pub fn print(slices: &[Vec<u8>]) {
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

pub fn fix_trace(pos: (usize, usize), tiles: &[Vec<u8>]) -> Option<u8> {
    let mut top_is_trace = false;
    let top = if pos.0 == 0 {
        false
    } else {
        let tile = tiles[pos.0 - 1][pos.1];
        if tile != b'.' {
            top_is_trace = true;
        }
        CONNECTORS[tile as usize].bottom
    };
    let mut bottom_is_trace = false;
    let bottom = if pos.0 == tiles.len() - 1 {
        false
    } else {
        let tile = tiles[pos.0 + 1][pos.1];
        if tile != b'.' {
            bottom_is_trace = true;
        }
        CONNECTORS[tile as usize].top
    };
    let mut left_is_trace = false;
    let left = if pos.1 == 0 {
        false
    } else {
        let tile = tiles[pos.0][pos.1 - 1];
        if tile != b'.' {
            left_is_trace = true;
        }
        CONNECTORS[tile as usize].right
    };
    let mut right_is_trace = false;
    let right = if pos.1 == tiles[0].len() - 1 {
        false
    } else {
        let tile = tiles[pos.0][pos.1 + 1];
        if tile != b'.' {
            right_is_trace = true;
        }
        CONNECTORS[tile as usize].left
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
                if let Some(new) = fix_trace((i, j), &tiles) {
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

pub fn set_candidates(pos: (usize, usize), candidates: &mut [u8; 7], tiles: &[Vec<u8>]) {
    let mut top_is_trace = false;
    let top = if pos.0 == 0 {
        false
    } else {
        let tile = tiles[pos.0 - 1][pos.1];
        if tile != b'.' {
            top_is_trace = true;
        }
        CONNECTORS[tile as usize].bottom
    };
    let mut bottom_is_trace = false;
    let bottom = if pos.0 == tiles.len() - 1 {
        false
    } else {
        let tile = tiles[pos.0 + 1][pos.1];
        if tile != b'.' {
            bottom_is_trace = true;
        }
        CONNECTORS[tile as usize].top
    };
    let mut left_is_trace = false;
    let left = if pos.1 == 0 {
        false
    } else {
        let tile = tiles[pos.0][pos.1 - 1];
        if tile != b'.' {
            left_is_trace = true;
        }
        CONNECTORS[tile as usize].right
    };
    let mut right_is_trace = false;
    let right = if pos.1 == tiles[0].len() - 1 {
        false
    } else {
        let tile = tiles[pos.0][pos.1 + 1];
        if tile != b'.' {
            right_is_trace = true;
        }
        CONNECTORS[tile as usize].left
    };
    let mut i = 0;
    if top && bottom && !((left && left_is_trace) || (right && right_is_trace)) {
        candidates[i] = b'|';
        i += 1;
    }
    if left && right && !((top && top_is_trace) || (bottom && bottom_is_trace)) {
        candidates[i] = b'-';
        i += 1;
    }
    if bottom && right && !((left && left_is_trace) || (top && top_is_trace)) {
        candidates[i] = b'F';
        i += 1;
    }
    if left && bottom && !((right && right_is_trace) || (top && top_is_trace)) {
        candidates[i] = b'7';
        i += 1;
    }
    if top && right && !((left && left_is_trace) || (bottom && bottom_is_trace)) {
        candidates[i] = b'L';
        i += 1;
    }
    if top && left && !((right && right_is_trace) || (bottom && bottom_is_trace)) {
        candidates[i] = b'J';
    }
    // println!(
    //     "pos {:?} candidates: {}",
    //     pos,
    //     String::from_utf8_lossy(candidates)
    // );
}

pub fn is_match(tiles: &[Vec<u8>], pos: (usize, usize), candidate: u8) -> bool {
    let mut top_is_trace = false;
    let top = if pos.0 == 0 {
        false
    } else {
        let tile = tiles[pos.0 - 1][pos.1];
        if tile != b'.' {
            top_is_trace = true;
        }
        CONNECTORS[tile as usize].bottom
    };
    let mut bottom_is_trace = false;
    let bottom = if pos.0 == tiles.len() - 1 {
        false
    } else {
        let tile = tiles[pos.0 + 1][pos.1];
        if tile != b'.' {
            bottom_is_trace = true;
        }
        CONNECTORS[tile as usize].top
    };
    let mut left_is_trace = false;
    let left = if pos.1 == 0 {
        false
    } else {
        let tile = tiles[pos.0][pos.1 - 1];
        if tile != b'.' {
            left_is_trace = true;
        }
        CONNECTORS[tile as usize].right
    };
    let mut right_is_trace = false;
    let right = if pos.1 == tiles[0].len() - 1 {
        false
    } else {
        let tile = tiles[pos.0][pos.1 + 1];
        if tile != b'.' {
            right_is_trace = true;
        }
        CONNECTORS[tile as usize].left
    };
    let connector = CONNECTORS[candidate as usize];

    !(((connector.left != left) && left_is_trace)
        || ((connector.right != right) && right_is_trace)
        || ((connector.top != top) && top_is_trace)
        || ((connector.bottom != bottom) && bottom_is_trace))
}

pub fn is_small_cycle(tiles: &[Vec<u8>], pos: (usize, usize), obstacles: usize) -> bool {
    let mut current = pos;
    let mut prev = current;
    let mut count = 0;

    loop {
        let connector = CONNECTORS[tiles[current.0][current.1] as usize];
        // println!(
        //     "test cycles for current {:?}, prev {:?}, tile {:?} connector {:?}",
        //     current, prev, tiles[current.0][current.1] as char, connector
        // );
        if connector.top && ((current.0 - 1, current.1) != prev) {
            prev = current;
            current = (current.0 - 1, current.1);
        } else if connector.bottom && ((current.0 + 1, current.1) != prev) {
            prev = current;
            current = (current.0 + 1, current.1);
        } else if connector.left && ((current.0, current.1 - 1) != prev) {
            prev = current;
            current = (current.0, current.1 - 1);
        } else if connector.right && ((current.0, current.1 + 1) != prev) {
            prev = current;
            current = (current.0, current.1 + 1);
        }
        if tiles[current.0][current.1] == b'.' {
            return false;
        }
        count += 1;
        if current == pos {
            return count < tiles.len() * tiles.len() - obstacles;
        }
    }
}

pub fn find_path(
    tiles: &mut [Vec<u8>],
    points: &[(usize, usize)],
    candidates: &[[u8; 7]],
    obstacles: usize,
) {
    let mut current_candidates: Vec<usize> = vec![0usize; points.len()];
    let mut pos = 0usize;
    while pos < points.len() {
        let candidate = candidates[pos][current_candidates[pos]];
        let p = points[pos];
        // print(tiles);
        // println!(
        //     "checking candidate {} for point nr {} point {:?}",
        //     candidate as char, pos, p
        // );

        if candidate == 0 {
            tiles[p.0][p.1] = b'.'; // undo trial
            current_candidates[pos] = 0;
            pos -= 1;
            // println!(
            //     "backtracking to next candidate for point nr {} point {:?}",
            //     pos, p
            // );
        } else {
            current_candidates[pos] += 1;
            if is_match(tiles, p, candidate) {
                tiles[p.0][p.1] = candidate;
                // todo check for smaller cycles
                if is_small_cycle(tiles, p, obstacles) {
                    // print(&tiles);
                    tiles[p.0][p.1] = b'.';
                    // println!(
                    //     "cycle detected at point nr {} point {:?} candidate {}",
                    //     pos, p, candidate as char
                    // );
                } else {
                    // println!(
                    //     "candidate is good for point nr {} point {:?} candidate {}",
                    //     pos, p, candidate as char
                    // );
                    pos += 1;
                }
            }
        }
    }
}

pub fn part2(input: &str) -> usize {
    let mut tiles: Vec<Vec<u8>> = input
        .lines()
        .map(|line| Vec::from(line.as_bytes()))
        .collect();
    fix_traces(&mut tiles);
    let mut points: Vec<(usize, usize)> = Vec::with_capacity(tiles.len() * tiles.len());
    let mut obstacles = 0;
    for i in 0..tiles.len() {
        // i indexes rows
        for j in 0..tiles[0].len() {
            // j indexes columns
            if tiles[i][j] == b'.' {
                points.push((i, j));
            } else if tiles[i][j] == b'#' {
                obstacles += 1;
            }
        }
    }
    let mut candidates: Vec<[u8; 7]> = vec![[0u8; 7]; points.len()];
    for (i, p) in points.iter().enumerate() {
        set_candidates(*p, &mut candidates[i], &tiles);
    }
    // print(&tiles);
    find_path(&mut tiles, &points, &candidates, obstacles);
    // print(&tiles);
    print_cost(&tiles)
}
