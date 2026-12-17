mod solution;

const INPUT: &str = include_str!("input.txt");
const EXAMPLE: &str = include_str!("example.txt");

pub fn run(use_example: bool) {
    let input = if use_example { EXAMPLE } else { INPUT };

    let solve = solution::solve(input);
    println!("Day 9");
    println!("Part 1: {}", solve.0);
    println!("Part 2: {}", solve.1);
}
