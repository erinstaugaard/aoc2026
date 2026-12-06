use crate::day;
use bitvec::{bitarr, BitArr};
use itertools::Itertools;
use once_cell::sync::Lazy;
use smallvec::SmallVec;
use std::array;
use std::iter;

type Input = Vec<(u16, SmallVec<[u16; 4]>)>;

fn parser(input: String, _verbose: bool) -> Result<Input, String> {
    Ok(input
        .lines()
        .map(|a| {
            let (before, after) = a.split_once("-").unwrap();

            let before = str::parse::<u16>(before).unwrap();
            let after = after
                .split(",")
                .map(|r| str::parse::<u16>(r).unwrap())
                .collect();

            (before, after)
        })
        .collect_vec())
}

fn make_first_row(
    connections: &[SmallVec<[u16; 4]>; 2027],
    first_row: &mut SmallVec<[u16; 41]>,
    used: &mut BitArr!(for 2027),
) {
    let corner = connections
        .iter()
        .enumerate()
        .find(|(_, cons)| cons.len() == 2)
        .unwrap()
        .0;

    used.set(corner, true);

    first_row.push(corner as u16);

    let mut at = corner as u16;

    // loop because take_while was being stupid
    loop {
        let next = *connections[at as usize]
            .iter()
            .find(|a| connections[**a as usize].len() <= 3 && !used[**a as usize])
            .unwrap();

        used.set(next as usize, true);

        first_row.push(next);

        at = next;

        if connections[next as usize].len() == 2 {
            break;
        }
    }
}

fn find_next(
    connections: &[SmallVec<[u16; 4]>; 2027],
    from: u16,
    used: &mut BitArr!(for 2027),
) -> u16 {
    let new = connections[from as usize]
        .iter()
        .cloned()
        .find(|a| !used[*a as usize])
        .unwrap_or(0);
    used.set(new as usize, true);
    new
}

fn part_a(input: &Input) -> Option<String> {
    let mut connections: [SmallVec<[u16; 4]>; 2027] = array::from_fn(|_| SmallVec::new());
    let mut used: BitArr!(for 2027) = bitarr!(0; 2027);

    for (a, cons) in input {
        for b in cons {
            connections[*b as usize].push(*a);
            connections[*a as usize].push(*b);
        }
    }

    let mut current_row: SmallVec<[u16; 41]> = SmallVec::new();

    make_first_row(&connections, &mut current_row, &mut used);

    Some(iterate_current_row(&current_row, &mut used, &mut connections).to_string())
}

fn iterate_current_row(
    current_row: &SmallVec<[u16; 41]>,
    used: &mut BitArr!(for 2027),
    connections: &mut [SmallVec<[u16; 4]>; 2027],
) -> u16 {
    if current_row.len() <= 1 {
        return current_row[0];
    }

    let next_row = current_row
        .iter()
        .tuple_windows()
        .map(|(_, b, _)| find_next(connections, *b, used))
        .collect();

    iterate_current_row(&next_row, used, connections)
}

fn find_loc_of(input: &Input, of: u16, xs: [i32; 3], ys: [i32; 3]) -> Option<String> {
    let mut connections: [SmallVec<[u16; 4]>; 2027] = array::from_fn(|_| SmallVec::new());
    let mut used: BitArr!(for 2027) = bitarr!(0; 2027);

    for (a, cons) in input {
        for b in cons {
            connections[*b as usize].push(*a);
            connections[*a as usize].push(*b);
        }
    }

    let mut current_row: SmallVec<[u16; 41]> = SmallVec::new();

    make_first_row(&connections, &mut current_row, &mut used);

    let rows = iter::successors(Some(current_row.clone()), |n| {
        let next_row = n
            .iter()
            .map(|b| find_next(&connections, *b, &mut used))
            .collect();
        Some(next_row)
    });

    let mut have = [false; 3];
    let mut have_finding = false;

    let mut locs = [(0, 0); 3];
    let mut loc_finding = (0, 0);

    for (y, row) in rows.enumerate() {
        for (x, v) in row.iter().enumerate() {
            if *v <= 3 {
                let v = *v - 1;
                have[v as usize] = true;
                locs[v as usize] = (x as i32, y as i32);
            }
            if *v == of {
                have_finding = true;
                loc_finding = (x as i32, y as i32);
            }
        }

        if have.iter().all(|x| *x) && have_finding {
            break;
        }
    }

    // A = mat(a,b;c,d)
    //
    // A r_1 + s = l_1
    // A r_2 + s = l_1
    // A r_3 + s = l_1
    //
    //
    // a x_1 + b y_1 + h = X_1 // X_n is the actual location
    // a x_2 + b y_2 + h = X_2
    // a x_3 + b y_3 + h = X_3
    //
    // c x_1 + d y_1 + v = Y_1
    // c x_2 + d y_2 + v = Y_2
    // c x_3 + d y_3 + v = Y_3
    //
    //  vec(c,d,v) = mat(x_1,y_1,1; x_2,y_2,1; x_3,y_3,1)^-1 vec(Y_1,Y_2,Y_3)

    // solution to this type of 3x3 system from wolfram alpha, will probably just copy and paste this
    // let det = x_3 (y_2 - y_1) + x_2 (y_1 - y_3) + x_1 (y_3 - y_2);
    // let c = (-y_2 Y_1 + y_3 Y_1 + y_1 Y_2 - y_3 Y_2 - y_1 Y_3 + y_2 Y_3)/det;
    // let d = (x_2 Y_1 - x_3 Y_1 - x_1 Y_2 + x_3 Y_2 + x_1 Y_3 - x_2 Y_3)/det;
    // let v = (x_3 y_2 Y_1 - x_2 y_3 Y_1 - x_3 y_1 Y_2 + x_1 y_3 Y_2 + x_2 y_1 Y_3 - x_1 y_2 Y_3)/det;

    // solving for location of 2026/7
    let (a, b, h) = compute_trans(locs, xs);
    let (c, d, v) = compute_trans(locs, ys);

    let (bx, by) = loc_finding;

    let x = bx * a + by * b + h;

    let y = bx * c + by * d + v;

    Some(format!("{x},{y}"))
}

fn compute_trans(locs: [(i32, i32); 3], outs: [i32; 3]) -> (i32, i32, i32) {
    let x1 = locs[0].0;
    let x2 = locs[1].0;
    let x3 = locs[2].0;
    let y1 = locs[0].1;
    let y2 = locs[1].1;
    let y3 = locs[2].1;

    let o1 = outs[0];
    let o2 = outs[1];
    let o3 = outs[2];

    let det = x3 * (y2 - y1) + x2 * (y1 - y3) + x1 * (y3 - y2);
    let c = (-y2 * o1 + y3 * o1 + y1 * o2 - y3 * o2 - y1 * o3 + y2 * o3) / det;
    let d = (x2 * o1 - x3 * o1 - x1 * o2 + x3 * o2 + x1 * o3 - x2 * o3) / det;
    let v = (x3 * y2 * o1 - x2 * y3 * o1 - x3 * y1 * o2 + x1 * y3 * o2 + x2 * y1 * o3
        - x1 * y2 * o3)
        / det;

    (c, d, v)
}

fn part_b(input: &Input) -> Option<String> {
    find_loc_of(input, 2026, [47, 29, 56], [30, 59, 35])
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

    fn part_b_small(input: &Input) -> Option<String> {
        find_loc_of(input, 7, [11, 10, 12], [20, 22, 20])
    }

    pub static SMALL_DAY: Lazy<day::Day<Input>> = Lazy::new(|| day::Day {
        // do not touch
        parser: Box::new(parser),
        part_a: Box::new(part_a),
        part_b: Box::new(part_b_small),
    });

    #[test]
    fn goldens() {
        utils::golden("day6", &SMALL_DAY, Some("6"), Some("12,22"), true);
    }
    #[test]
    fn finalanswer() {
        utils::finalanswer(6, &DAY, Some("1538"), Some("43,38"), true);
    }
}
