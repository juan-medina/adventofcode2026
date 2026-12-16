# Advent of Code 2026

This repository contains solutions for [Advent of Code 2026](https://adventofcode.com/2026), implemented in Rust.

## Project Structure

- `src/` - Source code for each day's challenge
  - `days/` - Individual day solution files (e.g., `day01.rs`)
  - `main.rs` - Entry point for running solutions
- `data/` - Input files for each day (e.g., `01.txt`)
- `test/` - Unit tests for each day's solution

## Getting Started

### Prerequisites

- [Rust](https://www.rust-lang.org/tools/install) (1.85+ for Rust 2024 edition) and Cargo

### Install Dependencies

Cargo automatically fetches and builds dependencies declared in `Cargo.toml`:

```sh
cargo build
```

### Running a Solution

> [!NOTE]
> Personal puzzle inputs are gitignored (`data/**/input.txt`) per Advent of Code guidelines. Before running a day, place your personal input in `data/dayXX/input.txt` (e.g., `data/day01/input.txt`).

To run the solution for a specific day (e.g., Day 1):

```sh
cargo run -- 1
```

For optimized release builds:

```sh
cargo run --release -- 1
```

### Running Tests

Run all tests:

```sh
cargo test
```

Run tests for a specific day (e.g., Day 1):

```sh
cargo test day01
```

Run a single part within a day (e.g., Day 1 Part 1 or Part 2):

```sh
cargo test day01::tests::part1
cargo test day01::tests::part2
```

## License

This project is licensed under the terms of the [MIT License](LICENSE).