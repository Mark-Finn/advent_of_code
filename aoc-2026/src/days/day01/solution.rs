use std::collections::{BinaryHeap, HashMap};
use std::iter::from_fn;

pub fn part1(input: &str) -> i32 {
    product_3(make_heap(input, true))
}

pub fn part2(input: &str) -> i32 {
    product_3(make_heap(input, false))
}

fn make_heap(input: &str, max_heap: bool) -> BinaryHeap<(i32, i32)> {
    input.lines()
        .map(|line| line.parse::<i32>().unwrap())
        .fold(HashMap::new(), |mut map, num| {
            *map.entry(num).or_insert(0) += 1;
            map
        })
        .into_iter()
        .map(|(k, v)| (if max_heap { v } else { -v }, k))
        .collect::<BinaryHeap<_>>()
}

fn product_3(mut heap: BinaryHeap<(i32, i32)>) -> i32 {
    from_fn(|| heap.pop())
        .take(3)
        .map(|(_, k)| k)
        .product()
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = include_str!("example.txt");

    #[test]
    fn test_part1() {
        assert_eq!(part1(EXAMPLE), 186276);
    }

    #[test]
    fn test_part2() {
        assert_eq!(part2(EXAMPLE), 193050);
    }
}
