mod solution;

const INPUT: &str = include_str!("input.txt");
const EXAMPLE: &str = include_str!("example.txt");

pub fn run(use_example: bool) {
    let input = if use_example { EXAMPLE } else { INPUT };

    let run = solution::run(input);
    println!("Day 7");
    println!("Part 1: {}", run.0);
    println!("Part 2: {}", run.1);
}
