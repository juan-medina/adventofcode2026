use std::collections::HashMap;

use crate::aoc::Day;

const MAX_BUCKETS: usize = 3;

pub struct Day01;

impl Day for Day01 {
    fn number(&self) -> u8 {
        1
    }

    fn part1(&self, input: &str) -> String {
        self.solve(input, 0, |a, b| a > b)
    }

    fn part2(&self, input: &str) -> String {
        self.solve(input, i32::MAX, |a, b| a < b)
    }
}

impl Day01 {
    fn solve(&self, input: &str, initial: i32, matcher: impl Fn(i32, i32) -> bool) -> String {
        let mut counts: HashMap<i32, i32> = HashMap::new();
        for line in input.lines() {
            let number: i32 = line.parse().expect("Invalid number");
            *counts.entry(number).or_insert(0) += 1;
        }

        let mut buckets = [(0, initial); MAX_BUCKETS];
        for (number, times) in counts {
            for i in 0..MAX_BUCKETS {
                if matcher(times, buckets[i].1) {
                    buckets.copy_within(i..MAX_BUCKETS - 1, i + 1);
                    buckets[i] = (number, times);
                    break;
                }
            }
        }

        buckets.iter().map(|&(n, _)| n).product::<i32>().to_string()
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
}
