use crate::day;
use bitvec::{bitarr, BitArr};
use itertools::Itertools;
use once_cell::sync::Lazy;

#[derive(Debug)]
pub enum Operation {
    Mult(u32),
    Num(u32),
    Oct,
    Bksp,
    Div(u32),
    Replace(u32, u32),
}

type Input = Vec<Operation>;

fn parser(input: String, _verbose: bool) -> Result<Input, String> {
    Ok(input
        .split_whitespace()
        .map(|word| match &word[1..word.len() - 1].as_bytes() {
            [b'b', b'k', b's', b'p'] => Operation::Bksp,
            [b'o', b'c', b't'] => Operation::Oct,
            [c] => Operation::Num((c - b'0') as u32),
            [b'*', c] => Operation::Mult((c - b'0') as u32),
            [b'/', c] => Operation::Div((c - b'0') as u32),
            [a, b'-', b'>', b] => Operation::Replace((a - b'0') as u32, (b - b'0') as u32),
            _ => panic!("invalid input"),
        })
        .collect_vec())
}

impl Operation {
    fn apply(&self, mut num: u32) -> u32 {
        match self {
            Operation::Mult(n) => num * n,
            Operation::Num(n) => num * 10 + n,
            Operation::Oct => {
                let mut result = 0;

                let mut pow = 1;

                while num != 0 {
                    result += (num % 8) * pow;
                    pow *= 10;
                    num /= 8;
                }

                result
            }
            Operation::Bksp => num / 10,
            Operation::Div(n) => num / n,
            Operation::Replace(a, b) => {
                let mut result = 0;
                let mut pow = 1;

                {
                    let digit = num % 10;
                    result += if digit == *a { *b } else { digit } * pow;
                    pow *= 10;
                    num /= 10;
                }

                while num != 0 {
                    let digit = num % 10;
                    result += if digit == *a { *b } else { digit } * pow;
                    pow *= 10;
                    num /= 10;
                }

                result
            }
        }
    }

    fn applyb(&self, num: u32) -> u32 {
        let res = self.apply(num);
        if res > 9999 {
            num
        } else {
            res
        }
    }
}

fn count_possible(input: &Input, start: u32, used: u8, num: u8, found: &mut [u8; 1000]) -> u32 {
    let mut count = 0;

    let n = &mut found[start as usize];

    if *n != 4 {
        if *n <= used {
            return 0;
        }
    } else {
        count += start;
        *n = used;
    }

    *n = used;

    if used == num {
        return count;
    }

    count
        + input
            .iter()
            .map(|op| count_possible(input, op.apply(start), used + 1, num, found))
            .sum::<u32>()
}

fn count_possible_b(input: &Input, start: u32, found: &mut BitArr!(for 10000)) -> u32 {
    let mut count = 0;

    if found[start as usize] {
        return 0;
    } else {
        count += start;
        found.set(start as usize, true);
    }

    count
        + input
            .iter()
            .map(|op| count_possible_b(input, op.applyb(start), found))
            .sum::<u32>()
}

fn part_a(input: &Input) -> Option<String> {
    let mut map: [u8; 1000] = [4; 1000];
    Some(count_possible(input, 0, 0, 3, &mut map).to_string())
}

fn part_b(input: &Input) -> Option<String> {
    let mut map = bitarr!(0;1_0000);
    Some(count_possible_b(input, 0, &mut map).to_string())
}

pub static DAY: Lazy<day::Day<Input>> = Lazy::new(|| day::Day {
    // do not touch
    parser: Box::new(parser),
    part_a: Box::new(part_a),
    part_b: Box::new(part_b),
});

#[cfg(test)]
mod tests {
    use super::*;
    use crate::utils;

    #[test]
    fn goldens() {
        utils::golden("day5", &DAY, Some("4268"), Some("35332647"), true);
    }
    #[test]
    fn finalanswer() {
        utils::finalanswer(5, &DAY, Some("16122"), Some("41730060"), true);
    }
}
