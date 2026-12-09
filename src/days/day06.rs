use std::collections::HashMap;
use std::collections::VecDeque;

use bitvec::vec::BitVec;

pub const INPUT: &str = include_str!("../../inputs/day06.txt");
pub const EXAMPLE: &str = include_str!("../../inputs/day06_example.txt");

pub fn run(mode: Option<&str>) {
    match mode {
        Some("example") => {
            println!("--- Day 06 (Example) ---");
            println!("Part 1: {}", part1(EXAMPLE));
            println!("Part 2: {:?}", part2(EXAMPLE));
        }
        Some("input") => {
            println!("--- Day 06 (Echter Input) ---");
            println!("Part 1: {}", part1(INPUT));
            println!("Part 2: {:?}", part2(INPUT));
        }
        _ => {
            println!("--- Day 06 ---");
            println!("Part 1 Answer: {}", part1(INPUT));
            println!("Part 2 Answer: {:?}\n", part2(INPUT));
        }
    }
}

#[derive(Debug, PartialEq, Copy, Clone)]
pub enum Direction {
    L2R,
    R2L,
    T2B,
    B2T,
    Unknown,
}
#[derive(Debug)]
pub struct Edge {
    from: u32,
    to: u32,
    direction: Direction,
}

impl Direction {
    pub fn is_horizontal(&self) -> bool {
        *self == Direction::L2R || *self == Direction::R2L
    }
    pub fn is_vertical(&self) -> bool {
        *self == Direction::T2B || *self == Direction::B2T
    }
    pub fn get_opposite(&self) -> Direction {
        match *self {
            Direction::L2R => Direction::R2L,
            Direction::R2L => Direction::L2R,
            Direction::T2B => Direction::B2T,
            Direction::B2T => Direction::T2B,
            Direction::Unknown => Direction::Unknown,
        }
    }
    pub fn get_next_direction(&self) -> Direction {
        match *self {
            Direction::L2R => Direction::B2T,
            Direction::B2T => Direction::R2L,
            Direction::R2L => Direction::T2B,
            Direction::T2B => Direction::L2R,
            Direction::Unknown => Direction::Unknown,
        }
    }
    pub fn set_direction(edge: &mut Edge, from: u32, wanted_direction: Direction) {
        if from == edge.from {
            edge.direction = wanted_direction;
        } else {
            edge.direction = wanted_direction.get_opposite();
        }
    }
    pub fn get_direction(edge: &Edge, from: u32) -> Direction {
        if from == edge.from {
            edge.direction
        } else {
            edge.direction.get_opposite()
        }
    }
}

type Vertices = HashMap<u32, Vec<usize>>;
type Edges = Vec<Edge>;

pub fn find_cycle<'a>(
    vertices: &'a Vertices,
    edges: &'a mut Edges,
    right_angles: &'a mut [BitVec],
    edge_candidates: &'a mut VecDeque<usize>,
    edge1: &usize,
) -> bool {
    let start_id = edges[*edge1].from;
    let id_2 = edges[*edge1].to;
    let vertice2 = vertices.get(&id_2).unwrap();
    for edge2 in vertice2.iter() {
        if edge2 == edge1 || right_angles[*edge1][*edge2] {
            continue;
        }
        let id_3 = if edges[*edge2].from == id_2 {
            edges[*edge2].to
        } else {
            edges[*edge2].from
        };
        let vertice3 = vertices.get(&id_3).unwrap();
        for edge3 in vertice3.iter() {
            if edge2 == edge3 || right_angles[*edge2][*edge3] {
                continue;
            }
            let id_4 = if edges[*edge3].from == id_3 {
                edges[*edge3].to
            } else {
                edges[*edge3].from
            };
            let vertice4 = vertices.get(&id_4).unwrap();
            for edge4 in vertice4.iter() {
                if edge4 == edge3 || right_angles[*edge3][*edge4] {
                    continue;
                }
                let id_5 = if edges[*edge4].from == id_4 {
                    edges[*edge4].to
                } else {
                    edges[*edge4].from
                };
                if id_5 == start_id {
                    if edges[*edge1].direction == Direction::Unknown {
                        Direction::set_direction(&mut edges[*edge1], start_id, Direction::L2R);
                    }
                    if edges[*edge2].direction == Direction::Unknown {
                        let mut wanted_direction =
                            Direction::get_direction(&edges[*edge1], start_id).get_next_direction();
                        for edge in vertice2.iter() {
                            if Direction::get_direction(&edges[*edge], id_2) == wanted_direction {
                                wanted_direction = wanted_direction.get_opposite();
                                break;
                            }
                        }
                        Direction::set_direction(&mut edges[*edge2], id_2, wanted_direction);
                    }
                    if edges[*edge3].direction == Direction::Unknown {
                        let wanted_direction =
                            Direction::get_direction(&edges[*edge1], start_id).get_opposite();
                        Direction::set_direction(&mut edges[*edge3], id_3, wanted_direction);
                    }
                    if edges[*edge4].direction == Direction::Unknown {
                        let wanted_direction =
                            Direction::get_direction(&edges[*edge2], id_2).get_opposite();
                        Direction::set_direction(&mut edges[*edge4], id_4, wanted_direction);
                    }
                    right_angles[*edge1].set(*edge2, true);
                    right_angles[*edge2].set(*edge1, true);
                    right_angles[*edge2].set(*edge3, true);
                    right_angles[*edge3].set(*edge2, true);
                    right_angles[*edge3].set(*edge4, true);
                    right_angles[*edge4].set(*edge3, true);
                    right_angles[*edge4].set(*edge1, true);
                    right_angles[*edge1].set(*edge4, true);
                    edge_candidates.push_back(*edge2);
                    edge_candidates.push_back(*edge3);
                    edge_candidates.push_back(*edge4);

                    return true;
                }
            }
        }
    }

    false
}

pub fn part1(input: &str) -> u32 {
    // read vertices and edges
    // representation:
    // edge (direction, target vertice)
    // vector of edges
    let mut edges: Edges = Vec::with_capacity(3 * 1600);
    // hashmap of vertices with vertice ID as key and indexes to edges as value
    let mut vertices: Vertices = HashMap::with_capacity(1600);

    for line in input.lines() {
        let mut parts = line.split("-");
        let id = parts.next().unwrap().parse::<u32>().unwrap();
        for target in parts
            .next()
            .unwrap()
            .split(",")
            .map(|s| s.parse::<u32>().unwrap())
        {
            edges.push(Edge {
                from: id,
                to: target,
                direction: Direction::Unknown,
            });
            let index = edges.len() - 1;
            vertices.entry(id).or_default().push(index);
            vertices.entry(target).or_default().push(index);
        }
    }
    // println!("Found {} vertices: {:?}", vertices.len(), vertices.keys(),);
    // matrix of right angles (pairs of edges that enclose a rectangle already seen)
    let mut right_angles: Vec<BitVec> = vec![BitVec::repeat(false, edges.len()); edges.len()];
    let mut edge_candidates = VecDeque::from([0usize]);

    while let Some(edge) = edge_candidates.pop_front() {
        while find_cycle(
            &vertices,
            &mut edges,
            &mut right_angles,
            &mut edge_candidates,
            &edge,
        ) {}
    }
    let needed_neighbors = (vertices.len().isqrt() - 1) / 2;
    // once all edges have a direction assigned, find the node where length of path in all directions is needed_neighbors
    // alternative: find a corner and then walk needed_neighbors horizontally, then needed_neighbors vertically to find the middle element
    for (id, edge_indices) in &vertices {
        if edge_indices.len() == 2 {
            // found our first edge
            let direction1 = Direction::get_direction(&edges[edge_indices[0]], *id);
            let direction2 = Direction::get_direction(&edges[edge_indices[1]], *id);
            // println!("Traversing from edge with ID {id} - {needed_neighbors} {:?}, {needed_neighbors} {:?}",direction1,direction2);
            let mut current = *id;
            for _i in 0..needed_neighbors {
                // go in direction1
                for edge_index in vertices.get(&current).unwrap() {
                    if direction1 == Direction::get_direction(&edges[*edge_index], current) {
                        let edge = &edges[*edge_index];
                        current = if edge.from == current {
                            edge.to
                        } else {
                            edge.from
                        };
                        break;
                    }
                }
                // go in direction2
                for edge_index in vertices.get(&current).unwrap() {
                    if direction2 == Direction::get_direction(&edges[*edge_index], current) {
                        let edge = &edges[*edge_index];
                        current = if edge.from == current {
                            edge.to
                        } else {
                            edge.from
                        };
                        break;
                    }
                }
            }

            return current;
        }
    }

    0
}

pub fn translate_and_test(
    current: &[(i32, i32)],
    wanted_positions: &[(i32, i32)],
) -> Option<(usize, usize)> {
    // translate
    // println!("current: {:?}, wanted: {:?}", current, wanted_positions);
    let x = wanted_positions[0].0 - current[0].0;
    let y = wanted_positions[0].1 - current[0].1;
    // println!("translate&test x: {} y: {}", x, y);
    for i in 1..3 {
        if current[i].0 + x != wanted_positions[i].0 {
            // println!(
            //     "Fail: i {i}, current: {}, wanted: {}",
            //     current[i].0 + x,
            //     wanted_positions[i].0
            // );
            return None;
        }
        if current[i].1 + y != wanted_positions[i].1 {
            // println!(
            //     "Fail: i {i}, current: {}, wanted: {}",
            //     current[i].1 + y,
            //     wanted_positions[i].1
            // );
            return None;
        }
    }
    Some(((current[3].0 + x) as usize, (current[3].1 + y) as usize))
}

pub fn part2(input: &str) -> (usize, usize) {
    // read vertices and edges
    // representation:
    // edge (direction, target vertice)
    // vector of edges
    let mut edges: Edges = Vec::with_capacity(3 * 1600);
    // hashmap of vertices with vertice ID as key and indexes to edges as value
    let mut vertices: Vertices = HashMap::with_capacity(1600);

    for line in input.lines() {
        let mut parts = line.split("-");
        let id = parts.next().unwrap().parse::<u32>().unwrap();
        for target in parts
            .next()
            .unwrap()
            .split(",")
            .map(|s| s.parse::<u32>().unwrap())
        {
            edges.push(Edge {
                from: id,
                to: target,
                direction: Direction::Unknown,
            });
            let index = edges.len() - 1;
            vertices.entry(id).or_default().push(index);
            vertices.entry(target).or_default().push(index);
        }
    }
    // println!("Found {} vertices: {:?}", vertices.len(), vertices.keys(),);
    // matrix of right angles (pairs of edges that enclose a rectangle already seen)
    let mut right_angles: Vec<BitVec> = vec![BitVec::repeat(false, edges.len()); edges.len()];
    let mut edge_candidates = VecDeque::from([0usize]);

    while let Some(edge) = edge_candidates.pop_front() {
        while find_cycle(
            &vertices,
            &mut edges,
            &mut right_angles,
            &mut edge_candidates,
            &edge,
        ) {}
    }
    let grid_size = vertices.len().isqrt();
    let mut grid = vec![vec![0u32; grid_size]; grid_size];
    let mut searched_ids = [1, 2, 3, 2026];
    let mut found_positions = [(0i32, 0i32), (0i32, 0i32), (0i32, 0i32), (0i32, 0i32)];
    let mut wanted_positions: [(i32, i32); 3] = [(47, 30), (29, 59), (56, 35)];

    for (id, edge_indices) in &vertices {
        if edge_indices.len() == 2 {
            // found our first edge
            let direction1 = Direction::get_direction(&edges[edge_indices[0]], *id);
            let direction2 = Direction::get_direction(&edges[edge_indices[1]], *id);
            // println!("Traversing from edge with ID {id} - {needed_neighbors} {:?}, {needed_neighbors} {:?}",direction1,direction2);
            let mut current = *id;
            let (mut x, mut y) = (0usize, 0usize);
            loop {
                let mut row = current;
                loop {
                    grid[x][y] = row;
                    for (idx, sid) in searched_ids.iter().enumerate() {
                        if *sid == row {
                            found_positions[idx] = (x as i32, y as i32);
                        }
                    }

                    y += 1;
                    if y < grid_size {
                        // go in direction1
                        for edge_index in vertices.get(&row).unwrap() {
                            if direction1 == Direction::get_direction(&edges[*edge_index], row) {
                                let edge = &edges[*edge_index];
                                row = if edge.from == row { edge.to } else { edge.from };
                                break;
                            }
                        }
                    } else {
                        y = 0;
                        break;
                    }
                }

                x += 1;
                if x < grid_size {
                    // go in direction2
                    for edge_index in vertices.get(&current).unwrap() {
                        if direction2 == Direction::get_direction(&edges[*edge_index], current) {
                            let edge = &edges[*edge_index];
                            current = if edge.from == current {
                                edge.to
                            } else {
                                edge.from
                            };
                            break;
                        }
                    }
                } else {
                    break;
                }
            }
            break;
        }
    }
    // println! {"{:?}",grid};
    // println! {"{:?}",found_positions};
    // rotate and flip and translate until first 3 points match, then give out 4th point
    let mut current = found_positions;
    for _ in 0..4 {
        // println!("unflipped");
        if let Some(x) = translate_and_test(&current, &wanted_positions) {
            return x;
        }
        // mirror at y-Axis (horizontal flip)
        // println!("flipped");
        let mut mirror = current;
        for i in 0..4 {
            mirror[i].0 *= -1;
        }
        if let Some(x) = translate_and_test(&mirror, &wanted_positions) {
            return x;
        }
        // rotate counter clockwise
        // println!("rotate 90 CW");
        for i in 0..4 {
            std::mem::swap(&mut current[i].0, &mut current[i].1);
            // current[i].1 = grid_size as i32 - 1 - current[i].1;
            current[i].1 *= -1;
        }
    }
    (0, 0)
}
