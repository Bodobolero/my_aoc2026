pub const INPUT: &str = include_str!("../../inputs/day11.txt");
pub const EXAMPLE: &str = include_str!("../../inputs/day11_example.txt");

pub fn run(mode: Option<&str>) {
    match mode {
        Some("example") => {
            println!("--- Day 11 (Example) ---");
            println!("Part 1: {}", part1(EXAMPLE));
            println!("Part 2: {}", part2(EXAMPLE));
        }
        Some("input") => {
            println!("--- Day 11 (Echter Input) ---");
            println!("Part 1: {}", part1(INPUT));
            println!("Part 2: {}", part2(INPUT));
        }
        _ => {
            println!("--- Day 11 ---");
            println!("Part 1 Answer: {}", part1(INPUT));
            println!("Part 2 Answer: {}\n", part2(INPUT));
        }
    }
}

pub fn part1(input: &str) -> i128 {
    let instructions = input
        .lines()
        .map(|line| {
            let mut parts = line.split(' ');
            let operand1 = parts.nth(2).unwrap();
            let operator = parts.next().unwrap();
            let operand2 = parts.next().unwrap();

            if let Some(comp) = parts.nth(2) {
                let op3 = parts.next().unwrap().parse::<i128>().unwrap();
                if comp == ">" {
                    if operand1 == "acc" {
                        let op2 = operand2.parse::<i128>().unwrap();
                        if operator == "-" {
                            Box::new(move |acc| if acc > op3 { acc - op2 } else { acc })
                                as Box<dyn Fn(i128) -> i128>
                        } else {
                            Box::new(move |acc| if acc > op3 { acc + op2 } else { acc })
                                as Box<dyn Fn(i128) -> i128>
                        }
                    } else {
                        let op1 = operand1.parse::<i128>().unwrap();
                        if operator == "-" {
                            Box::new(move |acc| if acc > op3 { op1 - acc } else { acc })
                                as Box<dyn Fn(i128) -> i128>
                        } else {
                            Box::new(move |acc| if acc < op3 { op1 + acc } else { acc })
                                as Box<dyn Fn(i128) -> i128>
                        }
                    }
                } else {
                    if operand1 == "acc" {
                        let op2 = operand2.parse::<i128>().unwrap();
                        if operator == "-" {
                            Box::new(move |acc| if acc < op3 { acc - op2 } else { acc })
                                as Box<dyn Fn(i128) -> i128>
                        } else {
                            Box::new(move |acc| if acc < op3 { acc + op2 } else { acc })
                                as Box<dyn Fn(i128) -> i128>
                        }
                    } else {
                        let op1 = operand1.parse::<i128>().unwrap();
                        if operator == "-" {
                            Box::new(move |acc| if acc < op3 { op1 - acc } else { acc })
                                as Box<dyn Fn(i128) -> i128>
                        } else {
                            Box::new(move |acc| if acc < op3 { op1 + acc } else { acc })
                                as Box<dyn Fn(i128) -> i128>
                        }
                    }
                }
            } else {
                if operand1 == "acc" {
                    let op2 = operand2.parse::<i128>().unwrap();
                    if operator == "-" {
                        Box::new(move |acc| acc - op2) as Box<dyn Fn(i128) -> i128>
                    } else {
                        Box::new(move |acc| acc + op2) as Box<dyn Fn(i128) -> i128>
                    }
                } else {
                    let op1 = operand1.parse::<i128>().unwrap();
                    if operator == "-" {
                        Box::new(move |acc| op1 - acc) as Box<dyn Fn(i128) -> i128>
                    } else {
                        Box::new(move |acc| op1 + acc) as Box<dyn Fn(i128) -> i128>
                    }
                }
            }
        })
        .collect::<Vec<Box<dyn Fn(i128) -> i128>>>();
    let mut acc = 2026;
    for i in instructions {
        acc = i(acc);
        // println!("{acc}");
    }
    acc
}

pub fn part2(input: &str) -> i64 {
    input
        .lines()
        .map(|line| line.parse::<i64>().unwrap_or(0) * 2)
        .sum()
}
