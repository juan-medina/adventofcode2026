use std::collections::HashSet;

use crate::aoc::Day;

pub struct Day03;

impl Day for Day03 {
    fn number(&self) -> u8 {
        3
    }

    fn part1(&self, input: &str) -> String {
        Self::solve(input, false)
    }

    fn part2(&self, input: &str) -> String {
        Self::solve(input, true)
    }
}

impl Day03 {
    fn solve(input: &str, allow_rotation: bool) -> String {
        let trees = Self::parse_trees(input);
        let lookup: HashSet<(i32, i32)> = trees.iter().copied().collect();

        let mut count = 0usize;
        for (i, &(r1, c1)) in trees.iter().enumerate() {
            for &(r2, c2) in &trees[i + 1..] {
                if !allow_rotation && r2 != r1 {
                    break;
                }
                if c2 <= c1 {
                    continue;
                }
                let dr = r2 - r1;
                let dc = c2 - c1;
                if lookup.contains(&(r1 + dc, c1 - dr)) && lookup.contains(&(r2 + dc, c2 - dr)) {
                    count += 1;
                }
            }
        }
        count.to_string()
    }

    fn parse_trees(input: &str) -> Vec<(i32, i32)> {
        let mut trees = Vec::new();
        for (r, line) in input.lines().enumerate() {
            for (c, b) in line.bytes().enumerate() {
                if b == b'#' {
                    trees.push((r as i32, c as i32));
                }
            }
        }
        trees
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn part1() {
        crate::aoc::assert_part1(&Day03);
    }

    #[test]
    fn part2() {
        crate::aoc::assert_part2(&Day03);
    }

    #[test]
    fn parse_trees() {
        #[rustfmt::skip]
        let trees = Day03::parse_trees(concat!(
            "..##\n",
            "#..#\n",
            ".#.#\n",
        ));
        assert_eq!(trees, vec![(0, 2), (0, 3), (1, 0), (1, 3), (2, 1), (2, 3)]);

        #[rustfmt::skip]
        let no_trailing = Day03::parse_trees(concat!(
            "..##\n",
            "#..#",
        ));
        assert_eq!(no_trailing, vec![(0, 2), (0, 3), (1, 0), (1, 3)]);

        assert_eq!(Day03::parse_trees(""), Vec::<(i32, i32)>::new());
    }

    #[test]
    fn rotated_squares() {
        #[rustfmt::skip]
        let axis = concat!(
            "#...#\n",
            ".....\n",
            ".....\n",
            ".....\n",
            "#...#\n",
        );
        assert_eq!(Day03.part1(axis), "1");
        assert_eq!(Day03.part2(axis), "1");

        #[rustfmt::skip]
        let tilted = concat!(
            ".#...\n",
            "....#\n",
            ".....\n",
            "#....\n",
            "...#.\n",
        );
        assert_eq!(Day03.part1(tilted), "0");
        assert_eq!(Day03.part2(tilted), "1");

        #[rustfmt::skip]
        let two_rotated = concat!(
            "..#....\n",
            "....#..\n",
            ".#....#\n",
            "...#...\n",
            "#....#.\n",
            "..#....\n",
            "....#..\n",
        );
        assert_eq!(Day03.part1(two_rotated), "0");
        assert_eq!(Day03.part2(two_rotated), "6");
    }
}
