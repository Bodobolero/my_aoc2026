pub const INPUT: &str = include_str!("../../inputs/day08.txt");
pub const EXAMPLE: &str = include_str!("../../inputs/day08_example.txt");

pub fn run(mode: Option<&str>) {
    match mode {
        Some("example") => {
            println!("--- Day 08 (Example) ---");
            println!("Part 1: {}", part1(EXAMPLE));
            println!("Part 2: {}", part2(EXAMPLE));
        }
        Some("input") => {
            println!("--- Day 08 (Echter Input) ---");
            println!("Part 1: {}", part1(INPUT));
            println!("Part 2: {}", part2(INPUT));
        }
        _ => {
            println!("--- Day 08 ---");
            println!("Part 1 Answer: {}", part1(INPUT));
            println!("Part 2 Answer: {}\n", part2(INPUT));
        }
    }
}

pub fn part1(input: &str) -> String {
    let mut lines = input.lines();
    let seed = lines.next().unwrap().split(' ').nth(1).unwrap().as_bytes();
    let start = lines
        .next()
        .unwrap()
        .split(' ')
        .nth(2)
        .unwrap()
        .parse::<usize>()
        .unwrap();
    let length = lines
        .next()
        .unwrap()
        .split(' ')
        .nth(2)
        .unwrap()
        .parse::<usize>()
        .unwrap();

    let mut buf: Vec<u8> = Vec::with_capacity(start + length);

    for i in 0..seed.len() {
        buf.push(seed[i]);
    }
    let mut n = 1usize;

    loop {
        for i in (n - 1..n - 1 + n).rev() {
            buf.push(buf[i]);
        }
        if buf.len() >= start + length {
            // println!("{}", String::from_utf8_lossy(&buf));
            return String::from_utf8_lossy(&buf[start - 1..start + length - 1]).into_owned();
        }

        n += 1;
    }
}
// abcdeacbedccaedebcaecdebcaaccdebcdeaccdebbedeaccdeacbedeaccdceacbedeacc
// abcdeacbedccaedebcaecdebcaaccdebcdeaccdebbedeaccdeacbedeaccdceacbedeacc

pub fn part2(input: &str) -> String {
    let base = 100000000000000usize;
    //let base = 0usize;
    let mut lines = input.lines();
    let seed = lines.next().unwrap().split(' ').nth(1).unwrap().as_bytes();
    let start = lines
        .next()
        .unwrap()
        .split(' ')
        .nth(2)
        .unwrap()
        .parse::<usize>()
        .unwrap();
    let length = lines
        .next()
        .unwrap()
        .split(' ')
        .nth(2)
        .unwrap()
        .parse::<usize>()
        .unwrap();
    let mut sum = seed.len() - 1;
    let mut n = 1usize;
    let mut bounds: Vec<usize> = Vec::with_capacity(16 * 1000 * 1000);
    while sum < base + start + length {
        bounds.push(sum + 1);
        sum += n;
        n += 1;
    }
    bounds.push(sum + 1);
    // println!("bounds {:?}", bounds);

    let mut result: Vec<u8> = Vec::with_capacity(length);
    for pos in base + start - 1..base + start + length - 1 {
        let mut current = pos;
        while current > seed.len() - 1 {
            let mut boundary = bounds.len();
            // determine its position within the interval
            while bounds[boundary - 1] > current {
                boundary -= 1;
            }
            let size = bounds[boundary] - bounds[boundary - 1];
            let nth = current - bounds[boundary - 1];
            // println!(
            //     "pos {} is in interval [{},{}] with size {} at position {}",
            //     current,
            //     bounds[boundary - 1],
            //     bounds[boundary],
            //     size,
            //     nth
            // );
            current = size - 1 + (size - nth - 1);
        }
        result.push(seed[current]);
    }
    // bounds[i-1]+i=bounds[i]
    // for each target character:
    // determine its position within the interval, then walk backwards until pos is in interval 0..seed.len() and determine the char
    String::from_utf8_lossy(&result).to_string()
}
