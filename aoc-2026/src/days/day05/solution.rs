use std::collections::HashSet;
use itertools::{repeat_n, Itertools};
use crate::common::pathing::explore;

pub fn part1(input: &str) -> i32 {
    let buttons = buttons(input);
    (0..=3)
        .flat_map(|k| repeat_n(buttons.iter(), k).multi_cartesian_product())
        .map(|perm| perm.iter()
            .fold(0, |mut acc, button| {
                acc = button.apply(acc);
                acc
            })
        )
        .collect::<HashSet<_>>()
        .iter()
        .sum()
}

pub fn part2(input: &str) -> i32 {
    let buttons = buttons(input);
    explore(0, |n| {
        buttons.iter()
            .map(move |&b| b.apply(n))
            .filter(|&x| x < 10_000)
    }).iter().sum()
}

#[derive(Debug, Clone, Copy)]
enum Op {
    Append(char),
    Mult(i32),
    Div(i32),
    Replace(char, char),
    Oct,
    Back,
}

impl Op {
    fn apply(&self, n: i32) -> i32 {
        match *self {
            Op::Append(a) => {
                let mut s = n.to_string();
            s.push(a);
                s.parse::<i32>().unwrap()
            }
            Op::Mult(m) => n * m,
            Op::Div(d) => n / d,
            Op::Replace(a, b) => n.to_string().chars()
                .map(|c| if c == a { b } else { c })
                .collect::<String>()
                .parse::<i32>()
                .unwrap(),
            Op::Oct => format!("{:o}", n).parse::<i32>().unwrap(),
            Op::Back => {
                let mut s = n.to_string();
                s.pop();
                s.parse::<i32>().unwrap_or(0)
            }
        }
    }
}

fn buttons(input: &str) -> Vec<Op> {
    input.split(' ')
        .map(|s| match s.as_bytes() {
            [b'[', a @ b'0'..=b'9', b']'] => Op::Append(*a as char),
            [b'[', b'*', m @ .., b']'] => Op::Mult(to_i32(m)),
            [b'[', b'/', d @ .., b']'] => Op::Div(to_i32(d)),
            [b'[', a @ b'0'..=b'9', b'-', b'>', b @ b'0'..=b'9', b']']
                => Op::Replace(*a as char, *b as char),
            b"[oct]" => Op::Oct,
            b"[bksp]" => Op::Back,
            _ => panic!("invalid input"),
        })
        .collect()
}

fn to_i32(bytes: &[u8]) -> i32 {
    std::str::from_utf8(bytes).unwrap().parse().unwrap()
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = include_str!("example.txt");

    #[test]
    fn test_part1() {
        assert_eq!(part1(EXAMPLE), 4268);
    }

    #[test]
    fn test_part2() {
        assert_eq!(part2(EXAMPLE), 35332647);
    }
}
