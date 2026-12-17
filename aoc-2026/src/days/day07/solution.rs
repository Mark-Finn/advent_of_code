use z3::ast::Int;
use z3::{Solver};

pub fn run(input: &str) -> (String, String) {
    let solver = Solver::new();
    input
        .lines()
        .for_each(|line| {
            let tokens: Vec<_> = line.split([' ', ',']).collect();
            let nums: Vec<_> = tokens.iter()
                // multiply by two to avoid potential 0.5 in midpoint calculations
                .map(|s| 2 * s.parse::<i32>().unwrap_or(0))
                .collect();
            let lhs = tokens[0];
            let lx = Int::new_const(format!("{lhs}x"));
            let ly = Int::new_const(format!("{lhs}y"));
            if tokens[2] == "at" {
                solver.assert(lx.eq(nums[3]));
                solver.assert(ly.eq(nums[4]));
            }
            else if tokens[4] == "from" {
                let dx = nums[2];
                let dy = nums[3];
                let rhs = tokens[5];
                let rx = Int::new_const(format!("{rhs}x"));
                let ry = Int::new_const(format!("{rhs}y"));
                solver.assert((lx - dx).eq(rx));
                solver.assert((ly - dy).eq(ry));
            }
            else if tokens[2] == "between" {
                let rhs1 = tokens[3];
                let rx1 = Int::new_const(format!("{rhs1}x"));
                let ry1 = Int::new_const(format!("{rhs1}y"));
                let rhs2 = tokens[5];
                let rx2 = Int::new_const(format!("{rhs2}x"));
                let ry2 = Int::new_const(format!("{rhs2}y"));
                solver.assert((lx * 2).eq(rx1 + rx2));
                solver.assert((ly * 2).eq(ry1 + ry2));
            }
            else {
                panic!();
            }
        });

    let shovel_x = Int::new_const("SHOVELx");
    let shovel_y = Int::new_const("SHOVELy");
    let x_x = Int::new_const("Xx");
    let x_y = Int::new_const("Xy");
    let mut solutions = solver.solutions([shovel_x, shovel_y, x_x, x_y], true);
    let solution = solutions.next().unwrap().map(|x| x.as_i64().unwrap() / 2);
    assert!(solutions.next().is_none());
    (format!("{},{}", solution[0].clone(), solution[1]), format!("{},{}", solution[2], solution[3]))
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = include_str!("example.txt");

    #[test]
    fn test_part1() {
        assert_eq!(run(EXAMPLE).0, "10185,13797");
    }

    #[test]
    fn test_part2() {
        assert_eq!(run(EXAMPLE).1, "0,0");
    }
}
