use crate::aoc::Day;

pub struct Day03;

impl Day for Day03 {
    fn number(&self) -> u8 {
        3
    }

    fn part1(&self, input: &str) -> String {
        let grid = Grid::parse(input);
        let mut count = 0usize;
        for r in 0..grid.rows - 1 {
            for c in 0..grid.cols - 1 {
                if !grid.is_tree(r, c) {
                    continue;
                }
                let max_d = (grid.rows - 1 - r).min(grid.cols - 1 - c);
                for d in 1..=max_d {
                    if grid.is_tree(r, c + d)
                        && grid.is_tree(r + d, c)
                        && grid.is_tree(r + d, c + d)
                    {
                        count += 1;
                    }
                }
            }
        }
        count.to_string()
    }

    fn part2(&self, _input: &str) -> String {
        "0".to_string()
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
        let bytes = input.trim_end_matches('\n').as_bytes();
        let cols = bytes
            .iter()
            .position(|&b| b == b'\n')
            .unwrap_or(bytes.len());
        let stride = cols + 1;
        let rows = if bytes.is_empty() {
            0
        } else {
            (bytes.len() + 1) / stride
        };
        Self {
            bytes,
            rows,
            cols,
            stride,
        }
    }

    fn is_tree(&self, row: usize, col: usize) -> bool {
        self.bytes[row * self.stride + col] == b'#'
    }

    #[allow(dead_code)]
    fn tree_at(&self, row: usize, col: usize) -> u8 {
        self.is_tree(row, col) as u8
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
    fn parse_grid() {
        #[rustfmt::skip]
        let grid = Grid::parse(concat!(
            "..##\n",
            "#..#\n",
            ".#.#\n",
        ));
        assert_eq!(grid.rows, 3);
        assert_eq!(grid.cols, 4);
        assert!(!grid.is_tree(0, 0));
        assert_eq!(grid.tree_at(0, 0), 0);
        assert!(grid.is_tree(0, 2));
        assert_eq!(grid.tree_at(0, 2), 1);
        assert!(grid.is_tree(1, 0));
        assert_eq!(grid.tree_at(1, 1), 0);
        assert!(grid.is_tree(2, 1));
        assert!(grid.is_tree(2, 3));

        #[rustfmt::skip]
        let no_trailing = Grid::parse(concat!(
            "..##\n",
            "#..#",
        ));
        assert_eq!(no_trailing.rows, 2);
        assert_eq!(no_trailing.cols, 4);
        assert!(!no_trailing.is_tree(0, 0));
        assert!(no_trailing.is_tree(0, 3));
        assert!(no_trailing.is_tree(1, 0));
        assert!(no_trailing.is_tree(1, 3));

        let empty = Grid::parse("");
        assert_eq!(empty.rows, 0);
        assert_eq!(empty.cols, 0);
    }
}
