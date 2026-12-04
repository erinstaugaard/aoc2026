use crate::day;
use itertools::{repeat_n, Itertools};
use once_cell::sync::Lazy;

type Input = Vec<String>;

fn parser(input: String, _verbose: bool) -> Result<Input, String> {
    Ok(input.lines().map(|a| a.to_string()).collect_vec())
}

fn part_a(input: &Input) -> Option<String> {
    let mut buffer = Vec::new();

    Some(
        input
            .iter()
            .map(|r| min_needed(r, &mut buffer))
            .sum::<u32>()
            .to_string(),
    )
}

fn min_needed(r: &str, buffer: &mut Vec<char>) -> u32 {
    for repeat_len in 1..=r.len() {
        buffer.clear();
        buffer.extend(repeat_n('?', repeat_len));

        if r.chars()
            .enumerate()
            .all(|(i, c)| match (c, buffer[i % repeat_len]) {
                ('?', _) => true,
                (c, '?') => {
                    buffer[i % repeat_len] = c;
                    true
                }
                (c, s) => c == s,
            })
        {
            return repeat_len as u32;
        }
    }

    panic!("this shouldn't happen")
}

fn part_b(input: &Input) -> Option<String> {
    let input = input.iter().flat_map(|s| s.chars()).collect::<String>();

    Some(min_needed(&input, &mut Vec::new()).to_string())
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
        utils::golden("day4", &DAY, Some("16"), None, true);
        utils::golden("day4-2", &DAY, None, Some("16"), true);
    }
    #[test]
    fn finalanswer() {
        utils::finalanswer(4, &DAY, Some("8078"), Some("1857"), false);
    }
}
