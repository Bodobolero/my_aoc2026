use std::cmp::max;
use std::cmp::min;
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

pub fn part1(input: &str) -> i64 {
    let instructions = input
        .lines()
        .map(|line| {
            let mut parts = line.split(' ');
            let operand1 = parts.nth(2).unwrap();
            let operator = parts.next().unwrap();
            let operand2 = parts.next().unwrap();

            if let Some(comp) = parts.nth(2) {
                let op3 = parts.next().unwrap().parse::<i64>().unwrap();
                if comp == ">" {
                    if operand1 == "acc" {
                        let op2 = operand2.parse::<i64>().unwrap();
                        if operator == "-" {
                            Box::new(move |acc| if acc > op3 { acc - op2 } else { acc })
                                as Box<dyn Fn(i64) -> i64>
                        } else {
                            Box::new(move |acc| if acc > op3 { acc + op2 } else { acc })
                                as Box<dyn Fn(i64) -> i64>
                        }
                    } else {
                        let op1 = operand1.parse::<i64>().unwrap();
                        if operator == "-" {
                            Box::new(move |acc| if acc > op3 { op1 - acc } else { acc })
                                as Box<dyn Fn(i64) -> i64>
                        } else {
                            Box::new(move |acc| if acc < op3 { op1 + acc } else { acc })
                                as Box<dyn Fn(i64) -> i64>
                        }
                    }
                } else {
                    if operand1 == "acc" {
                        let op2 = operand2.parse::<i64>().unwrap();
                        if operator == "-" {
                            Box::new(move |acc| if acc < op3 { acc - op2 } else { acc })
                                as Box<dyn Fn(i64) -> i64>
                        } else {
                            Box::new(move |acc| if acc < op3 { acc + op2 } else { acc })
                                as Box<dyn Fn(i64) -> i64>
                        }
                    } else {
                        let op1 = operand1.parse::<i64>().unwrap();
                        if operator == "-" {
                            Box::new(move |acc| if acc < op3 { op1 - acc } else { acc })
                                as Box<dyn Fn(i64) -> i64>
                        } else {
                            Box::new(move |acc| if acc < op3 { op1 + acc } else { acc })
                                as Box<dyn Fn(i64) -> i64>
                        }
                    }
                }
            } else {
                if operand1 == "acc" {
                    let op2 = operand2.parse::<i64>().unwrap();
                    if operator == "-" {
                        Box::new(move |acc| acc - op2) as Box<dyn Fn(i64) -> i64>
                    } else {
                        Box::new(move |acc| acc + op2) as Box<dyn Fn(i64) -> i64>
                    }
                } else {
                    let op1 = operand1.parse::<i64>().unwrap();
                    if operator == "-" {
                        Box::new(move |acc| op1 - acc) as Box<dyn Fn(i64) -> i64>
                    } else {
                        Box::new(move |acc| op1 + acc) as Box<dyn Fn(i64) -> i64>
                    }
                }
            }
        })
        .collect::<Vec<Box<dyn Fn(i64) -> i64>>>();
    let mut acc = 2026;
    for i in instructions {
        acc = i(acc);
        // println!("{acc}");
    }
    acc
}

pub struct Instruction {
    multiplier: i64, // 1 or -1 -> acc or -acc
    delta: i64,
    has_condition: bool,
    cond_is_lower: bool,
    comp: i64,
}

pub fn merge_intervals(new_results: &mut [(i64, i64)], results: &mut Vec<(i64, i64)>) {
    new_results.sort_unstable();
    let mut pos1 = 0usize;
    while pos1 < new_results.len() {
        let mut pos2 = pos1 + 1;
        while pos2 < new_results.len() && new_results[pos2].0 <= new_results[pos1].1 + 1 {
            pos2 += 1;
        }
        results.push((new_results[pos1].0, new_results[pos2 - 1].1));
        pos1 = pos2;
    }
}

pub fn part2(input: &str) -> i64 {
    let instructions = input
        .lines()
        .map(|line| {
            let mut parts = line.split(' ');
            let operand1 = parts.nth(2).unwrap();
            let operator = parts.next().unwrap();
            let operand2 = parts.next().unwrap();
            let (delta, multiplier) = if operator == "-" {
                if operand1 == "acc" {
                    (-operand2.parse::<i64>().unwrap(), 1i64)
                } else {
                    (operand1.parse::<i64>().unwrap(), -1i64)
                }
            } else {
                if operand1 == "acc" {
                    (operand2.parse::<i64>().unwrap(), 1i64)
                } else {
                    (operand1.parse::<i64>().unwrap(), 1i64)
                }
            };
            let mut has_condition = false;
            let mut comp = 0i64;
            let mut cond_is_lower = false;
            if let Some(comparator) = parts.nth(2) {
                has_condition = true;
                comp = parts.next().unwrap().parse::<i64>().unwrap();
                if comparator == "<" {
                    cond_is_lower = true;
                };
            };

            Instruction {
                multiplier,
                delta,
                has_condition,
                cond_is_lower,
                comp,
            }
        })
        .collect::<Vec<Instruction>>();
    let mut results: Vec<(i64, i64)> = Vec::new();
    results.push((2026, 2026));
    for (index, i) in instructions.iter().enumerate().rev() {
        let mut new_results: Vec<(i64, i64)> = Vec::with_capacity(1024 * 1024);
        for (start, end) in &results {
            let (s1, s2) = (
                (*start - i.delta) / i.multiplier,
                (*end - i.delta) / i.multiplier,
            );
            let new = (min(s1, s2), max(s1, s2));
            if i.has_condition {
                if i.cond_is_lower {
                    // all values in [start..end] that are >= i.comp stayed unchanged
                    if *start >= i.comp {
                        new_results.push((*start, *end));
                    } else if *end >= i.comp {
                        // push all values from [i.comp, end]
                        new_results.push((i.comp, *end));
                    }
                    // in addition all values in [new.0, new.1] < i.comp
                    if new.1 < i.comp {
                        new_results.push(new);
                    } else if new.0 < i.comp {
                        new_results.push((new.0, i.comp - 1));
                    }
                } else {
                    // i.cond_is_higher
                    // all values in [start..end] that are <= i.comp stayed unchanged
                    if *end <= i.comp {
                        new_results.push((*start, *end));
                    } else if *start <= i.comp {
                        // push all values from [start, i.comp]
                        new_results.push((*start, i.comp));
                    }
                    // in addition all values in [new.0, new.1] > i.comp
                    if new.0 > i.comp {
                        new_results.push(new);
                    } else if new.1 > i.comp {
                        new_results.push((i.comp + 1, new.1));
                    }
                }
            } else {
                new_results.push(new);
            }
        }
        // println!(
        //     "instruction {} has {} new results before merging",
        //     index,
        //     new_results.len()
        // );
        results.clear();
        merge_intervals(&mut new_results, &mut results);
        // println!(
        //     "instruction {} has {} results after merging ",
        //     index,
        //     results.len()
        // );
    }
    results.iter().map(|(start, end)| *end - *start + 1).sum()
}

// idea to make it scalable: store intervals in results instead of individiual numbers
