mod solution;

const INPUT: &str = include_str!("input.txt");
const EXAMPLE: &str = include_str!("example.txt");

pub fn run(use_example: bool) {
    let input = if use_example { EXAMPLE } else { INPUT };

    let solution = solution::solve_product(input);
    println!("Day 10");
    println!("Part 1: {}", solution.0);
    println!("Part 2: {}", solution.1);
}
