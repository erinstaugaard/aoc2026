use itertools::{chain, Itertools};
use once_cell::sync::Lazy;

use crate::day;

type Input = String;

fn parser(input: String, _verbose: bool) -> Result<Input, String> {
    Ok(input.lines().collect_vec()[0].to_string())
}

fn letter_to_num(letter: char) -> u32 {
    match letter {
        'r' => 0,
        'o' => 1,
        'y' => 2,
        'g' => 3,
        'b' => 4,
        'v' => 5,
        _ => panic!("invalid input: {letter}"),
    }
}

fn part_a(input: &Input) -> Option<String> {
    Some(
        chain!([0], input.chars().map(letter_to_num))
            .tuple_windows()
            .map(|(a, b)| amount(a, b))
            .sum::<u32>()
            .to_string(),
    )
}

fn amount(a: u32, b: u32) -> u32 {
    if a < b {
        b - a
    } else {
        (b + 6) - a
    }
}

fn part_b(input: &Input) -> Option<String> {
    let input = input.chars().map(letter_to_num).collect_vec();

    let numplus = input
        .iter()
        .map(|c| if *c == 0 { 6 } else { *c })
        .min()
        .unwrap();

    Some(((input.len() as u32 - 1) * 6 + numplus).to_string())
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
        utils::golden("day2", &DAY, Some("16"), None, true);
        utils::golden("day2-2", &DAY, Some("11"), None, true);
        utils::golden("day2-3", &DAY, Some("30"), None, true);
        utils::golden("day2-4", &DAY, Some("35"), None, true);

        utils::golden("day2-5", &DAY, None, Some("33"), true);
        utils::golden("day2-6", &DAY, None, Some("55"), true);
        utils::golden("day2-7", &DAY, None, Some("103"), true);
    }
    #[test]
    fn finalanswer() {
        utils::finalanswer(2, &DAY, Some("3559"), Some("5833"), false);
    }
}
