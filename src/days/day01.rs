use crate::aoc::Day;

pub struct Day01;

impl Day01 {
    fn solve(&self, _input: &str, part: i32) -> String {
        match part {
            1 => "bar".to_string(),
            2 => "BAR".to_string(),
            _ => "".to_string(),
        }
    }
}

impl Day for Day01 {
    fn number(&self) -> u8 {
        1
    }

    fn part1(&self, input: &str) -> String {
        self.solve(input, 1)
    }

    fn part2(&self, input: &str) -> String {
        self.solve(input, 2)
    }
}

crate::aoc::day_tests!(Day01);
