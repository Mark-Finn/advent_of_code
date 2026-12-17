use std::collections::HashMap;
use std::iter::repeat_n;

pub fn part1(input: &str) -> i32 {
    let map: HashMap<_, _> = "roygbv"
        .as_bytes().iter()
        .enumerate()
        .map(|(idx, chr)| (chr, i32::try_from(idx).unwrap()))
        .collect();
    let mut curr = 0;
    input
        .as_bytes().iter()
        .map(|chr| *map.get(&chr).unwrap())
        .fold(0, |mut acc, next| {
            acc += next - curr;
            if curr >= next { acc += 6 }
            curr = next;
            acc
        })
}

pub fn part2(input: &str) -> i32 {
    let counts = input
        .as_bytes().iter()
        .fold(HashMap::new(), |mut map, num| {
            *map.entry(num).or_insert(0) += 1;
            map
        });
    let reordered: String = "rvbgyo"
        .as_bytes().iter()
        .flat_map(|chr| repeat_n(*chr as char, *counts.get(&chr).unwrap_or(&0)))
        .collect();
    part1(&reordered)
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = include_str!("example.txt");

    #[test]
    fn test_part1() {
        assert_eq!(part1(EXAMPLE), 21);
    }

    #[test]
    fn test_part2() {
        assert_eq!(part2(EXAMPLE), 33);
    }
}
