mod solution;

const INPUT: &str = include_str!("input.txt");
const EXAMPLE: &str = include_str!("example.txt");

pub fn run(use_example: bool) {
    let input = if use_example { EXAMPLE } else { INPUT };

    let (part1, part2) = solution::run(input, use_example);
    println!("Day 6");
    println!("Part 1: {}", part1);
    println!("Part 2: {}", part2);
}
