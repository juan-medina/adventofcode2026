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
        let grid = Grid::parse(input);
        let trees = grid.trees();

        let mut count = 0usize;
        for (i, &(r1, c1)) in trees.iter().enumerate() {
            let max_r2 = if allow_rotation { r1 + c1 } else { r1 };
            for &(r2, c2) in &trees[i + 1..] {
                if r2 > max_r2 {
                    break;
                }
                if c2 <= c1 {
                    continue;
                }
                let dr = r2 - r1;
                let dc = c2 - c1;
                if r2 + dc < grid.rows
                    && grid.is_tree(r1 + dc, c1 - dr)
                    && grid.is_tree(r2 + dc, c2 - dr)
                {
                    count += 1;
                }
            }
        }
        count.to_string()
    }
}

struct Grid<'a> {
    bytes: &'a [u8],
    rows: usize,
    cols: usize,
    stride: usize,
}

impl<'a> Grid<'a> {
    fn parse(input: &'a str) -> Self {
        let bytes = input.as_bytes();
        let cols = bytes.iter().position(|&b| b == b'\n').unwrap();
        let stride = cols + 1;
        let rows = (bytes.len() + 1) / stride;
        Self {
            bytes,
            rows,
            cols,
            stride,
        }
    }

    fn trees(&self) -> Vec<(usize, usize)> {
        let mut trees = Vec::new();
        for r in 0..self.rows {
            let row = &self.bytes[r * self.stride..r * self.stride + self.cols];
            for (c, &b) in row.iter().enumerate() {
                if b == b'#' {
                    trees.push((r, c));
                }
            }
        }
        trees
    }

    fn is_tree(&self, row: usize, col: usize) -> bool {
        self.bytes[row * self.stride + col] == b'#'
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
        let trees = Grid::parse(concat!(
            "..##\n",
            "#..#\n",
            ".#.#\n",
        ))
        .trees();
        assert_eq!(trees, vec![(0, 2), (0, 3), (1, 0), (1, 3), (2, 1), (2, 3)]);

        #[rustfmt::skip]
        let no_trailing = Grid::parse(concat!(
            "..##\n",
            "#..#",
        ))
        .trees();
        assert_eq!(no_trailing, vec![(0, 2), (0, 3), (1, 0), (1, 3)]);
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
