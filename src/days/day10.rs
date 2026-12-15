use std::collections::HashSet;
use std::hash::{BuildHasherDefault, Hasher};

pub const INPUT: &str = include_str!("../../inputs/day10.txt");
pub const EXAMPLE: &str = include_str!("../../inputs/day10_example.txt");

pub fn run(mode: Option<&str>) {
    match mode {
        Some("example") => {
            println!("--- Day 10 (Example) ---");
            println!("Part 1: {}", part1(EXAMPLE));
            println!("Part 2: {}", part2(EXAMPLE));
        }
        Some("input") => {
            println!("--- Day 10 (Echter Input) ---");
            println!("Part 1: {}", part1(INPUT));
            println!("Part 2: {}", part2(INPUT));
        }
        _ => {
            println!("--- Day 10 ---");
            println!("Part 1 Answer: {}", part1(INPUT));
            println!("Part 2 Answer: {}\n", part2(INPUT));
        }
    }
}

type Point = (usize, usize);
const DIRECTIONS: [(i8, i8); 4] = [(0, 1), (0, -1), (1, 0), (-1, 0)];

// Dijkstra shortest path?
pub fn find_shortest_path(
    region: &mut [Vec<u8>],
    distances: &mut [Vec<u16>],
    robot: Point,
) -> usize {
    let mut points: Vec<Point> = Vec::new();
    let mut new_points: Vec<Point> = Vec::new();
    points.push(robot);
    let mut distance = 1u16;
    loop {
        for point in &points {
            for d in DIRECTIONS {
                let new_point = (
                    (point.0 as i8 + d.0) as usize,
                    (point.1 as i8 + d.1) as usize,
                );
                if region[new_point.0][new_point.1] == b'S' {
                    return distance as usize;
                }
                if region[new_point.0][new_point.1] == b'.' {
                    distances[new_point.0][new_point.1] = distance;
                    region[new_point.0][new_point.1] = b'P';
                    new_points.push(new_point);
                }
            }
        }
        points.clear();
        points.append(&mut new_points);
        distance += 1;
    }
}

const HASH_K: u64 = 0x517c_c1b7_2722_0a95;

// Cheap multiplicative hasher for packed u128 states (SipHash is overkill here).
#[derive(Default)]
struct StateHasher(u64);

impl Hasher for StateHasher {
    fn write(&mut self, bytes: &[u8]) {
        for &b in bytes {
            self.0 = (self.0.rotate_left(5) ^ b as u64).wrapping_mul(HASH_K);
        }
    }
    fn write_u128(&mut self, n: u128) {
        let folded = (n as u64) ^ ((n >> 64) as u64).wrapping_mul(HASH_K);
        self.0 = folded.wrapping_mul(HASH_K);
    }
    fn finish(&self) -> u64 {
        self.0 ^ (self.0 >> 32)
    }
}

pub fn find_shortest_combined_path(region: &[Vec<u8>], robots: &[Point]) -> u16 {
    let rows = region.len();
    let cols = region[0].len();
    let cells = rows * cols;
    // bits needed to index any cell
    let bits = usize::BITS - (cells - 1).leading_zeros();
    let n = robots.len();
    assert!(n as u32 * bits <= 128, "state does not fit in u128");
    let mask: u128 = (1u128 << bits) - 1;

    // Precompute: for each cell and direction, the cell a robot ends up in (itself if blocked).
    let mut next = vec![0u32; cells * DIRECTIONS.len()];
    let mut is_shelter = vec![false; cells];
    for r in 0..rows {
        for c in 0..cols {
            let cell = r * cols + c;
            is_shelter[cell] = region[r][c] == b'S';
            for (k, &(dr, dc)) in DIRECTIONS.iter().enumerate() {
                let nr = r as isize + dr as isize;
                let nc = c as isize + dc as isize;
                let inside = nr >= 0 && nc >= 0 && (nr as usize) < rows && (nc as usize) < cols;
                let target = if inside && region[nr as usize][nc as usize] != b'#' {
                    nr as usize * cols + nc as usize
                } else {
                    cell
                };
                next[cell * DIRECTIONS.len() + k] = target as u32;
            }
        }
    }

    // Robot i occupies bits [i*bits .. (i+1)*bits) of the state.
    let mut start: u128 = 0;
    for (i, &(r, c)) in robots.iter().enumerate() {
        start |= ((r * cols + c) as u128) << (i as u32 * bits);
    }

    let mut distance = 1u16;
    let mut points: Vec<u128> = vec![start];
    let mut new_points: Vec<u128> = Vec::new();
    let mut visited: HashSet<u128, BuildHasherDefault<StateHasher>> = HashSet::default();
    visited.insert(start);

    loop {
        for &state in &points {
            for d in 0..DIRECTIONS.len() {
                let mut new_state: u128 = 0;
                let mut moved = false;
                let mut arrived_count = 0;
                for i in 0..n {
                    let shift = i as u32 * bits;
                    let cell = ((state >> shift) & mask) as usize;
                    let target = next[cell * DIRECTIONS.len() + d] as usize;
                    moved |= target != cell;
                    arrived_count += is_shelter[target] as usize;
                    new_state |= (target as u128) << shift;
                }
                if arrived_count == n {
                    return distance;
                }
                // at least one robot must move
                if moved && visited.insert(new_state) {
                    new_points.push(new_state);
                }
            }
        }
        points.clear();
        std::mem::swap(&mut points, &mut new_points);
        distance += 1;
    }
}

pub fn compute_path_lenghts(region: &mut [Vec<u8>]) -> Vec<usize> {
    let mut path_lengths: Vec<usize> = Vec::new();
    let mut robots: Vec<Point> = Vec::new();
    // iterate all rows
    for i in 1..region.len() - 1 {
        // iterate all columns
        for j in 1..region[i].len() - 1 {
            if region[i][j] == b'@' {
                robots.push((i, j));
            }
        }
    }

    let mut distances: Vec<Vec<u16>> = vec![vec![0u16; region[0].len()]; region.len()];

    for robot in robots {
        // here we assume per observation that the leftmost robot belongs to the leftmost shelter and so on
        path_lengths.push(find_shortest_path(region, &mut distances, robot));
    }

    path_lengths
}

pub fn compute_path_lenghts_combined(region: &[Vec<u8>]) -> usize {
    let mut robots: Vec<Point> = Vec::new();
    // iterate all rows
    for i in 1..region.len() - 1 {
        // iterate all columns
        for j in 1..region[i].len() - 1 {
            if region[i][j] == b'@' {
                robots.push((i, j));
            }
        }
    }
    find_shortest_combined_path(region, &robots) as usize
}

pub fn part1(input: &str) -> usize {
    input
        .split("\n\n")
        .map(|region| {
            region
                .lines()
                .map(|line| Vec::from(line.as_bytes()))
                .collect::<Vec<Vec<u8>>>()
        })
        .map(|mut region| compute_path_lenghts(&mut region).iter().sum::<usize>())
        .product()
}

pub fn part2(input: &str) -> usize {
    input
        .split("\n\n")
        .map(|region| {
            region
                .lines()
                .map(|line| Vec::from(line.as_bytes()))
                .collect::<Vec<Vec<u8>>>()
        })
        .map(|region| compute_path_lenghts_combined(&region))
        .product()
}
