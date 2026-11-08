use std::env;
use advent_of_code::days::day03;

fn main() {
    let args: Vec<String> = env::args().collect();
    let mode = args.get(1).map(|s| s.as_str());
    day03::run(mode);
}
