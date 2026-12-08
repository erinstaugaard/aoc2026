use once_cell::sync::Lazy;

use crate::day;

#[derive(Debug)]
pub struct Input {
    seed: String,
    start: usize,
    len: usize,
}

fn parser(input: String, _verbose: bool) -> Result<Input, String> {
    let mut input = input.lines();

    let seed = input.next().unwrap();
    let start = input.next().unwrap();
    let len = input.next().unwrap();

    let (_, seed) = seed.split_once(": ").unwrap();
    let (_, start) = start.split_once(": ").unwrap();
    let (_, len) = len.split_once(": ").unwrap();

    let start = str::parse::<usize>(start).unwrap();
    let len = str::parse::<usize>(len).unwrap();

    Ok(Input {
        seed: seed.to_string(),
        start,
        len,
    })
}

fn part_a(input: &Input) -> Option<String> {
    let password: String = compute_range(input.seed.as_str(), input.start, input.len);

    Some(password)
}

fn compute_range(seed: &str, start: usize, len: usize) -> String {
    if start + len - 1 <= seed.len() {
        return seed.chars().skip(start - 1).take(len).collect();
    }

    // (n + 1)n/2 < start
    // (n + 1)n < 2 start
    // n^2 + n + 1/4 < 2 start + 1/4
    // (n+1/2))^2 < 2 start + 1/4
    // n + 1/2 < sqrt(2 start + 1/4)
    // n < sqrt(2 start + 1/2) - 1/2

    let n = if start < seed.len() {
        0
    } else {
        (((start as f64 - seed.len() as f64 - 1.0) * 2.0 + 0.25).sqrt() - 0.5 + 1.0).floor() as usize
    };
    let n2 = (((start as f64 + len as f64 - seed.len() as f64 - 2.0) * 2.0 + 0.25).sqrt() - 0.5 + 1.0).floor()
        as usize;


    let sum = ((n + 1) * n) / 2;

    if n != n2 {
        let before_n2 = sum + seed.len() - start + 1;
        let mut before = compute_range(seed, start, before_n2);
        let after = compute_range(seed, start + before_n2, len - before_n2);

        before.insert_str(before.len(), &after);

        return before;
    };

    let res = compute_range(seed, sum + n + 1 - (start - seed.len()) - len, len);

    res.chars().rev().collect()
}

fn part_b(input: &Input) -> Option<String> {
    let password: String = compute_range(input.seed.as_str(), input.start + 100000000000000, input.len);

    Some(password)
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
        utils::golden("day8", &DAY, Some("dceacbed"), Some("edebcaac"), true);
    }

    #[test]
    fn others() {
        assert_eq!(compute_range("abcde", 6, 1), "a");
        assert_eq!(compute_range("abcde", 6, 2), "ac");
        assert_eq!(compute_range("abcde", 60, 3), "dce");
    }

    #[test]
    fn finalanswer() {
        utils::finalanswer(8, &DAY, Some("gvdnvpjdntspjdgd"), Some("pjndgvtsppvntspj"), true);
    }
}
