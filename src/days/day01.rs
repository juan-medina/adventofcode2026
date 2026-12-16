use crate::aoc::Day;

pub struct Day01;

impl Day for Day01 {
    fn number(&self) -> u8 {
        1
    }

    fn part1(&self, _input: &str) -> String {
        "bar".to_string()
    }

    fn part2(&self, _input: &str) -> String {
        "bar".to_string()
    }
}

crate::aoc::day_tests!(Day01);
