pub const INPUT: &str = include_str!("../../inputs/day03.txt");
pub const EXAMPLE: &str = include_str!("../../inputs/day03_example.txt");

pub fn run(mode: Option<&str>) {
    match mode {
        Some("example") => {
            println!("--- Day 03 (Example) ---");
            println!("Part 1: {}", part1(EXAMPLE));
            println!("Part 2: {}", part2(EXAMPLE));
        }
        Some("input") => {
            println!("--- Day 03 (Echter Input) ---");
            println!("Part 1: {}", part1(INPUT));
            println!("Part 2: {}", part2(INPUT));
        }
        _ => {
            println!("--- Day 03 ---");
            println!("Part 1 Answer: {}", part1(INPUT));
            println!("Part 2 Answer: {}\n", part2(INPUT));
        }
    }
}

use bitvec::prelude::*;
const MATRIXSIZE: usize = 141;
type Bits142 = BitArr!(for MATRIXSIZE);

pub fn part1(input: &str) -> usize {
    // we represent each input line as a bit vector
    let vectors: Vec<Bits142> = input
        .lines()
        .map(|line| {
            let mut bitvec: Bits142 = BitArray::ZERO;
            for (i, byte) in line.as_bytes().iter().enumerate() {
                if *byte == b'#' {
                    bitvec.set(i, true);
                }
            }
            bitvec
        })
        .collect();
    // for each pair of lines we can now logical AND the bitvectors
    // if the bit count n in the result is >= 2 we have 1, 2, ... n-1 rectangles for this line pair
    // and we need to determine which ones actually are squares
    let mut rectangles = 0usize;
    for i in 0..vectors.len() - 1 {
        for j in i + 1..vectors.len() {
            let rectlength = j - i;
            let overlaps: Vec<usize> = (vectors[i] & vectors[j]).iter_ones().collect();
            if !overlaps.is_empty() {
                for k in 0..overlaps.len() - 1 {
                    for l in k + 1..overlaps.len() {
                        if overlaps[l] - overlaps[k] == rectlength {
                            rectangles += 1;
                        }
                    }
                }
            }
        }
    }
    rectangles
}

const CARD: usize = 141;
pub fn part2(input: &str) -> usize {
    let mut matrix = [[false; CARD]; CARD];
    // tree coordinates in row-major order, so for i < j we have r2 >= r1
    let mut trees: Vec<(usize, usize)> = Vec::new();
    for (linenr, line) in input.lines().enumerate() {
        for (i, byte) in line.as_bytes().iter().enumerate() {
            if *byte == b'#' {
                matrix[linenr][i] = true;
                trees.push((linenr, i));
            }
        }
    }
    // bounds-safe membership test for the two far corners
    let is_tree = |r: usize, c: usize| {
        matrix
            .get(r)
            .and_then(|row| row.get(c))
            .copied()
            .unwrap_or(false)
    };
    let mut rectangles = 0usize;
    for (i, &(r1, c1)) in trees.iter().enumerate() {
        for &(r2, c2) in &trees[i + 1..] {
            // edge p1 -> p2 must point strictly right: dc > 0, dr >= 0
            let Some(dc) = c2.checked_sub(c1).filter(|&d| d > 0) else {
                continue;
            };
            let dr = r2 - r1;
            // rotated edge (dc, -dr): p3 = p2 + (dc, -dr), p4 = p1 + (dc, -dr)
            let Some(c3) = c2.checked_sub(dr) else {
                continue;
            };
            let Some(c4) = c1.checked_sub(dr) else {
                continue;
            };
            if is_tree(r2 + dc, c3) && is_tree(r1 + dc, c4) {
                rectangles += 1;
            }
        }
    }
    rectangles
}
