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

// one input line as three u64 words (141 columns fit in 192 bits)
type Row = [u64; 3];

// shift a row right by d bits: bit c of the result is bit c + d of the input
fn shr(row: Row, d: usize) -> Row {
    let (words, bits) = (d / 64, d % 64);
    let mut out = [0u64; 3];
    for k in 0..3 {
        let src = k + words;
        if src < 3 {
            out[k] = row[src] >> bits;
            if bits != 0 && src + 1 < 3 {
                out[k] |= row[src + 1] << (64 - bits);
            }
        }
    }
    out
}

pub fn part1(input: &str) -> usize {
    let rows: Vec<Row> = input
        .lines()
        .map(|line| {
            let mut row: Row = [0; 3];
            for (c, byte) in line.as_bytes().iter().enumerate() {
                if *byte == b'#' {
                    row[c / 64] |= 1u64 << (c % 64);
                }
            }
            row
        })
        .collect();
    // for rows i and j = i + d, a bit c in both rows and c + d in both rows is one square
    // the count is popcount(A & (A >> d)) where A = row_i & row_j
    let mut rectangles = 0usize;
    for i in 0..rows.len() {
        for j in i + 1..rows.len() {
            let d = j - i;
            let a: Row = [
                rows[i][0] & rows[j][0],
                rows[i][1] & rows[j][1],
                rows[i][2] & rows[j][2],
            ];
            let shifted = shr(a, d);
            for k in 0..3 {
                rectangles += (a[k] & shifted[k]).count_ones() as usize;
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
