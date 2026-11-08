# Solutions for Advent of code 2026

This year I solved day 1-todo.
The total runtime for part1 and part2 of all days 1-12 added up is todo milliseconds.

The inputs I used to run the benchmarks are not part of this repository
as this would violate the advent of code license terms.
The inputs in this repository are those given in the
examples available on the advent of code website.

## How to use

Copy input for day into inputs/dayxx.txt
Copy example input for day into inputs/dayxx_example.txt
Implement solution in src/days/dayxx.rs

```bash
# faster syntax check than compile/run
cargo check --bin day04
# run on example input to check for correctness of solutio
cargo run --bin day04 -- example
# run on input to validate solution
cargo run --bin day04 -- input
# measure performance quickly
cargo bench --bench aoc_bench -- "Day 04" --quick
# measure performance
cargo bench --bench aoc_bench -- "Day 04"
# perf for only part 2 
cargo bench --bench aoc_bench -- "Day 04/Part 2"
# perf for all days - before reporting don't forget to deactivate Mac power saving
cargo bench --bench aoc_bench
```

## Benchmarks

todo

## Benchmark details

Macbook Pro M1 Pro
Apple M1 Pro, 16 GB RAM

```bash
rustc --version
rustc 1.98.0-nightly (f46ec5218 2026-06-30)
```


```bash
# todo
```