use itertools::Itertools;
use once_cell::sync::Lazy;

use crate::day;

type Input = Vec<u64>;

fn parser(input: String, _verbose: bool) -> Result<Input, String> {
    Ok(input
        .lines()
        .map(|a| str::parse::<u64>(a).unwrap())
        .collect_vec())
}

fn part_a(input: &Input) -> Option<String> {
    let mut input = input.clone();

    radsort::sort(&mut input);
    // input.sort_unstable();

    let mut counts = input.iter().dedup_with_count().collect_vec();

    let len = counts.len();

    let (_, _, more) = counts.select_nth_unstable_by_key(len - 4, |(a, _)| *a);

    Some(more.iter().map(|(_, n)| **n).product::<u64>().to_string())
}

fn part_b(input: &Input) -> Option<String> {
    let mut input = input.clone();

    radsort::sort(&mut input);
    // input.sort_unstable();

    let mut counts = input.iter().dedup_with_count().collect_vec();

    let (less, _, _) = counts.select_nth_unstable_by_key(3, |(a, _)| *a);

    Some(less.iter().map(|(_, n)| **n).product::<u64>().to_string())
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
        utils::golden("day1", &DAY, Some("186276"), Some("193050"), false);
        // utils::golden("day1-1000", &DAY, None, Some("10"), false);
    }
    #[test]
    fn finalanswer() {
        utils::finalanswer(1, &DAY, Some("125968030"), Some("40129375"), false);
    }
}
