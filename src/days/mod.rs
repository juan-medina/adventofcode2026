pub mod day01;
pub mod day02;

use crate::aoc::Day;

pub fn get_day(day: u8) -> Option<Box<dyn Day>> {
    match day {
        1 => Some(Box::new(day01::Day01)),
        2 => Some(Box::new(day02::Day02)),
        _ => None,
    }
}
