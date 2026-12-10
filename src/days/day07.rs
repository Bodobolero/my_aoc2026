use std::collections::HashMap;
use std::ops::{Add, Div, Mul, Sub};

pub const INPUT: &str = include_str!("../../inputs/day07.txt");
pub const EXAMPLE: &str = include_str!("../../inputs/day07_example.txt");

pub fn run(mode: Option<&str>) {
    match mode {
        Some("example") => {
            println!("--- Day 07 (Example) ---");
            println!("Part 1: {:?}", part1(EXAMPLE));
            println!("Part 2: {:?}", part2(EXAMPLE));
        }
        Some("input") => {
            println!("--- Day 07 (Echter Input) ---");
            println!("Part 1: {:?}", part1(INPUT));
            println!("Part 2: {:?}", part2(INPUT));
        }
        _ => {
            println!("--- Day 07 ---");
            println!("Part 1 Answer: {:?}", part1(INPUT));
            println!("Part 2 Answer: {:?}\n", part2(INPUT));
        }
    }
}

#[derive(Debug, Clone)]
pub enum Instruction<'a> {
    At {
        key: &'a str,
        x: i32,
        y: i32,
    },
    From {
        key: &'a str,
        dx: i32,
        dy: i32,
        point: &'a str,
    },
    Between {
        key: &'a str,
        point1: &'a str,
        point2: &'a str,
    },
}

pub fn solve(
    instruction: &Instruction,
    all_instructions: &HashMap<&str, Instruction>,
) -> (i32, i32) {
    match instruction {
        Instruction::At { key: _, x, y } => (*x, *y),
        Instruction::From {
            key: _,
            dx,
            dy,
            point,
        } => {
            let (x, y) = solve(all_instructions.get(*point).unwrap(), all_instructions);
            (x + dx, y + dy)
        }
        Instruction::Between {
            key: _,
            point1,
            point2,
        } => {
            let (x1, y1) = solve(all_instructions.get(*point1).unwrap(), all_instructions);
            let (x2, y2) = solve(all_instructions.get(*point2).unwrap(), all_instructions);
            ((x1 + x2) / 2, (y1 + y2) / 2)
        }
    }
}

pub fn parse<'a>(input: &'a str) -> HashMap<&'a str, Instruction<'a>> {
    input
        .lines()
        .map(|line| {
            let mut splits = line.split(' ');
            let key = splits.next().unwrap();
            if splits.next().unwrap() != "is" {
                panic!("invalid input");
            }
            let token = splits.next().unwrap();
            match token {
                "at" => {
                    let mut coordinates = splits.next().unwrap().split(',');
                    let x = coordinates.next().unwrap().parse::<i32>().unwrap();
                    let y = coordinates.next().unwrap().parse::<i32>().unwrap();
                    (key, Instruction::At { key, x, y })
                }
                "between" => (
                    key,
                    Instruction::Between {
                        key,
                        point1: splits.next().unwrap(),
                        point2: splits.nth(1).unwrap(),
                    },
                ),
                _ => {
                    let mut coordinates = token.split(',');
                    let dx = coordinates.next().unwrap().parse::<i32>().unwrap();
                    let dy = coordinates.next().unwrap().parse::<i32>().unwrap();
                    splits.next();
                    (
                        key,
                        Instruction::From {
                            key,
                            dx,
                            dy,
                            point: splits.next().unwrap(),
                        },
                    )
                }
            }
        })
        .collect()
}

pub fn parse2<'a>(input: &'a str) -> Vec<Instruction<'a>> {
    input
        .lines()
        .map(|line| {
            let mut splits = line.split(' ');
            let key = splits.next().unwrap();
            if splits.next().unwrap() != "is" {
                panic!("invalid input");
            }
            let token = splits.next().unwrap();
            match token {
                "at" => {
                    let mut coordinates = splits.next().unwrap().split(',');
                    let x = coordinates.next().unwrap().parse::<i32>().unwrap();
                    let y = coordinates.next().unwrap().parse::<i32>().unwrap();

                    Instruction::At { key, x, y }
                }
                "between" => {
                    let key2 = splits.next().unwrap();
                    let key3 = splits.nth(1).unwrap();

                    Instruction::Between {
                        key,
                        point1: key2,
                        point2: key3,
                    }
                }
                _ => {
                    // from
                    let mut coordinates = token.split(',');
                    let dx = coordinates.next().unwrap().parse::<i32>().unwrap();
                    let dy = coordinates.next().unwrap().parse::<i32>().unwrap();
                    let point = splits.nth(1).unwrap();
                    Instruction::From { key, dx, dy, point }
                }
            }
        })
        .collect()
}

pub fn part1(input: &str) -> (i32, i32) {
    let instructions: HashMap<&str, Instruction> = parse(input);
    // println!("{} Instructions {:?}", instructions.len(), instructions);
    let shovel = instructions.get("SHOVEL").unwrap();
    solve(shovel, &instructions)
}

/// Exact rational number. Always normalized: `den > 0` and `gcd(num, den) == 1`.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Frac {
    num: i64,
    den: i64,
}

fn gcd(a: i64, b: i64) -> i64 {
    if b == 0 { a.abs() } else { gcd(b, a % b) }
}

impl Frac {
    pub fn new(num: i64, den: i64) -> Frac {
        assert!(den != 0, "denominator must not be zero");
        let g = gcd(num, den).max(1);
        let sign = if den < 0 { -1 } else { 1 };
        Frac {
            num: sign * num / g,
            den: sign * den / g,
        }
    }

    pub fn int(n: i64) -> Frac {
        Frac { num: n, den: 1 }
    }

    fn is_zero(self) -> bool {
        self.num == 0
    }
}

impl Add for Frac {
    type Output = Frac;
    fn add(self, o: Frac) -> Frac {
        Frac::new(self.num * o.den + o.num * self.den, self.den * o.den)
    }
}

impl Sub for Frac {
    type Output = Frac;
    fn sub(self, o: Frac) -> Frac {
        Frac::new(self.num * o.den - o.num * self.den, self.den * o.den)
    }
}

impl Mul for Frac {
    type Output = Frac;
    fn mul(self, o: Frac) -> Frac {
        Frac::new(self.num * o.num, self.den * o.den)
    }
}

impl Div for Frac {
    type Output = Frac;
    fn div(self, o: Frac) -> Frac {
        Frac::new(self.num * o.den, self.den * o.num)
    }
}

/// Returns the index of `name`, assigning the next free index on first sight.
fn index_of<'a>(ids: &mut HashMap<&'a str, usize>, name: &'a str) -> usize {
    let next = ids.len();
    *ids.entry(name).or_insert(next)
}

/// Gauss-Jordan elimination over the first `n` columns. Columns `n..` are right-hand sides
/// and are transformed along with the rows. Returns the pivot column of each pivot row.
fn reduce(rows: &mut [Vec<Frac>], n: usize) -> Vec<usize> {
    let mut pivots = Vec::new();
    let mut r = 0;
    for col in 0..n {
        let Some(p) = (r..rows.len()).find(|&i| !rows[i][col].is_zero()) else {
            continue; // free column: no equation pins this unknown
        };
        rows.swap(r, p);
        let pv = rows[r][col];
        for v in rows[r].iter_mut() {
            *v = *v / pv;
        }
        // Only the pivot row's nonzero columns can change other rows.
        let nonzero: Vec<usize> = (0..rows[r].len())
            .filter(|&c| !rows[r][c].is_zero())
            .collect();
        for i in 0..rows.len() {
            if i != r && !rows[i][col].is_zero() {
                let f = rows[i][col];
                for &c in &nonzero {
                    rows[i][c] = rows[i][c] - f * rows[r][c];
                }
            }
        }
        pivots.push(col);
        r += 1;
    }
    pivots
}

/// One equation per instruction: sum(coeff * unknown) = (rhs_x, rhs_y).
struct System {
    n: usize,
    x_id: usize,
    equations: Vec<(Vec<(usize, Frac)>, (i64, i64))>,
}

fn build_system(input: &str) -> Option<System> {
    let instructions = parse2(input);
    let mut ids: HashMap<&str, usize> = HashMap::new();
    let mut equations: Vec<(Vec<(usize, Frac)>, (i64, i64))> = Vec::new();
    for inst in &instructions {
        let eq = match inst {
            Instruction::At { key, x, y } => (
                vec![(index_of(&mut ids, *key), Frac::int(1))],
                (*x as i64, *y as i64),
            ),
            Instruction::From { key, dx, dy, point } => (
                vec![
                    (index_of(&mut ids, *key), Frac::int(1)),
                    (index_of(&mut ids, *point), Frac::int(-1)),
                ],
                (*dx as i64, *dy as i64),
            ),
            Instruction::Between {
                key,
                point1,
                point2,
            } => (
                vec![
                    (index_of(&mut ids, *key), Frac::int(1)),
                    (index_of(&mut ids, *point1), Frac::new(-1, 2)),
                    (index_of(&mut ids, *point2), Frac::new(-1, 2)),
                ],
                (0, 0),
            ),
        };
        equations.push(eq);
    }
    let x_id = *ids.get("X")?;
    Some(System {
        n: ids.len(),
        x_id,
        equations,
    })
}

/// Solves for `X` with rational Gauss-Jordan elimination.
pub fn part2(input: &str) -> Option<(i32, i32)> {
    let sys = build_system(input)?;
    let n = sys.n;
    let x_id = sys.x_id;

    // Dense augmented matrix: [coefficients..., rhs_x, rhs_y].
    let mut rows: Vec<Vec<Frac>> = sys
        .equations
        .iter()
        .map(|(terms, (rx, ry))| {
            let mut row = vec![Frac::int(0); n + 2];
            for &(c, f) in terms {
                row[c] = row[c] + f;
            }
            row[n] = Frac::int(*rx);
            row[n + 1] = Frac::int(*ry);
            row
        })
        .collect();

    let pivots = reduce(&mut rows, n);

    // X is determined only if its pivot row has no free-variable terms.
    let r = pivots.iter().position(|&c| c == x_id)?;
    let row = &rows[r];
    if (0..n).any(|c| c != x_id && !row[c].is_zero()) {
        return None;
    }

    let to_i32 = |f: Frac| {
        assert_eq!(f.den, 1, "X is not an integer: {}/{}", f.num, f.den);
        i32::try_from(f.num).expect("X does not fit in i32")
    };
    Some((to_i32(row[n]), to_i32(row[n + 1])))
}


#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn part2_finds_x_on_input() {
        assert_eq!(part2(INPUT), Some((11489, 10361)));
    }

    #[test]
    fn example_has_no_x() {
        assert_eq!(part2(EXAMPLE), None);
    }
}
