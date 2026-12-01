pub const INPUT: &str = include_str!("../../inputs/day01.txt");
pub const EXAMPLE: &str = include_str!("../../inputs/day01_example.txt");

pub fn run(mode: Option<&str>) {
    match mode {
        Some("example") => {
            println!("--- Day 01 (Example) ---");
            println!("Part 1: {}", part1(EXAMPLE));
            println!("Part 2: {}", part2(EXAMPLE));
        }
        Some("input") => {
            println!("--- Day 01 (Echter Input) ---");
            println!("Part 1: {}", part1(INPUT));
            println!("Part 2: {}", part2(INPUT));
        }
        _ => {
            println!("--- Day 01 ---");
            println!("Part 1 Answer: {}", part1(INPUT));
            println!("Part 2 Answer: {}\n", part2(INPUT));
        }
    }
}

pub fn part1(input: &str) -> usize {
    // map 3-digit decimals to number of occurrences
    // array is more efficient and avoids heap allocations for small n
    const TOP_N: usize = 3;
    let mut occurrences = [0usize; 1000];
    for line in input.lines() {
        let num = line.parse::<usize>().unwrap();
        occurrences[num] += 1;
    }
    // directly determining top n counts for small n in one pass is more efficent than sorting
    let mut top_occurrences = [(0usize, 0usize); TOP_N];
    'outer: for (i, count) in occurrences.iter().enumerate() {
        for j in 0..TOP_N {
            if *count > top_occurrences[j].1 {
                // shift 2nd to nth-1 to the right
                for i in (j..TOP_N - 1).rev() {
                    top_occurrences[i + 1] = top_occurrences[i];
                }
                // add new top count
                top_occurrences[j] = (i, *count);
                continue 'outer;
            }
        }
    }
    top_occurrences.iter().map(|(i, _count)| *i).product()
}

pub fn part2(input: &str) -> usize {
    // map 3-digit decimals to number of occurrences
    // array is more efficient and avoids heap allocations for small n
    const TOP_N: usize = 3;
    let mut occurrences = [0usize; 1000];
    for line in input.lines() {
        let num = line.parse::<usize>().unwrap();
        occurrences[num] += 1;
    }
    // directly determining least n counts for small n in one pass is more efficent than sorting
    let mut least_occurrences = [(0usize, usize::MAX); TOP_N];
    'outer: for (i, count) in occurrences.iter().enumerate() {
        for j in 0..TOP_N {
            if *count > 0 && *count < least_occurrences[j].1 {
                // shift 2nd to nth-1 to the right
                for i in (j..TOP_N - 1).rev() {
                    least_occurrences[i + 1] = least_occurrences[i];
                }
                // add new top count
                least_occurrences[j] = (i, *count);
                continue 'outer;
            }
        }
    }
    least_occurrences.iter().map(|(i, _count)| *i).product()
}
