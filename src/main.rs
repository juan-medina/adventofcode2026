mod aoc;
mod days;

use std::env;
use std::process;

fn main() {
    let arg = env::args().nth(1).unwrap_or_else(|| "1".to_string());
    let day_num: u8 = arg.parse().unwrap_or_else(|_| {
        eprintln!("Invalid day number: {arg}");
        process::exit(1);
    });

    match days::get_day(day_num) {
        Some(day) => aoc::run_day(day.as_ref()),
        None => {
            eprintln!("Day {day_num:02} is not implemented.");
            process::exit(1);
        }
    }
}
