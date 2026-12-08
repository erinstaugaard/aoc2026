use crate::day;
use itertools::Itertools;
use once_cell::sync::Lazy;
use smallvec::SmallVec;
use std::collections::{HashMap, HashSet};

#[derive(Debug, Clone)]
pub enum Locations {
    At((i32, i32)),
    Offset((i32, i32), String),
    Between(String, String),
    // ReverseBetween { avg: String, other: String },
}

type Input = HashMap<String, Vec<Locations>>;

fn parser(input: String, _verbose: bool) -> Result<Input, String> {
    let mut map: Input = HashMap::new();

    for (k, v) in input.lines().map(|l| {
        let (of, loc) = l.split_once(" is ").unwrap();
        (of.to_string(), parse_location(loc))
    }) {
        map.entry(k).or_default().push(v);
    }

    Ok(map)
}

fn parse_location(loc: &str) -> Locations {
    let vec: SmallVec<[&str; 4]> = loc.split_whitespace().collect();

    match vec.as_slice() {
        ["at", point] => Locations::At(parse_point(point)),
        [_, a, _, b] => Locations::Between(a.to_string(), b.to_string()),
        [off, _, a] => Locations::Offset(parse_point(off), a.to_string()),
        _ => panic!("invalid case"),
    }
}

fn parse_point(point: &str) -> (i32, i32) {
    let (x, y) = point.split_once(",").unwrap();

    (str::parse::<i32>(x).unwrap(), str::parse::<i32>(y).unwrap())
}

#[derive(Debug, PartialEq)]
struct Matrix {
    cols: usize,
    rows: Vec<Vec<(usize, i64)>>,
}

fn rref(mat: &mut Matrix) {
    let mut h = 0;
    let mut k = 0;

    while h < mat.rows.len() && k < mat.cols {
        let (v, r) = mat.rows[h..]
            .iter()
            .enumerate()
            .map(|(r, a)| {
                if let Some((ind, v)) = a.first() {
                    if *ind == k {
                        return (*v, r);
                    }
                }

                (i64::MAX, r)
            })
            .min_by_key(|(v, _)| v.abs())
            .unwrap();

        if v == i64::MAX {
            k += 1;
            continue;
        }

        let r = r + h;

        mat.rows.swap(r, h);

        for i in h + 1..mat.rows.len() {
            if let Some((ind, d)) = mat.rows[i].first() {
                if *ind == k {
                    mat.rows[i] = gcd_row(multiply_add(&mat.rows[h], -d, &mat.rows[i], v));
                }
            }
        }

        k += 1;
        h += 1;
    }

    let mut h = mat.rows.len() - 1;

    while h > 0 {
        let (col, v) = *mat.rows[h].first().unwrap();

        for r in 0..h {
            if let Some(value) =
                mat.rows[r]
                    .iter()
                    .find_map(|(c, v2)| if *c == col { Some(v2) } else { None })
            {
                mat.rows[r] = gcd_row(multiply_add(&mat.rows[h], -value, &mat.rows[r], v));
            }
        }

        h -= 1;
    }
}

fn gcd_loop(a: i64, b: i64) -> i64 {
    if b == 0 || a == 0 {
        return a + b;
    }

    if a % 2 == 0 && b % 2 == 0 {
        return 2 * gcd_loop(a / 2, b / 2);
    }

    if a % 2 == 0 {
        return gcd_loop(a / 2, b);
    }

    if b % 2 == 0 {
        return gcd_loop(a, b / 2);
    }

    gcd_loop(a.min(b), a.max(b) - a.min(b))
}

fn gcd(a: i64, b: i64) -> i64 {
    gcd_loop(a.abs(), b.abs())
}

fn gcd_row(mut row: Vec<(usize, i64)>) -> Vec<(usize, i64)> {
    let gcd = row.iter().map(|(_, a)| a).fold(0, |a, b| gcd(a, *b));

    for (_, k) in &mut row {
        *k /= gcd;
    }

    row
}

fn multiply_add(r1: &[(usize, i64)], v1: i64, r2: &[(usize, i64)], v2: i64) -> Vec<(usize, i64)> {
    let mut res = Vec::new();

    let mut r1 = r1.iter().peekable();
    let mut r2 = r2.iter().peekable();

    loop {
        match (r1.peek(), r2.peek()) {
            (None, None) => break,
            (Some((l, a)), None) => {
                res.push((*l, a * v1));
                r1.next();
            }
            (None, Some((l, b))) => {
                res.push((*l, b * v2));
                r2.next();
            }
            (Some((l1, a)), Some((l2, b))) => {
                if l1 == l2 {
                    let v = a * v1 + b * v2;
                    if v != 0 {
                        res.push((*l1, v));
                    }
                    r1.next();
                    r2.next();
                } else if l1 < l2 {
                    res.push((*l1, a * v1));
                    r1.next();
                } else {
                    res.push((*l2, b * v2));
                    r2.next();
                }
            }
        }
    }

    res
}

fn compute_location<'a>(
    input: &'a Input,
    arg: &'a str,
    locs: &mut HashMap<&'a str, (i32, i32)>,
    visiting: &mut HashSet<&'a str>,
) -> Option<(i32, i32)> {
    if visiting.contains(arg) {
        return None;
    }

    if let Some(loc) = locs.get(arg) {
        return Some(*loc);
    };

    let locations = input.get(arg)?;

    visiting.insert(arg);

    let location = match locations.iter().find_map(|location| {
        let location = match &location {
            Locations::At(point) => *point,
            Locations::Between(loc1, loc2) => {
                let loc1 = compute_location(input, loc1, locs, visiting)?;
                let loc2 = compute_location(input, loc2, locs, visiting)?;

                ((loc1.0 + loc2.0) / 2, (loc1.1 + loc2.1) / 2)
            }
            Locations::Offset(offset, loc) => {
                let loc = compute_location(input, loc, locs, visiting)?;

                (loc.0 + offset.0, loc.1 + offset.1)
            }
        };

        Some(location)
    }) {
        Some(l) => l,
        None => {
            visiting.remove(arg);
            return None;
        }
    };

    locs.insert(arg, location);

    visiting.remove(arg);

    Some(location)
}

fn part_a(input: &Input) -> Option<String> {
    let mut locs: HashMap<&str, (i32, i32)> = HashMap::new();
    let mut visiting = HashSet::new();

    let location = compute_location(input, "SHOVEL", &mut locs, &mut visiting).unwrap();

    Some(format!("{},{}", location.0, location.1))
}

fn get_id_location<'a>(point: &'a str, id: &mut usize, map: &mut HashMap<&'a str, usize>) -> usize {
    match map.get(point) {
        None => {
            let oid = *id;
            *id += 2;
            map.insert(point, oid);

            oid
        }
        Some(id) => *id,
    }
}

fn sort_row(mut row: Vec<(usize, i64)>) -> Vec<(usize, i64)> {
    row.sort_unstable();

    row
}

fn input_to_mat<'a>(input: &'a Input) -> (Matrix, HashMap<&'a str, usize>) {
    let mut id = 0;
    let mut map: HashMap<&str, usize> = HashMap::new();

    let _ = get_id_location("X", &mut id, &mut map);

    let rows = input
        .iter()
        .flat_map(|(v, ls)| ls.iter().map(move |l| (v, l)))
        .flat_map(|(v, l)| {
            let xid = get_id_location(v, &mut id, &mut map);
            match l {
                Locations::At((x, y)) => [
                    vec![(xid, 1), (3000, *x as i64)],
                    vec![(xid + 1, 1), (3000, *y as i64)],
                ],
                Locations::Offset((x, y), point) => {
                    // x = o + ox
                    let pid = get_id_location(point, &mut id, &mut map);
                    [
                        sort_row(vec![(xid, 1), (pid, -1), (3000, *x as i64)]),
                        sort_row(vec![(xid + 1, 1), (pid + 1, -1), (3000, *y as i64)]),
                    ]
                }
                Locations::Between(a, b) => {
                    let aid = get_id_location(a, &mut id, &mut map);
                    let bid = get_id_location(b, &mut id, &mut map);

                    [
                        sort_row(vec![(xid, 2), (aid, -1), (bid, -1)]),
                        sort_row(vec![(xid + 1, 2), (aid + 1, -1), (bid + 1, -1)]),
                    ]
                }
            }
        })
        .collect_vec();

    (Matrix { cols: id - 1, rows }, map)
}

fn part_b(input: &Input) -> Option<String> {
    let (mut mat, map) = input_to_mat(input);

    rref(&mut mat);

    let location = match (
        mat.rows[map["X"]].as_slice(),
        &mat.rows[map["X"] + 1].as_slice(),
    ) {
        ([(_, a), (3000, b)], [(_, c), (3000, d)]) => (b / a, d / c),
        _ => panic!("ahahahahha"),
    };

    Some(format!("{},{}", location.0, location.1))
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
    use crate::{day7::rref, utils};

    #[test]
    fn goldens() {
        utils::golden("day7", &DAY, Some("10185,13797"), None, true);
    }

    #[test]
    fn rref_test() {
        let res = Matrix {
            cols: 4,
            rows: vec![
                vec![(0, -1), (3, 2), (3000, 3)],
                vec![(1, -1), (3, -3), (3000, -4)],
                vec![(2, 1)],
            ],
        };

        let mut input = Matrix {
            cols: 4,
            rows: vec![
                vec![(0, 1), (1, 2), (2, 3), (3, 4), (3000, 5)],
                vec![(0, 6), (1, 7), (2, 8), (3, 9), (3000, 10)],
                vec![(0, 11), (1, 12), (2, 12), (3, 14), (3000, 15)],
            ],
        };

        rref(&mut input);

        assert!(input == res);
    }

    #[test]
    fn rref_test2() {
        let res = Matrix {
            cols: 4,
            rows: vec![
                vec![(0, 1), (3, -1), (3000, 11)],
                vec![(1, 1), (3, -1), (3000, 14)],
                vec![(2, 1), (3, -1), (3000, 8)],
            ],
        };

        let mut input = Matrix {
            cols: 4,
            rows: vec![
                vec![(0, 2), (1, -1), (2, -1)],
                vec![(1, 1), (2, -1), (3000, 6)],
                vec![(2, 1), (3, -1), (3000, 8)],
            ],
        };

        rref(&mut input);

        assert!(input == res);
    }

    #[test]
    fn finalanswer() {
        utils::finalanswer(7, &DAY, Some("15589,12211"), Some("15026,12341"), true);
    }
}
