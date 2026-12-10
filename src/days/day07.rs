use std::collections::HashMap;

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

pub fn solve2<'a>(
    instruction: &Instruction<'a>,
    values: &HashMap<&str, (i32, i32)>,
) -> Option<(&'a str, (i32, i32))> {
    // println!("solve instruction {:?}", instruction);
    match instruction {
        Instruction::At { key, x, y } => Some((key, (*x, *y))),
        Instruction::From { key, dx, dy, point } => {
            if let Some((x, y)) = values.get(point) {
                Some((*key, (x + dx, y + dy)))
            } else if let Some((x, y)) = values.get(key) {
                Some((*point, (x - dx, y - dy)))
            } else {
                println!(" could not solve instruction {:?}", instruction);
                None
            }
        }
        Instruction::Between {
            key,
            point1,
            point2,
        } => {
            let p1 = values.get(point1);
            let p2 = values.get(point2);
            let keyval = values.get(key);
            match (p1, p2, keyval) {
                (Some((x1, y1)), Some((x2, y2)), _) => Some((*key, ((x1 + x2) / 2, (y1 + y2) / 2))),
                (_, Some((x2, y2)), Some((x1, y1))) => Some((*point1, (x1 * 2 - x2, y1 * 2 - y2))),
                (Some((x2, y2)), _, Some((x1, y1))) => {
                    Some((*point2, (x2 + (x1 - x2) * 2, y2 + (y1 - y2) * 2)))
                }
                _ => {
                    println!(" could not solve instruction {:?}", instruction);
                    None
                }
            }
        }
    }
}

pub fn part2(input: &str) -> (i32, i32) {
    let mut instructions = parse2(input);
    let mut values: HashMap<&str, (i32, i32)> = HashMap::with_capacity(instructions.len() * 2);
    let mut result = None;
    while result.is_none() {
        let mut progressed = false;
        println!("solved {} values: {:?}", values.len(), values);
        instructions.retain(|inst| {
            if result.is_some() {
                return true; // Skip remaining work once found
            }
            if let Some((k, (x, y))) = solve2(inst, &values) {
                if k == "X" {
                    result = Some((x, y));
                } else {
                    println!(
                        "  solved key {:?} for instruction {:?} with value {:?} ",
                        k,
                        inst,
                        (x, y)
                    );
                    values.insert(k, (x, y));
                    progressed = true;
                }
                false // Remove this instruction
            } else {
                true // Keep this instruction
            }
        });
        if result.is_none() && !progressed {
            panic!("can not find a solution");
        }
    }
    result.unwrap()
}
