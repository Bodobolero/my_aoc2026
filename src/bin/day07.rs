use std::env;
use advent_of_code::days::day07;

fn main() {
    let args: Vec<String> = env::args().collect();
    let mode = args.get(1).map(|s| s.as_str());
    day07::run(mode);
}
