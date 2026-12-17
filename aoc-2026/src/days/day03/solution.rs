use std::collections::HashSet;
use crate::common::grid::{char_cordinates, bounds, RC, Rect};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct Square {
    pub a: RC,
    pub b: RC,
}

impl Square {
    pub fn new(a: RC, b: RC) -> Self {
        Self { a, b }
    }

    pub fn other_diag(&self) -> Option<Self> {
        let dr = self.b.r - self.a.r;
        let dc = self.b.c - self.a.c;

        if (dr & 1) != (dc & 1) {
            return None;
        }

        let c = RC::new(
            (self.a.r + self.b.r + dc) >> 1,
            (self.a.c + self.b.c - dr) >> 1,
        );
        let d = RC::new(
            (self.a.r + self.b.r - dc) >> 1,
            (self.a.c + self.b.c + dr) >> 1,
        );

        Some(Self::new(c, d))
    }
}

pub fn part1(input: &str) -> i32 {
    let bounds = bounds(input);
    let set: HashSet<_> = char_cordinates(input, b'#').collect();
    set
        .iter()
        .map(|rc| rc
            .walk(1, 1, bounds)
            .skip(1)
            .filter(|bot_right| {
                let rect = Rect::new(*rc, *bot_right).other_diag();
                set.contains(&bot_right) && set.contains(&rect.a) && set.contains(&rect.b)
            })
            .count() as i32
        )
        .sum()
}

pub fn part2(input: &str) -> i32 {
    let set: HashSet<_> = char_cordinates(input, b'#').collect();
    set
        .iter()
        .map(|a| {
            set
                .iter()
                .filter(|b| a.r <= b.r && a.c < b.c)
                .map(|b| Square::new(*a, *b))
                .filter(|s| {
                    let sr = s.other_diag();
                    sr.is_some() && set.contains(&sr.unwrap().a) && set.contains(&sr.unwrap().b)
                })
                .count() as i32
        })
        .sum()
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = include_str!("example.txt");

    #[test]
    fn test_part1() {
        assert_eq!(part1(EXAMPLE), 5);
    }

    #[test]
    fn test_part2() {
        assert_eq!(part2(EXAMPLE), 6);
    }
}
