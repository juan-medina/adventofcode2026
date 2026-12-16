use crate::aoc::Day;

pub struct Day01;

impl Day01 {
    fn solve(&self, _input: &str, part: i32) -> i32 {
        match part {
            1 => 0,
            2 => 0,
            _ => 0,
        }
    }
}

impl Day for Day01 {
    fn number(&self) -> u8 {
        1
    }

    fn part1(&self, input: &str) -> String {
        self.solve(input, 1).to_string()
    }

    fn part2(&self, input: &str) -> String {
        self.solve(input, 2).to_string()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn part1() {
        crate::aoc::assert_part1(&Day01);
    }

    #[test]
    fn part2() {
        crate::aoc::assert_part2(&Day01);
    }

    #[test]
    fn solve_part1() {
        assert_eq!(Day01.solve("foo", 0), 0);
    }

    #[test]
    fn solve_part2() {
        assert_eq!(Day01.solve("foo", 2), 0);
    }

    #[test]
    fn solve_invalid_part() {
        assert_eq!(Day01.solve("foo", 3), 0);
    }
}
