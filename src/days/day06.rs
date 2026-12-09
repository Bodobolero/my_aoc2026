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
            println!("Part 2: {}", part2(EXAMPLE));
        }
        Some("input") => {
            println!("--- Day 06 (Echter Input) ---");
            println!("Part 1: {}", part1(INPUT));
            println!("Part 2: {}", part2(INPUT));
        }
        _ => {
            println!("--- Day 06 ---");
            println!("Part 1 Answer: {}", part1(INPUT));
            println!("Part 2 Answer: {}\n", part2(INPUT));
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
    // println!(
    //     "Found {} vertices and {} edges",
    //     vertices.len(),
    //     edges.len()
    // );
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

pub fn part2(input: &str) -> i64 {
    input
        .lines()
        .map(|line| line.parse::<i64>().unwrap_or(0) * 2)
        .sum()
}
