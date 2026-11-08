use advent_of_code::days;
use criterion::{criterion_group, criterion_main, Criterion};
use std::hint::black_box;

fn bench_day01(c: &mut Criterion) {
    let mut group = c.benchmark_group("Day 01");

    group.bench_function("Part 1", |b| {
        b.iter(|| days::day01::part1(black_box(days::day01::INPUT)))
    });

    group.bench_function("Part 2", |b| {
        b.iter(|| days::day01::part2(black_box(days::day01::INPUT)))
    });

    group.finish();
}

fn bench_day02(c: &mut Criterion) {
    let mut group = c.benchmark_group("Day 02");

    group.bench_function("Part 1", |b| {
        b.iter(|| days::day02::part1(black_box(days::day02::INPUT)))
    });

    group.bench_function("Part 2", |b| {
        b.iter(|| days::day02::part2(black_box(days::day02::INPUT)))
    });

    group.finish();
}

fn bench_day03(c: &mut Criterion) {
    let mut group = c.benchmark_group("Day 03");

    group.bench_function("Part 1", |b| {
        b.iter(|| days::day03::part1(black_box(days::day03::INPUT)))
    });

    group.bench_function("Part 2", |b| {
        b.iter(|| days::day03::part2(black_box(days::day03::INPUT)))
    });

    group.finish();
}

fn bench_day04(c: &mut Criterion) {
    let mut group = c.benchmark_group("Day 04");

    group.bench_function("Part 1", |b| {
        b.iter(|| days::day04::part1(black_box(days::day04::INPUT)))
    });

    group.bench_function("Part 2", |b| {
        b.iter(|| days::day04::part2(black_box(days::day04::INPUT)))
    });

    group.finish();
}

fn bench_day05(c: &mut Criterion) {
    let mut group = c.benchmark_group("Day 05");

    group.bench_function("Part 1", |b| {
        b.iter(|| days::day05::part1(black_box(days::day05::INPUT)))
    });

    group.bench_function("Part 2", |b| {
        b.iter(|| days::day05::part2(black_box(days::day05::INPUT)))
    });

    group.finish();
}

fn bench_day06(c: &mut Criterion) {
    let mut group = c.benchmark_group("Day 06");

    group.bench_function("Part 1", |b| {
        b.iter(|| days::day06::part1(black_box(days::day06::INPUT)))
    });

    group.bench_function("Part 2", |b| {
        b.iter(|| days::day06::part2(black_box(days::day06::INPUT)))
    });

    group.finish();
}

fn bench_day07(c: &mut Criterion) {
    let mut group = c.benchmark_group("Day 07");

    group.bench_function("Part 1", |b| {
        b.iter(|| days::day07::part1(black_box(days::day07::INPUT)))
    });

    group.bench_function("Part 2", |b| {
        b.iter(|| days::day07::part2(black_box(days::day07::INPUT)))
    });

    group.finish();
}

fn bench_day08(c: &mut Criterion) {
    let mut group = c.benchmark_group("Day 08");

    group.bench_function("Part 1", |b| {
        b.iter(|| days::day08::part1(black_box(days::day08::INPUT)))
    });

    group.bench_function("Part 2", |b| {
        b.iter(|| days::day08::part2(black_box(days::day08::INPUT)))
    });

    group.finish();
}

fn bench_day09(c: &mut Criterion) {
    let mut group = c.benchmark_group("Day 09");

    group.bench_function("Part 1", |b| {
        b.iter(|| days::day09::part1(black_box(days::day09::INPUT)))
    });

    group.bench_function("Part 2", |b| {
        b.iter(|| days::day09::part2(black_box(days::day09::INPUT)))
    });

    group.finish();
}

fn bench_day10(c: &mut Criterion) {
    let mut group = c.benchmark_group("Day 10");

    group.bench_function("Part 1", |b| {
        b.iter(|| days::day10::part1(black_box(days::day10::INPUT)))
    });

    group.bench_function("Part 2", |b| {
        b.iter(|| days::day10::part2(black_box(days::day10::INPUT)))
    });

    group.finish();
}

fn bench_day11(c: &mut Criterion) {
    let mut group = c.benchmark_group("Day 11");

    group.bench_function("Part 1", |b| {
        b.iter(|| days::day11::part1(black_box(days::day11::INPUT)))
    });

    group.bench_function("Part 2", |b| {
        b.iter(|| days::day11::part2(black_box(days::day11::INPUT)))
    });

    group.finish();
}

fn bench_day12(c: &mut Criterion) {
    let mut group = c.benchmark_group("Day 12");

    group.bench_function("Part 1", |b| {
        b.iter(|| days::day12::part1(black_box(days::day12::INPUT)))
    });

    group.bench_function("Part 2", |b| {
        b.iter(|| days::day12::part2(black_box(days::day12::INPUT)))
    });

    group.finish();
}

criterion_group!(
    benches,
    bench_day01,
    bench_day02,
    bench_day03,
    bench_day04,
    bench_day05,
    bench_day06,
    bench_day07,
    bench_day08,
    bench_day09,
    bench_day10,
    bench_day11,
    bench_day12
);
criterion_main!(benches);
