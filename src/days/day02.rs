use crate::aoc::Day;

const COLORS: usize = 6;

pub struct Day02;

impl Day for Day02 {
    fn number(&self) -> u8 {
        2
    }

    fn part1(&self, input: &str) -> String {
        let mut program = Self::parse_steps(input);
        Self::solve(|_| program.next())
    }

    fn part2(&self, input: &str) -> String {
        let mut remaining = [0usize; COLORS];
        for color in Self::parse_steps(input) {
            remaining[color] += 1;
        }
        Self::solve(|current| Self::furthest_available(current, &mut remaining))
    }
}

impl Day02 {
    fn parse_steps(input: &str) -> impl Iterator<Item = usize> {
        input.trim().chars().map(Self::parse_color)
    }

    fn parse_color(c: char) -> usize {
        match c {
            'r' => 0,
            'o' => 1,
            'y' => 2,
            'g' => 3,
            'b' => 4,
            'v' => 5,
            _ => panic!("Invalid color: {c}"),
        }
    }

    fn solve(mut choose_next: impl FnMut(usize) -> Option<usize>) -> String {
        let mut current = 0; // start at red
        let mut steps = 0;
        while let Some(next) = choose_next(current) {
            steps += Self::walk(current, next);
            current = next;
        }
        steps.to_string()
    }

    fn furthest_available(current: usize, remaining: &mut [usize; COLORS]) -> Option<usize> {
        let target = (1..=COLORS)
            .rev()
            .map(|distance| Self::target_at_distance(current, distance))
            .find(|&target| remaining[target] > 0)?;
        remaining[target] -= 1;
        Some(target)
    }

    fn walk(current: usize, to: usize) -> usize {
        (to + COLORS - current - 1) % COLORS + 1
    }

    fn target_at_distance(current: usize, distance: usize) -> usize {
        (current + distance) % COLORS
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn part1() {
        crate::aoc::assert_part1(&Day02);
    }

    #[test]
    fn part2() {
        crate::aoc::assert_part2(&Day02);
    }

    #[test]
    fn walk() {
        assert_eq!(Day02::walk(0, 1), 1);
        assert_eq!(Day02::walk(1, 4), 3);
        assert_eq!(Day02::walk(4, 4), 6);
        assert_eq!(Day02::walk(4, 5), 1);
        assert_eq!(Day02::walk(5, 4), 5);
    }

    #[test]
    fn target_at_distance() {
        assert_eq!(Day02::target_at_distance(0, 6), 0);
        assert_eq!(Day02::target_at_distance(0, 5), 5);
        assert_eq!(Day02::target_at_distance(1, 5), 0);
        for current in 0..COLORS {
            for distance in 1..=COLORS {
                let target = Day02::target_at_distance(current, distance);
                assert_eq!(Day02::walk(current, target), distance);
            }
        }
    }
}
