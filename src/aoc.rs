use std::fs;
use std::path::{Path, PathBuf};
use std::time::Instant;

pub trait Day {
    fn number(&self) -> u8;
    fn part1(&self, input: &str) -> String;
    fn part2(&self, input: &str) -> String;
}

fn day_dir(day: u8) -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("data")
        .join(format!("day{day:02}"))
}

fn read_file(path: &Path) -> String {
    fs::read_to_string(path)
        .unwrap_or_else(|err| panic!("Failed to read {}: {err}", path.display()))
        .replace("\r\n", "\n")
}

pub fn read_input(day: u8) -> String {
    read_file(&day_dir(day).join("input.txt"))
}

pub fn run_day(day: &dyn Day) {
    let input = read_input(day.number());

    let start1 = Instant::now();
    let result1 = day.part1(&input);
    let elapsed1 = start1.elapsed();

    let start2 = Instant::now();
    let result2 = day.part2(&input);
    let elapsed2 = start2.elapsed();

    println!("Day {:02}", day.number());
    println!("  Part 1: {result1} ({elapsed1:?})");
    println!("  Part 2: {result2} ({elapsed2:?})");
}

#[cfg(test)]
pub fn read_example_input(day: u8, part: u8) -> String {
    let dir = day_dir(day);
    let part_path = dir.join(format!("example_part{part}.txt"));
    if part_path.exists() {
        read_file(&part_path)
    } else {
        read_file(&dir.join("example.txt"))
    }
}

#[cfg(test)]
pub fn read_expected(day: u8, part: u8) -> String {
    let path = day_dir(day).join(format!("expected_part{part}.txt"));
    read_file(&path)
        .trim_end_matches(&['\r', '\n'][..])
        .to_string()
}

#[cfg(test)]
#[allow(dead_code)]
pub fn assert_part1(day: &dyn Day) {
    let input = read_example_input(day.number(), 1);
    let expected = read_expected(day.number(), 1);
    assert_eq!(
        day.part1(&input),
        expected,
        "Day {:02} Part 1 failed",
        day.number()
    );
}

#[cfg(test)]
#[allow(dead_code)]
pub fn assert_part2(day: &dyn Day) {
    let input = read_example_input(day.number(), 2);
    let expected = read_expected(day.number(), 2);
    assert_eq!(
        day.part2(&input),
        expected,
        "Day {:02} Part 2 failed",
        day.number()
    );
}

macro_rules! day_tests {
    ($day:expr) => {
        crate::aoc::day_tests!($day, part1, part2);
    };
    ($day:expr, part1) => {
        #[cfg(test)]
        mod tests {
            use super::*;

            #[test]
            fn part1() {
                crate::aoc::assert_part1(&$day);
            }
        }
    };
    ($day:expr, part2) => {
        #[cfg(test)]
        mod tests {
            use super::*;

            #[test]
            fn part2() {
                crate::aoc::assert_part2(&$day);
            }
        }
    };
    ($day:expr, part1, part2) => {
        #[cfg(test)]
        mod tests {
            use super::*;

            #[test]
            fn part1() {
                crate::aoc::assert_part1(&$day);
            }

            #[test]
            fn part2() {
                crate::aoc::assert_part2(&$day);
            }
        }
    };
}

pub(crate) use day_tests;
