use bitvec::vec::BitVec;
use core::iter::FromIterator;
use itertools::Itertools;
use once_cell::sync::Lazy;
use rayon::iter::ParallelIterator;
use rayon::iter::IntoParallelIterator;

use crate::day;

type Input = Vec<BitVec>;

fn parser(input: String, _verbose: bool) -> Result<Input, String> {
    Ok(input
        .lines()
        .map(|l| BitVec::from_iter(l.chars().map(|c| c == '#')))
        .collect_vec())
}

fn part_a(input: &Input) -> Option<String> {
    let mut count = 0;

    let size = input.len();

    for i in 0..size {
        for j in 0..size {
            if !input[i][j] {
                continue;
            }
            for a in 1..(size - i.max(j)) {
                if input[i + a][j] && input[i][j + a] && input[i + a][j + a] {
                    count += 1;
                }
            }
        }
    }

    Some(count.to_string())
}

fn part_b(input: &Input) -> Option<String> {
    // let mut count = 0;

    let size = input.len();

    let count: u32 = (0..size).into_par_iter().map(|i| {
        let mut count = 0;
        for j in 0..size {
            if !input[i][j] {
                continue;
            }


            'outer: for a in 0..(size - i) {
                for b in 1..(size - j) {
                    if !(i + a < size && j + b >= a && i + a + b < size && j >= a) {
                        // if (i == 0) && j == 2 {
                        //     dbg!(i, j, a, b);
                        // }
                        continue 'outer;
                    }

                    if (a != 0 || b != 0)
                        && input[i + a][j + b]
                        && input[i + a + b][j + b - a]
                        && input[i + b][j - a]
                    {
                        count += 1;
                    }
                }
            }
        }
        count
    }).sum();

    Some(count.to_string())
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
        utils::golden("day3-1", &DAY, Some("1"), None, true);
        utils::golden("day3-2", &DAY, Some("1"), None, true);
        utils::golden("day3-3", &DAY, Some("1"), None, true);
        utils::golden("day3-4", &DAY, Some("1"), Some("5"), true);
        utils::golden("day3-5", &DAY, Some("2"), None, true);
        utils::golden("day3-6", &DAY, Some("2"), None, true);
        utils::golden("day3-7", &DAY, Some("2"), None, true);
        utils::golden("day3-8", &DAY, Some("2"), None, true);
        utils::golden("day3-9", &DAY, Some("5"), None, true);
        utils::golden("day3-10", &DAY, Some("30"), None, true);

        utils::golden("day3-11", &DAY, None, Some("1"), true);
        utils::golden("day3-12", &DAY, None, Some("1"), true);
        utils::golden("day3-13", &DAY, None, Some("1"), true);
        utils::golden("day3-14", &DAY, None, Some("6"), true);
        utils::golden("day3-15", &DAY, None, Some("6"), true);
        utils::golden("day3-16", &DAY, None, Some("196"), true);
    }
    #[test]
    fn finalanswer() {
        utils::finalanswer(3, &DAY, Some("288"), Some("1164"), false);
    }
}
