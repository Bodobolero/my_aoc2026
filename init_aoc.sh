#!/usr/bin/env bash
set -euo pipefail

echo "🚀 Initialisiere Cargo-Projekt im hybriden Lib/Bin-Layout (Tage 1-12)..."
cargo init --lib

# Verzeichnisse anlegen
mkdir -p inputs
mkdir -p src/days
mkdir -p src/bin
mkdir -p benches

# 1. Basis Cargo.toml erstellen
cat << 'EOF' > Cargo.toml
[package]
name = "advent_of_code"
version = "0.1.0"
edition = "2021"

[dependencies]
itertools = "0.15"

[dev-dependencies]
criterion = { version = "0.8", features = ["html_reports"] }

[[bench]]
name = "aoc_bench"
harness = false
EOF

# Binaries für alle 12 Tage in die Cargo.toml eintragen
for i in {1..12}; do
    DAY_STR=$(printf "%02d" $i)
    cat << EOF >> Cargo.toml

[[bin]]
name = "day${DAY_STR}"
path = "src/bin/day${DAY_STR}.rs"
EOF
done

# 2. Library-Schnittstelle definieren (src/lib.rs)
cat << 'EOF' > src/lib.rs
pub mod days;
EOF

# 3. Modul-Zentralregister anlegen (src/days/mod.rs)
echo -n "" > src/days/mod.rs
for i in {1..12}; do
    DAY_STR=$(printf "%02d" $i)
    echo "pub mod day${DAY_STR};" >> src/days/mod.rs
done

# 4. Criterion Benchmark-Datei initialisieren (benches/aoc_bench.rs)
cat << 'EOF' > benches/aoc_bench.rs
use criterion::{black_box, criterion_group, criterion_main, Criterion};
use advent_of_code::days;

EOF

# Benchmark-Funktionen für alle 12 Tage generieren
for i in {1..12}; do
    DAY_STR=$(printf "%02d" $i)
    cat << EOF >> benches/aoc_bench.rs
fn bench_day${DAY_STR}(c: &mut Criterion) {
    let mut group = c.benchmark_group("Day ${DAY_STR}");

    group.bench_function("Part 1", |b| {
        b.iter(|| days::day${DAY_STR}::part1(black_box(days::day${DAY_STR}::INPUT)))
    });

    group.bench_function("Part 2", |b| {
        b.iter(|| days::day${DAY_STR}::part2(black_box(days::day${DAY_STR}::INPUT)))
    });

    group.finish();
}

EOF
done

# Criterion-Makro für alle 12 Tage zusammenbauen
echo -n "criterion_group!(benches," >> benches/aoc_bench.rs
for i in {1..12}; do
    DAY_STR=$(printf "%02d" $i)
    if [ $i -eq 12 ]; then
        echo " bench_day${DAY_STR});" >> benches/aoc_bench.rs
    else
        echo -n " bench_day${DAY_STR}," >> benches/aoc_bench.rs
    fi
done
echo "criterion_main!(benches);" >> benches/aoc_bench.rs

# 5. Individuelle Quellcodedateien und Mock-Inputs für alle 12 Tage erzeugen
for i in {1..12}; do
    DAY_STR=$(printf "%02d" $i)
    
    # Mock-Inputs schreiben (Verhindert Fehler beim Kompilieren mit include_str!)
    echo "0" > "inputs/day${DAY_STR}.txt"
    echo "0" > "inputs/day${DAY_STR}_example.txt"

    # Library-Logik-Datei erzeugen
    cat << EOF > "src/days/day${DAY_STR}.rs"
pub const INPUT: &str = include_str!("../../inputs/day${DAY_STR}.txt");
pub const EXAMPLE: &str = include_str!("../../inputs/day${DAY_STR}_example.txt");

pub fn run(mode: Option<&str>) {
    match mode {
        Some("example") => {
            println!("--- Day ${DAY_STR} (Example) ---");
            println!("Part 1: {}", part1(EXAMPLE));
            println!("Part 2: {}", part2(EXAMPLE));
        }
        Some("input") => {
            println!("--- Day ${DAY_STR} (Echter Input) ---");
            println!("Part 1: {}", part1(INPUT));
            println!("Part 2: {}", part2(INPUT));
        }
        _ => {
            println!("--- Day ${DAY_STR} ---");
            println!("Part 1 Answer: {}", part1(INPUT));
            println!("Part 2 Answer: {}\n", part2(INPUT));
        }
    }
}

pub fn part1(input: &str) -> i64 {
    input
        .lines()
        .map(|line| line.parse::<i64>().unwrap_or(0))
        .sum()
}

pub fn part2(input: &str) -> i64 {
    input
        .lines()
        .map(|line| line.parse::<i64>().unwrap_or(0) * 2)
        .sum()
}
EOF

    # Dünnen Binary-Wrapper erzeugen
    cat << EOF > "src/bin/day${DAY_STR}.rs"
use std::env;
use advent_of_code::days::day${DAY_STR};

fn main() {
    let args: Vec<String> = env::args().collect();
    let mode = args.get(1).map(|s| s.as_str());
    day${DAY_STR}::run(mode);
}
EOF
done

# 6. .gitignore für Puzzle-Inputs absichern
cat << 'EOF' >> .gitignore

# Echte AoC-Inputs niemals ins Git hochladen
/inputs/day*.txt
!/inputs/day*_example.txt
EOF

# 7. Änderungen committen
git add .
git commit -m "Initial commit: Komplettes 12-Tage-Boilerplate im präzisen Lib/Bin-Layout"

echo "✅ Fertig! Das Projekt wurde für alle 12 Tage aufgesetzt."
cargo check