use std::collections::HashMap;
use pathfinding::prelude::{astar, dijkstra_all};
use crate::common::grid::RC;

pub fn solve_product(input: &str) -> (u64, u64) {
    input.split("\r\n\r\n")
        .map(solve)
        .fold((1, 1), |(prod1, prod2), (a, b)| (prod1 * a, prod2 * b))
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Cell {
    Path,
    Crystal,
    Robot,
    Shelter
}

fn solve(input: &str) -> (u64, u64) {
    let mut shelters = Vec::new();
    let mut robots = Vec::new();
    let graph: HashMap<RC, Cell> = input.lines()
        .enumerate()
        .flat_map(|(r, line)| line.chars()
            .enumerate()
            .map(|(c, chr)| {
                let rc = RC::new(r as i32, c as i32);
                if chr == 'S' {
                    shelters.push(rc);
                } else if chr == '@' {
                    robots.push(rc);
                }
                (
                    rc,
                    match chr {
                        '.' => Cell::Path,
                        '#' => Cell::Crystal,
                        '@' => Cell::Robot,
                        'S' => Cell::Shelter,
                        _ => unreachable!(),
                    }
                )
            })
            .collect::<Vec<_>>()
        ).collect();

    let distances = shelters.iter()
        .flat_map(|s| dijkstra_all(
            s,
            |n| n.neighbors()
                .iter()
                .filter(|x| matches!(graph.get(x), Some(cell) if *cell != Cell::Crystal))
                .map(|&x| (x, 1u64))
                .collect::<Vec<(RC, u64)>>(),
        ))
        .map(|(d, (_, c))| (d, c))
        .chain(shelters.iter().map(|s| (*s, 0u64))) // start not included in dijkstra_all
        .collect::<HashMap<RC, u64>>();

    let part1 = robots
        .iter()
        .map(|r| distances.get(r).unwrap())
        .sum();

    let part2 = astar(
        &robots,
        |x| [(-1, 0), (1, 0), (0, -1), (0, 1)]
            .iter()
            .map(|(dr, dc)| {
                let next_robots = x.iter().map(|rc| {
                    let next = RC::new(rc.r + dr, rc.c + dc);
                    if matches!(graph.get(&next), Some(cell) if *cell != Cell::Crystal) {
                        next
                    } else {
                        *rc
                    }
                }).collect();
                (next_robots, 1u64)
            })
            .collect::<Vec<_>>(),
        |x| *x.iter()
            .map(|rc| distances.get(&rc).unwrap())
            .max()
            .unwrap(),
        |x| x.iter()
            .all(|rc| *distances.get(&rc).unwrap() == 0)
    ).unwrap().1;

    (part1, part2)
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = include_str!("example.txt");

    #[test]
    fn test_part1() {
        assert_eq!(solve_product(EXAMPLE).0, 48384);
    }

    #[test]
    fn test_part2() {
        assert_eq!(solve_product(EXAMPLE).1, 11424);
    }
}
