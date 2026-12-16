use crate::aoc::Day;

const MAX_BUCKETS: usize = 3;

pub struct Day01;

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

impl Day01 {
    fn solve(&self, input: &str, part: i32) -> String {
        let lines: Vec<&str> = input.lines().collect();
        let mut max_number: [i32; MAX_BUCKETS] = [0; MAX_BUCKETS];
        let mut max_times: [i32; MAX_BUCKETS] = [0; MAX_BUCKETS];

        for bucket in 0..MAX_BUCKETS {
            max_times [bucket]= match part {
                1 => 0,
                2 => 99999999,
                _ => 0,
            }
        }
        
        'lines: for i in 0..lines.len() {
            let number = lines[i].parse().expect("Invalid number");
            for bucket in 0..MAX_BUCKETS {
                if max_number[bucket] == number {
                    continue 'lines;
                }
            }

            let mut times: i32 = 1;
            for j in 0..lines.len() {
                if i  == j {
                    continue
                }
                let other = lines[j].parse().expect("Invalid number");
                if number == other {
                    times += 1;
                }
            }
            for bucket in 0..MAX_BUCKETS {
                
                let need_to_add: bool = match part {
                    1 => times > max_times[bucket],
                    2 => times < max_times[bucket],
                    _ => false,
                };

                if need_to_add {
                    for shift in (bucket + 1..MAX_BUCKETS).rev() {
                        max_times[shift] = max_times[shift - 1];
                        max_number[shift] = max_number[shift - 1];
                    }
                    max_times[bucket] = times;
                    max_number[bucket] = number;
                    break;
                }
            }
        }

        #[cfg(debug_assertions)]
        {
            if part == 1 {
                println!("** numbers that appear more **");    
            }else{
                println!("** numbers that appear less **");
            }
            
            for bucket in 0..MAX_BUCKETS {
                println!(" - {} appears {} times", max_number[bucket], max_times[bucket])
            }
        }

        let mut total: i32 = 1;
        for bucket in 0..MAX_BUCKETS {
            total = total * max_number[bucket];
        }

        total.to_string()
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
