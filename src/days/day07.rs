use std::collections::HashMap;

pub const INPUT: &str = include_str!("../../inputs/day07.txt");
pub const EXAMPLE: &str = include_str!("../../inputs/day07_example.txt");

pub fn run(mode: Option<&str>) {
    match mode {
        Some("example") => {
            println!("--- Day 07 (Example) ---");
            println!("Part 1: {:?}", part1(EXAMPLE));
            println!("Part 2: {}", part2(EXAMPLE));
        }
        Some("input") => {
            println!("--- Day 07 (Echter Input) ---");
            println!("Part 1: {:?}", part1(INPUT));
            println!("Part 2: {}", part2(INPUT));
        }
        _ => {
            println!("--- Day 07 ---");
            println!("Part 1 Answer: {:?}", part1(INPUT));
            println!("Part 2 Answer: {}\n", part2(INPUT));
        }
    }
}

#[derive(Debug)]
pub enum Instruction<'a> {
    At { x: i32, y: i32 },
    From { dx: i32, dy: i32, point: &'a str },
    Between { point1: &'a str, point2: &'a str },
}

pub fn solve(
    instruction: &Instruction,
    all_instructions: &HashMap<&str, Instruction>,
) -> (i32, i32) {
    match instruction {
        Instruction::At { x, y } => (*x, *y),
        Instruction::From { dx, dy, point } => {
            let (x, y) = solve(all_instructions.get(point).unwrap(), all_instructions);
            (x + dx, y + dy)
        }
        Instruction::Between { point1, point2 } => {
            let (x1, y1) = solve(all_instructions.get(point1).unwrap(), all_instructions);
            let (x2, y2) = solve(all_instructions.get(point2).unwrap(), all_instructions);
            ((x1 + x2) / 2, (y1 + y2) / 2)
        }
    }
}

pub fn part1(input: &str) -> (i32, i32) {
    let instructions: HashMap<&str, Instruction> = input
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
                    (key, Instruction::At { x, y })
                }
                "between" => (
                    key,
                    Instruction::Between {
                        point1: splits.next().unwrap(),
                        point2: splits.skip(1).next().unwrap(),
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
                            dx,
                            dy,
                            point: splits.next().unwrap(),
                        },
                    )
                }
            }
        })
        .collect();
    // println!("{} Instructions {:?}", instructions.len(), instructions);
    let shovel = instructions.get("SHOVEL").unwrap();
    solve(shovel, &instructions)
}

pub fn part2(input: &str) -> i64 {
    input
        .lines()
        .map(|line| line.parse::<i64>().unwrap_or(0) * 2)
        .sum()
}
