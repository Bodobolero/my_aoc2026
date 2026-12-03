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
    for (linenr, line) in input.lines().enumerate() {
        for (i, byte) in line.as_bytes().iter().enumerate() {
            if *byte == b'#' {
                matrix[linenr][i] = true;
            }
        }
    }
    let mut rectangles = 0usize;
    for line in 0..CARD - 1 {
        for col in 0..CARD - 1 {
            if matrix[line][col] {
                // first corner of candidate
                for line2 in line..CARD {
                    for col2 in col + 1..CARD {
                        if matrix[line2][col2] {
                            // second corner of candidate
                            let xdist = col2 - col;
                            let ydist = line2 - line;
                            let line3 = line2 + xdist;
                            if line3 < CARD && col2 >= ydist {
                                let col3 = col2 - ydist;
                                if matrix[line3][col3] {
                                    // corner 3 of candidate
                                    if line3 > ydist {
                                        let line4 = line3 - ydist;
                                        if col3 >= xdist {
                                            let col4 = col3 - xdist;
                                            if matrix[line4][col4] {
                                                // println!("Found square with corner1({},{}) corner2({},{}) corner3({},{}) corner4({},{})",
                                                // line, col, line2, col2,line3, col3,line3,col4);
                                                // corner 4 of candidate
                                                rectangles += 1;
                                            }
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
    }
    rectangles
}
