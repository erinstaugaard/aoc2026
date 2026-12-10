use crate::day;
use itertools::Itertools;
use once_cell::sync::Lazy;
use std::array;

#[derive(Debug, Copy, Clone)]
pub enum TileType {
    Obstruction,
    Wire([bool; 4]),
}

impl TileType {
    fn num_outputs(self) -> usize {
        match self {
            TileType::Obstruction => 0,
            TileType::Wire(wires) => wires
                .into_iter()
                .map(|b| if b { 1 } else { 0 })
                .sum::<usize>(),
        }
    }
}

type Input = Vec<Vec<TileType>>;

fn parser(input: String, _verbose: bool) -> Result<Input, String> {
    Ok(input
        .lines()
        .map(|row| {
            row.chars()
                .map(|c| match c {
                    '#' => TileType::Obstruction,
                    'F' => TileType::Wire([false, true, true, false]),
                    '7' => TileType::Wire([false, true, false, true]),
                    'L' => TileType::Wire([true, false, true, false]),
                    'J' => TileType::Wire([true, false, false, true]),
                    '|' => TileType::Wire([true, true, false, false]),
                    '-' => TileType::Wire([false, false, true, true]),
                    '.' => TileType::Wire([false, false, false, false]),
                    _ => panic!(),
                })
                .collect_vec()
        })
        .collect_vec())
}

fn part_a(input: &Input) -> Option<String> {
    let mut input = input.clone();

    fill_out_simple(&mut input);

    let time = input
        .into_iter()
        .enumerate()
        .map(|(n_row, row)| {
            row.into_iter()
                .enumerate()
                .map(move |(n_col, s)| {
                    (n_col * 1000 + n_row + 1)
                        * match s {
                            TileType::Wire([false, true, true, false]) => 5,
                            TileType::Wire([false, true, false, true]) => 7,
                            TileType::Wire([true, false, true, false]) => 11,
                            TileType::Wire([true, false, false, true]) => 13,
                            TileType::Wire([true, true, false, false]) => 2,
                            TileType::Wire([false, false, true, true]) => 3,
                            _ => 0,
                        }
                })
                .sum::<usize>()
        })
        .sum::<usize>();

    Some(time.to_string())
}

fn fill_out_simple(input: &mut Input) {
    let mut changed = false;

    for row in 0..input.len() {
        for col in 0..input[row].len() {
            changed |= fill_needed_cell(input, row, col);
        }
    }

    if changed {
        fill_out_simple(input);
    }
}

fn in_same(union_find: &mut [usize], a: usize, b: usize) -> bool {
    find_set(union_find, a) == find_set(union_find, b)
}

fn find_set(union_find: &mut [usize], mut a: usize) -> usize {
    let mut root = a;

    while union_find[root] != root {
        root = union_find[root];
    }

    while a != root {
        let next = union_find[a];
        union_find[a] = root;
        a = next
    }

    root
}

// ▉└─┐││┌┘└┐│▉┌─┐▉└─┐┌┘│││└─┐└─┐└┘└┐┌─╴

fn join(union_find: &mut [usize], a: usize, b: usize) {
    let set = find_set(union_find, a);
    union_find[set] = find_set(union_find, b);
}

fn fill_out_all(input: &mut Input, union_find: &mut [usize], count_fixed: &mut usize) {
    let mut changed = false;

    for row in 0..input.len() {
        for col in 0..input[row].len() {
            let a = fill_needed_cell_more(input, row, col, union_find, count_fixed);
            changed |= a;

            // if a {
            //     print_debug(input);

            //     println!();
            // }
        }
    }

    // print_debug(input);

    // println!();

    if changed {
        fill_out_all(input, union_find, count_fixed);
    }
}

fn fill_needed_cell(input: &mut Input, row: usize, col: usize) -> bool {
    if input[row][col].num_outputs() == 2 || matches!(input[row][col], TileType::Obstruction) {
        return false;
    }

    let mut changed = false;

    let mut need_none = [false; 4];

    for (dir, (dx, dy)) in [(0, -1), (0, 1), (1, 0), (-1, 0)].into_iter().enumerate() {
        let ndir = flip_dir(dir);
        let ny = row as i32 + dy;
        let nx = col as i32 + dx;

        match get_requirement_dir(input, nx, ny, ndir) {
            Req::Maybe => {}
            Req::Must => match &mut input[row][col] {
                TileType::Obstruction => panic!("shouldn't get here"),
                TileType::Wire(wires) => {
                    if !wires[dir] {
                        changed = true;
                    }
                    wires[dir] = true
                }
            },
            Req::Cant => need_none[dir] = true,
        }
    }

    if need_none
        .iter()
        .map(|b| if *b { 1 } else { 0 })
        .sum::<usize>()
        == 2
    {
        let mut dirs = need_none.into_iter().map(|b| !b);

        let dirs: [bool; 4] = array::from_fn(|_| dirs.next().unwrap());

        match &mut input[row][col] {
            TileType::Obstruction => panic!("shouldn't get here"),
            TileType::Wire(wires) => {
                if *wires != dirs {
                    changed = true;
                }
                *wires = dirs
            }
        }
    }

    changed
}

fn fill_needed_cell_more(
    input: &mut Input,
    row: usize,
    col: usize,
    union_find: &mut [usize],
    count_fixed: &mut usize,
) -> bool {
    let cols = input[0].len();

    if input[row][col].num_outputs() == 2 || matches!(input[row][col], TileType::Obstruction) {
        return false;
    }

    let mut changed = false;

    let mut need_none = [false; 4];

    let i = row * cols + col;

    for (dir, (dx, dy)) in [(0, -1), (0, 1), (1, 0), (-1, 0)].into_iter().enumerate() {
        let ndir = flip_dir(dir);
        let ny = row as i32 + dy;
        let nx = col as i32 + dx;

        match &mut input[row][col] {
            TileType::Obstruction => panic!("shouldn't get here"),
            TileType::Wire(wires) => {
                if wires[dir] {
                    continue;
                }
            }
        }

        match get_requirement_dir(input, nx, ny, ndir) {
            Req::Maybe => {
                if *count_fixed < cols * input.len() - 2 {
                    let ni = ny as usize * cols + nx as usize;

                    if in_same(union_find, i, ni) {
                        need_none[dir] = true;
                    }
                }
            }
            Req::Must => match &mut input[row][col] {
                TileType::Obstruction => panic!("shouldn't get here"),
                TileType::Wire(wires) => {
                    let ni = ny as usize * cols + nx as usize;
                    changed = true;
                    join(union_find, i, ni);
                    wires[dir] = true
                }
            },
            Req::Cant => need_none[dir] = true,
        }
    }

    if need_none
        .iter()
        .map(|b| if *b { 1 } else { 0 })
        .sum::<usize>()
        == 2
    {
        let mut dirs = need_none.into_iter().map(|b| !b);

        let dirs: [bool; 4] = array::from_fn(|_| dirs.next().unwrap());

        match &mut input[row][col] {
            TileType::Obstruction => panic!("shouldn't get here"),
            TileType::Wire(wires) => {
                if *wires != dirs {
                    changed = true;
                }
                *wires = dirs;

                for (_, (dx, dy)) in wires
                    .iter()
                    .zip([(0, -1), (0, 1), (1, 0), (-1, 0)])
                    .filter(|(b, _)| **b)
                {
                    let ny = row as i32 + dy;
                    let nx = col as i32 + dx;
                    let ni = ny as usize * cols + nx as usize;
                    join(union_find, i, ni);
                }
            }
        }
    }

    match &mut input[row][col] {
        TileType::Obstruction => panic!("shouldn't get here"),
        TileType::Wire(wires) => {
            if wires.iter().map(|b| if *b { 1 } else { 0 }).sum::<usize>() == 2 {
                *count_fixed += 1;
            }
        }
    }

    changed
}

enum Req {
    Maybe,
    Must,
    Cant,
}

fn get_requirement_dir(input: &Input, nx: i32, ny: i32, dir: usize) -> Req {
    let tile = get_tile(input, nx, ny);

    let complete = tile.num_outputs() >= 2;

    match tile {
        TileType::Obstruction => Req::Cant,
        TileType::Wire(dirs) => {
            if dirs[dir] {
                Req::Must
            } else if complete {
                Req::Cant
            } else {
                Req::Maybe
            }
        }
    }
}

fn get_tile(input: &Input, nx: i32, ny: i32) -> TileType {
    if nx < 0 || ny < 0 || ny as usize >= input.len() || nx as usize >= input[ny as usize].len() {
        return TileType::Obstruction;
    }

    input[ny as usize][nx as usize]
}

fn flip_dir(dir: usize) -> usize {
    match dir {
        0 => 1,
        1 => 0,
        2 => 3,
        3 => 2,
        _ => panic!("invalid direction"),
    }
}

fn part_b(input: &Input) -> Option<String> {
    let mut input = input.clone();

    // print_debug(&input);

    let mut union_find = (0..(input.len() * input[0].len())).collect_vec();

    let mut count_fixed = count_fixed(&input);

    join_already_joined(&input, &mut union_find);

    fill_out_all(&mut input, &mut union_find, &mut count_fixed);

    // print_debug(&input);

    let time = input
        .into_iter()
        .enumerate()
        .map(|(n_row, row)| {
            row.into_iter()
                .enumerate()
                .map(move |(n_col, s)| {
                    (n_col * 1000 + n_row + 1)
                        * match s {
                            TileType::Wire([false, true, true, false]) => 5,
                            TileType::Wire([false, true, false, true]) => 7,
                            TileType::Wire([true, false, true, false]) => 11,
                            TileType::Wire([true, false, false, true]) => 13,
                            TileType::Wire([true, true, false, false]) => 2,
                            TileType::Wire([false, false, true, true]) => 3,
                            _ => 0,
                        }
                })
                .sum::<usize>()
        })
        .sum::<usize>();

    Some(time.to_string())
}

fn join_already_joined(input: &Input, union_find: &mut [usize]) {
    for row in 0..input.len() {
        for col in 0..input[row].len() {
            let wires = match input[row][col] {
                TileType::Obstruction => continue,
                TileType::Wire(n) => n,
            };

            for (dir, (dx, dy)) in [(0, -1), (0, 1), (1, 0), (-1, 0)].into_iter().enumerate() {
                if !wires[dir] {
                    continue;
                }

                let ndir = flip_dir(dir);
                let nx = dx + col as i32;
                let ny = dy + row as i32;

                if nx < 0
                    || ny < 0
                    || ny as usize >= input.len()
                    || nx as usize >= input[ny as usize].len()
                {
                    continue;
                }

                match input[ny as usize][nx as usize] {
                    TileType::Obstruction => {}
                    TileType::Wire(w) => {
                        if w[ndir] {
                            join(
                                union_find,
                                row * input.len() + col,
                                ny as usize * input.len() + nx as usize,
                            );
                        }
                    }
                }
            }
        }
    }
}

fn count_fixed(input: &Input) -> usize {
    input
        .iter()
        .flatten()
        .map(|a| match a {
            TileType::Obstruction => 1,
            TileType::Wire(_) => {
                if a.num_outputs() == 2 {
                    1
                } else {
                    0
                }
            }
        })
        .sum::<usize>()
}

// fn print_debug(input: &Input) {
//     for r in input {
//         let r: String = r
//             .iter()
//             .map(|t| match t {
//                 TileType::Obstruction => '▉',
//                 TileType::Wire([false, true, true, false]) => '┌',
//                 TileType::Wire([false, true, false, true]) => '┐',
//                 TileType::Wire([true, false, true, false]) => '└',
//                 TileType::Wire([true, false, false, true]) => '┘',
//                 TileType::Wire([true, true, false, false]) => '│',
//                 TileType::Wire([false, false, true, true]) => '─',
//                 TileType::Wire([true, false, false, false]) => '╵',
//                 TileType::Wire([false, true, false, false]) => '╷',
//                 TileType::Wire([false, false, true, false]) => '╶',
//                 TileType::Wire([false, false, false, true]) => '╴',
//                 TileType::Wire([false, false, false, false]) => ' ',
//                 _ => {
//                     panic!()
//                 }
//             })
//             .collect();

//         print!("{r}\n");
//     }
// }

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
        utils::golden("day9-1", &DAY, Some("290521"), Some("662985"), true);
        utils::golden("day9-2", &DAY, Some("50104"), None, true);
        utils::golden("day9-3", &DAY, Some("1853455"), Some("2663193"), true);
    } // 8500973058

    #[test]
    fn finalanswer() {
        utils::finalanswerrange(9, &DAY, None, None, vec![], Some(8500973058), None, vec![]);
    }
}
