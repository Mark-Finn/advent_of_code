mod solution;

const INPUT: &str = include_str!("input.txt");
const EXAMPLE: &str = include_str!("example.txt");

pub fn run(use_example: bool) {
    let input = if use_example { EXAMPLE } else { INPUT };

    println!("Day 1");
    println!("Part 1: {}", solution::part1(input));
    println!("Part 2: {}", solution::part2(input));
}
