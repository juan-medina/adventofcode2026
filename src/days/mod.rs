pub mod day01;

use crate::aoc::Day;

pub fn get_day(day: u8) -> Option<Box<dyn Day>> {
    match day {
        1 => Some(Box::new(day01::Day01)),
        _ => None,
    }
}
