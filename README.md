# Solutions for Advent of code 2026

This year I solved day 1-6,day7 part 1, day 8-12.
The day7 part2 Gauss-Jordan elimination was created by Claude.

For all days I did my own solution manually first.
After I had optimized for performance and was satisfied with the results (max single digit milli-seconds except for day 10 part 2) I asked claude to optimize it further
and usually Claude could improve it by a factor between 2x and 3000x (!!). So this clearly shows that starting this year AI is now better at performance optimizations.
Mostly Claude didn't change the algorithm or approach but used large BitSet/Vector for maps with a limited key space instead of HashMap<K,_> - this was a valuable learning experience (avoiding heap allocations and hash lookups and use direct key vector indexing instead where key space is limited).

The total runtime sum for part1 and part2 of all days 1-12 added up is 55 milliseconds (including Claude's optimizations).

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

| Day / Part | Time |
|---|---|
| 01/1 | 5.708 µs |
| 01/2 | 5.007 µs |
| 02/1 | 830.2 ns |
| 02/2 | 1.414 µs |
| 03/1 | 42.94 µs |
| 03/2 | 2.150 ms |
| 04/1 | 162.8 µs |
| 04/2 | 990.9 µs |
| 05/1 | 5.108 µs |
| 05/2 | 473.6 µs |
| 06/1 | 72.49 µs |
| 06/2 | 94.14 µs |
| 07/1 | 114.35 µs |
| 07/2 | 5.064 ms |
| 08/1 | 352.8 ns |
| 08/2 | 1.042 µs |
| 09/1 | 479.2 µs |
| 09/2 | 6.777 ms |
| 10/1 | 24.87 µs |
| 10/2 | 26.47 ms |
| 11/1 | 14.69 µs |
| 11/2 | 1.555 ms |
| 12/1 | 10.180 ms |
| 12/2 | 316.14 ps |
| **Total** | **≈ 54.55 ms** |

## Benchmark details

Macbook Pro M1 Pro
Apple M1 Pro, 16 GB RAM

```bash
rustc --version
rustc 1.98.0-nightly (f46ec5218 2026-06-30)
```


```bash
cargo bench --bench aoc_bench                    
    Finished `bench` profile [optimized] target(s) in 0.18s
     Running benches/aoc_bench.rs (target/release/deps/aoc_bench-504a7af11325b5c9)
Gnuplot not found, using plotters backend
Day 01/Part 1           time:   [5.6916 µs 5.7081 µs 5.7257 µs]
                        change: [−0.0898% +0.2012% +0.4786%] (p = 0.90 > 0.05)
                        No change in performance detected.
Found 7 outliers among 100 measurements (7.00%)
  4 (4.00%) high mild
  3 (3.00%) high severe
Day 01/Part 2           time:   [5.0040 µs 5.0068 µs 5.0123 µs]
                        change: [−12.596% −12.378% −12.155%] (p = 0.00 < 0.05)
                        Performance has improved.
Found 12 outliers among 100 measurements (12.00%)
  1 (1.00%) low severe
  2 (2.00%) low mild
  3 (3.00%) high mild
  6 (6.00%) high severe

Day 02/Part 1           time:   [818.23 ns 830.15 ns 847.12 ns]
                        change: [+1.0382% +10.256% +22.749%] (p = 0.63 > 0.05)
                        No change in performance detected.
Found 13 outliers among 100 measurements (13.00%)
  6 (6.00%) high mild
  7 (7.00%) high severe
Day 02/Part 2           time:   [1.4084 µs 1.4144 µs 1.4212 µs]
                        change: [+0.9330% +1.2588% +1.6337%] (p = 0.06 > 0.05)
                        No change in performance detected.
Found 4 outliers among 100 measurements (4.00%)
  4 (4.00%) high mild

Day 03/Part 1           time:   [42.461 µs 42.936 µs 43.587 µs]
                        change: [+1.0580% +1.8678% +2.9334%] (p = 0.00 < 0.05)
                        Performance has regressed.
Found 9 outliers among 100 measurements (9.00%)
  3 (3.00%) high mild
  6 (6.00%) high severe
Day 03/Part 2           time:   [2.1461 ms 2.1497 ms 2.1544 ms]
                        change: [−0.9788% −0.7843% −0.5035%] (p = 0.00 < 0.05)
                        Change within noise threshold.
Found 19 outliers among 100 measurements (19.00%)
  3 (3.00%) high mild
  16 (16.00%) high severe

Day 04/Part 1           time:   [161.45 µs 162.78 µs 164.67 µs]
                        change: [−10.933% −8.7354% −6.4260%] (p = 0.02 < 0.05)
                        Performance has improved.
Found 4 outliers among 100 measurements (4.00%)
  2 (2.00%) high mild
  2 (2.00%) high severe
Day 04/Part 2           time:   [979.46 µs 990.86 µs 1.0085 ms]
                        change: [+0.2894% +1.1170% +2.5379%] (p = 0.41 > 0.05)
                        No change in performance detected.
Found 5 outliers among 100 measurements (5.00%)
  2 (2.00%) high mild
  3 (3.00%) high severe

Day 05/Part 1           time:   [5.0559 µs 5.1079 µs 5.1705 µs]
                        change: [+45.489% +46.118% +46.966%] (p = 0.00 < 0.05)
                        Performance has regressed.
Found 9 outliers among 100 measurements (9.00%)
  1 (1.00%) low mild
  4 (4.00%) high mild
  4 (4.00%) high severe
Day 05/Part 2           time:   [472.03 µs 473.55 µs 475.42 µs]
                        change: [−2.9908% −2.6207% −2.2567%] (p = 0.00 < 0.05)
                        Performance has improved.
Found 19 outliers among 100 measurements (19.00%)
  3 (3.00%) high mild
  16 (16.00%) high severe

Day 06/Part 1           time:   [72.280 µs 72.486 µs 72.690 µs]
                        change: [+1.1474% +1.5301% +1.8858%] (p = 0.00 < 0.05)
                        Performance has regressed.
Found 1 outliers among 100 measurements (1.00%)
  1 (1.00%) high mild
Day 06/Part 2           time:   [93.578 µs 94.139 µs 94.736 µs]
                        change: [−1.5085% −0.8189% −0.1656%] (p = 0.02 < 0.05)
                        Change within noise threshold.
Found 3 outliers among 100 measurements (3.00%)
  3 (3.00%) high mild

Day 07/Part 1           time:   [114.09 µs 114.35 µs 114.61 µs]
                        change: [−3.1887% −2.4339% −1.6630%] (p = 0.14 > 0.05)
                        No change in performance detected.
Found 2 outliers among 100 measurements (2.00%)
  1 (1.00%) high mild
  1 (1.00%) high severe
Day 07/Part 2           time:   [5.0345 ms 5.0637 ms 5.0922 ms]
                        change: [+5.9043% +6.8513% +7.8372%] (p = 0.03 < 0.05)
                        Performance has regressed.

Day 08/Part 1           time:   [351.71 ns 352.81 ns 353.99 ns]
                        change: [−2.1673% −0.4508% +1.3624%] (p = 0.80 > 0.05)
                        No change in performance detected.
Found 3 outliers among 100 measurements (3.00%)
  3 (3.00%) high mild
Day 08/Part 2           time:   [1.0395 µs 1.0424 µs 1.0455 µs]
                        change: [−0.0065% +0.7989% +1.5949%] (p = 0.49 > 0.05)
                        No change in performance detected.
Found 5 outliers among 100 measurements (5.00%)
  4 (4.00%) high mild
  1 (1.00%) high severe

Day 09/Part 1           time:   [477.81 µs 479.22 µs 480.73 µs]
                        change: [−2.4595% −1.7523% −1.0599%] (p = 0.02 < 0.05)
                        Performance has improved.
Found 9 outliers among 100 measurements (9.00%)
  4 (4.00%) high mild
  5 (5.00%) high severe
Day 09/Part 2           time:   [6.7399 ms 6.7770 ms 6.8255 ms]
                        change: [−0.6497% +0.6427% +2.0134%] (p = 0.81 > 0.05)
                        No change in performance detected.
Found 15 outliers among 100 measurements (15.00%)
  5 (5.00%) low mild
  4 (4.00%) high mild
  6 (6.00%) high severe

Day 10/Part 1           time:   [24.751 µs 24.874 µs 25.022 µs]
                        change: [−4.7864% −4.0535% −3.2132%] (p = 0.01 < 0.05)
                        Performance has improved.
Found 6 outliers among 100 measurements (6.00%)
  2 (2.00%) high mild
  4 (4.00%) high severe
Day 10/Part 2           time:   [26.379 ms 26.465 ms 26.548 ms]
                        change: [−0.8780% −0.4899% −0.1027%] (p = 0.38 > 0.05)
                        No change in performance detected.

Day 11/Part 1           time:   [14.650 µs 14.687 µs 14.742 µs]
                        change: [−0.4522% +0.5373% +1.5188%] (p = 0.89 > 0.05)
                        No change in performance detected.
Found 6 outliers among 100 measurements (6.00%)
  3 (3.00%) high mild
  3 (3.00%) high severe
Benchmarking Day 11/Part 2: Warming up for 3.0000 s
Warning: Unable to complete 100 samples in 5.0s. You may wish to increase target time to 7.9s, enable flat sampling, or reduce sample count to 50.
Day 11/Part 2           time:   [1.5516 ms 1.5548 ms 1.5588 ms]
                        change: [+0.9952% +1.2512% +1.5075%] (p = 0.01 < 0.05)
                        Change within noise threshold.
Found 1 outliers among 100 measurements (1.00%)
  1 (1.00%) high mild

Day 12/Part 1           time:   [10.091 ms 10.180 ms 10.327 ms]
                        change: [−1.2160% −0.0166% +1.6316%] (p = 0.52 > 0.05)
                        No change in performance detected.
Found 4 outliers among 100 measurements (4.00%)
  1 (1.00%) high mild
  3 (3.00%) high severe
Day 12/Part 2           time:   [315.62 ps 316.14 ps 316.76 ps]
                        change: [−2.4168% −1.8750% −1.3157%] (p = 0.01 < 0.05)
                        Performance has improved.
Found 9 outliers among 100 measurements (9.00%)
  1 (1.00%) low mild
  2 (2.00%) high mild
  6 (6.00%) high severe

```