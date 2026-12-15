use std::collections::HashSet;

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

pub fn find_shortest_combined_path(region: &mut [Vec<u8>], robots: &[Point]) -> u16 {
    let mut distance = 1u16;
    let dim = robots.len();
    let mut points: Vec<Vec<i8>> = Vec::with_capacity(1000000);
    let mut new_points: Vec<Vec<i8>> = Vec::with_capacity(1000000);
    let mut point: Vec<i8> = Vec::with_capacity(dim * 2);
    let mut visited: HashSet<Vec<i8>> = HashSet::new();

    for robot in robots {
        point.push(robot.0 as i8);
        point.push(robot.1 as i8);
    }
    points.push(point.clone());
    visited.insert(point);
    loop {
        for point in &points {
            for d in DIRECTIONS {
                let mut moved = false;
                let mut arrived_count = 0;
                // at least one robot must move
                let mut new_point: Vec<i8> = Vec::with_capacity(dim * 2);
                for i in 0..dim {
                    let p = (point[i * 2], point[i * 2 + 1]);
                    let mut new = (p.0, p.1);
                    if region[(p.0 + d.0) as usize][(p.1 + d.1) as usize] != b'#' {
                        new.0 += d.0;
                        new.1 += d.1;
                        moved = true;
                    }
                    if region[new.0 as usize][new.1 as usize] == b'S' {
                        arrived_count += 1;
                    }
                    new_point.push(new.0);
                    new_point.push(new.1);
                }
                if arrived_count == dim {
                    return distance;
                }
                if moved && !visited.contains(&new_point) {
                    new_points.push(new_point.clone());
                    visited.insert(new_point);
                }
            }
        }
        points.clear();
        points.append(&mut new_points);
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
    println!("Region with {} robots: {:?}", robots.len(), robots);

    let mut distances: Vec<Vec<u16>> = vec![vec![0u16; region[0].len()]; region.len()];

    for robot in robots {
        // here we assume per observation that the leftmost robot belongs to the leftmost shelter and so on
        path_lengths.push(find_shortest_path(region, &mut distances, robot));
    }

    path_lengths
}

pub fn compute_path_lenghts_combined(region: &mut [Vec<u8>]) -> usize {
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
        .map(|mut region| compute_path_lenghts_combined(&mut region))
        .product()
}
