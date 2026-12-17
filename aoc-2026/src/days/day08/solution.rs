pub fn part1(input: &str) -> String {

    let (seed, start, length) = parse(input);
    get_password(seed, start, length)
}

pub fn part2(input: &str) -> String {
    let (seed, start, length) = parse(input);
    get_password(seed, start + 100_000_000_000_000, length)
}

fn parse(input: &str) -> (&str, i64, i64) {
    let inputs: Vec<_> = input.lines()
        .map(|line| line.split(' ').last().unwrap())
        .collect();
    (inputs[0], inputs[1].parse().unwrap(), inputs[2].parse().unwrap())
}

fn get_password(seed: &str, start: i64, length: i64) -> String {
    let len = i64::try_from(seed.len()).unwrap();
    (start..start + length)
        .map(|mut index| {
            while index > len {
                // quadratic formula
                let n = ((-1f64 + ((1 + 8 * (index - len)) as f64).sqrt()) / 2f64).ceil() as i64;
                // get previous index
                index = n - index + len + (n.pow(2) + n) / 2;
            }
            seed.chars().nth((index - 1) as usize).unwrap() // 1 based index
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = include_str!("example.txt");

    #[test]
    fn test_part1() {
        assert_eq!(part1(EXAMPLE), "dceacbed");
    }

    #[test]
    fn test_part2() {
        assert_eq!(part2(EXAMPLE), "edebcaac");
    }
}
