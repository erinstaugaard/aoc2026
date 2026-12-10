use bitvec::vec::BitVec;
use itertools::Itertools;
use once_cell::sync::Lazy;
use priority_queue::PriorityQueue;
use rustc_hash::FxHashMap;
use std::cmp::Reverse;

use crate::day;

#[derive(Debug)]
pub struct Maze {
    grid: Vec<BitVec>,
    robots: Vec<(usize, usize)>,
    shelters: Vec<(usize, usize)>,
}

type Input = Vec<Maze>;

fn parse_maze(maze: &str) -> Maze {
    let mut grid = Vec::new();
    let mut robots = Vec::new();
    let mut shelters = Vec::new();

    for (y, line) in maze.lines().enumerate() {
        let mut row = BitVec::new();

        for (x, c) in line.chars().enumerate() {
            let wall = match c {
                '#' => true,
                '.' => false,
                '@' => {
                    robots.push((x, y));
                    false
                }
                'S' => {
                    shelters.push((x, y));
                    false
                }
                _ => panic!("shouldn't happen: {c}"),
            };

            row.push(wall);
        }

        grid.push(row)
    }

    Maze {
        grid,
        robots,
        shelters,
    }
}

fn parser(input: String, _verbose: bool) -> Result<Input, String> {
    Ok(input
        .split("\n\n")
        .map(|maze| parse_maze(maze))
        .collect_vec())
}

fn part_a(input: &Input) -> Option<String> {
    Some(
        input
            .iter()
            .map(|maze| {
                maze.robots
                    .iter()
                    .zip(maze.shelters.iter())
                    .map(|(robot, shelter)| compute_shortest_path(maze, *robot, *shelter))
                    .sum::<u64>()
            })
            .product::<u64>()
            .to_string(),
    )
}

fn my_from_fn<T, A>(num: usize, mut f: T) -> Vec<A>
where
    T: FnMut(usize) -> A,
{
    let mut vec = Vec::with_capacity(num);

    for i in 0..num {
        vec.push(f(i))
    }

    vec
}

fn compute_shortest_path(maze: &Maze, robot: (usize, usize), shelter: (usize, usize)) -> u64 {
    let mut visited: Vec<BitVec> = my_from_fn(maze.grid.len(), |_| {
        BitVec::repeat(false, maze.grid[0].len())
    });

    let mut border: Vec<(usize, usize)> = Vec::with_capacity(maze.grid.len());

    border.push(robot);

    let mut n = 1;

    loop {
        let mut new_border = Vec::with_capacity(maze.grid.len());
        for (x, y) in &border {
            for (dx, dy) in [(1, 0), (-1, 0), (0, 1), (0, -1)] {
                let nx = (*x as i32 + dx) as usize;
                let ny = (*y as i32 + dy) as usize;

                if (nx, ny) == shelter {
                    return n;
                }

                if !visited[ny][nx] && !maze.grid[ny][nx] {
                    new_border.push((nx, ny));
                    visited[ny].set(nx, true);
                }
            }
        }
        n += 1;
        border = new_border
    }
}

fn part_b(input: &Input) -> Option<String> {
    Some(
        input
            .iter()
            .map(|maze| {
                dbg!(compute_shortest_path_broadcast(
                    maze,
                    &maze.robots,
                    &maze.shelters
                ))
            })
            .product::<u64>()
            .to_string(),
    )
}

fn compute_shortest_path_broadcast(
    maze: &Maze,
    robots: &[(usize, usize)],
    shelters: &[(usize, usize)],
) -> u64 {
    let mut open_set: PriorityQueue<Vec<(usize, usize)>, Reverse<u64>> = PriorityQueue::new();

    open_set.push(robots.into(), compute_min_steps(robots, shelters));

    let mut lowest_to: FxHashMap<Vec<(usize, usize)>, u64> = FxHashMap::default();

    lowest_to.insert(robots.into(), 0);

    while let Some((robots, cost)) = open_set.pop() {
        if robots == shelters {
            return cost.0;
        }
        for (dx, dy) in [(1, 0), (-1, 0), (0, 1), (0, -1)] {
            let nrobots = robots
                .iter()
                .map(|(x, y)| {
                    let nx = (*x as i32 + dx) as usize;
                    let ny = (*y as i32 + dy) as usize;

                    if !maze.grid[ny][nx] {
                        (nx, ny)
                    } else {
                        (*x, *y)
                    }
                })
                .collect_vec();

            if nrobots == robots {
                continue;
            }

            let new_possible = lowest_to[&robots] + 1;

            if new_possible < lowest_to.get(&nrobots).cloned().unwrap_or(u64::MAX) {
                lowest_to.insert(nrobots.clone(), new_possible);

                let opt = compute_min_steps(&nrobots, shelters).0;

                let _ = open_set.push_decrease(nrobots, Reverse(new_possible + opt));
            }
        }
    }

    panic!("this shouldn't happen")
}

fn compute_min_steps(robots: &[(usize, usize)], shelters: &[(usize, usize)]) -> Reverse<u64> {
    Reverse(
        robots
            .iter()
            .zip(shelters.iter())
            .map(|((x, y), (x2, y2))| {
                (*x as i32 - *x2 as i32).abs() + (*y as i32 - *y2 as i32).abs()
            })
            .max()
            .unwrap() as u64,
    )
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
        utils::golden("day10", &DAY, Some("48384"), Some("11424"), true);
    }

    #[test]
    fn finalanswer() {
        utils::finalanswer(10, &DAY, Some("32286965760"), Some("669222000"), false);
    }
}
