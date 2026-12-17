use itertools::Itertools;

pub fn part1(input: &str) -> i32 {
    input.lines()
        .map(calc)
        .sum()
}

pub fn part2(input: &str) -> i32 {
    calc(&input.lines().collect::<String>())
}

fn calc(input: &str) -> i32 {
    (1..).find(|&step| {
        (0..step).all(|offset| {
            input.as_bytes().iter()
                .skip(offset)
                .step_by(step)
                .filter(|&c| *c != b'?')
                .all_equal()
        })
    }).unwrap() as i32
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = include_str!("example.txt");

    #[test]
    fn test_part1() {
        assert_eq!(part1(EXAMPLE), 31);
    }

    #[test]
    fn test_part2() {
        assert_eq!(part2(EXAMPLE), 16);
    }
}
