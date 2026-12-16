use crate::aoc::Day;

pub struct Day01;

impl Day01 {
    fn solve(&self, input: &str, part: i32) -> String {
        match part {
            1 => [input, "bar"].concat(),
            2 => ["bar", input].concat(),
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

#[cfg(test)]
mod unit_tests {
    use super::*;

    #[test]
    fn solve_part1() {
        assert_eq!(Day01.solve("foo", 1), "foobar");
    }

    #[test]
    fn solve_part2() {
        assert_eq!(Day01.solve("foo", 2), "barfoo");
    }

    #[test]
    fn solve_invalid_part() {
        assert_eq!(Day01.solve("foo", 3), "");
    }
}
