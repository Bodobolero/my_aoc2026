# Solutions for Advent of code 2026

This year I solved day 1-6,day7 part 1, day 8-10.
The rest of the solutions comes from Claude (e.g. the Gauss-Jordan elimination on day7 part2).

For all days I did my own solution manually first.
After I had optimized for performance and was satisfied with the results (max single digit milli-seconds except for day 10 part 2) I asked claude to optimize it further
and usually Claude could improve it by a factor between 2x and 3000x (!!). So this clearly shows that starting this year AI is now better at performance optimizations.
Mostly Claude didn't change the algorithm or approach but used large BitSet/Vector for maps with a limited key space instead of HashMap<K,_> - this was a valuable learning experience (avoiding heap allocations and hash lookups and use direct key vector indexing instead where key space is limited).

The total runtime for part1 and part2 of all days 1-12 added up is <todo>> milliseconds (including Claude's optimizations).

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