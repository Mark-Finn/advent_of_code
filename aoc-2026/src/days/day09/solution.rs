use std::fmt;
use crate::common::grid::RC;

pub fn solve(input: &str) -> (u64, u64) {
    let mut g: Vec<Vec<Trace>> = input
        .lines()
        .map(|line| line.chars().map(Trace::from_char).collect())
        .collect();
    let max_r = g.len() - 1;
    let max_c = g[0].len() - 1;
    (0..=max_r)
        .for_each(|r| {
            g[r][0].eliminate(Direction::Left);
            g[r][max_c].eliminate(Direction::Right);
        });
    (0..=max_c)
        .for_each(|c| {
            g[0][c].eliminate(Direction::Up);
            g[max_r][c].eliminate(Direction::Down);
        });

    let mut grid = Grid::try_new(g).unwrap();
    let part1 = grid.print_time();
    let part2 = grid.solve_part2().unwrap();

    // println!("{:?}", grid);
    (part1, part2)
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u8)]
enum Direction {
    Up = 0b1000,
    Down = 0b0100,
    Left = 0b0010,
    Right = 0b0001,
}

impl Direction {
    pub fn add(&self, rc: &RC) -> RC {
        match self {
            Direction::Up => RC::new(rc.r - 1, rc.c),
            Direction::Down => RC::new(rc.r + 1, rc.c),
            Direction::Left => RC::new(rc.r, rc.c - 1),
            Direction::Right => RC::new(rc.r, rc.c + 1),
        }
    }

    pub fn flip(&self) -> Direction {
        match self {
            Direction::Up => Direction::Down,
            Direction::Down => Direction::Up,
            Direction::Left => Direction::Right,
            Direction::Right => Direction::Left,
        }
    }
}

const DAMAGED: u8 = 0b1111;
const OBSTRUCTION: u8 = 0b0000;
const UP_LEFT: u8 = Direction::Up as u8 | Direction::Left as u8;
const UP_RIGHT: u8 = Direction::Up as u8 | Direction::Right as u8;
const DOWN_LEFT: u8 = Direction::Down as u8 | Direction::Left as u8;
const DOWN_RIGHT: u8 = Direction::Down as u8 | Direction::Right as u8;
const HORIZONTAL: u8 = Direction::Left as u8 | Direction::Right as u8;
const VERTICAL: u8 = Direction::Up as u8 | Direction::Down as u8;

struct Grid {
    grid: Vec<Vec<Trace>>,
    obstructions: u32,
    deductions: Vec<Deduction>,
    undo_list: Vec<(RC, Trace)>,
}

impl Grid {
    fn try_new(grid: Vec<Vec<Trace>>) -> Option<Self> {
        let mut obstructions = 0;
        let deductions = grid.iter()
            .enumerate()
            .flat_map(|(r, traces)| {
                traces.iter()
                    .enumerate()
                    .flat_map(|(c, trace)| {
                        if trace.is_obstruction() {
                            obstructions += 1;
                        }
                        trace.get_deductions(&RC::new(r as i32, c as i32))
                    }).collect::<Vec<_>>()
            })
            .collect::<Vec<_>>();
        let mut new = Self { grid, obstructions, deductions, undo_list: Vec::new() };
        new.propagate().then_some(new)
    }

    fn propagate(&mut self) -> bool {
        while !self.deductions.is_empty() {
            let deduction = self.deductions.pop().unwrap();
            let result = self.apply_deduction(deduction);
            if result == Result::Contradiction {
                self.deductions.clear();
                return false;
            }
        }
        true
    }

    fn apply_deduction(&mut self, deduction: Deduction) -> Result {
        let Some(row) = self.grid.get_mut(deduction.rc.r as usize) else { return Result::Unchanged };
        let Some(trace) = row.get_mut(deduction.rc.c as usize) else { return Result::Unchanged };
        let before = *trace;
        let result = trace.apply_deduction(deduction);
        if result != Result::Unchanged {
            self.undo_list.push((deduction.rc, before));
            self.deductions.extend(trace.get_deductions(&deduction.rc));
        }
        if before.get_solution().is_none() && trace.get_solution().is_some() && self.is_partial_loop(&deduction.rc) {
            Result::Contradiction
        } else {
            result
        }
    }

    fn print_time(&self) -> u64 {
        self.grid
            .iter()
            .enumerate()
            .flat_map(|(r, row)| {
                row.iter().enumerate().map(move |(c, trace)| {
                    trace.print_time(&RC::new(r as i32, c as i32))
                })
            })
            .sum()
    }

    fn rollback(&mut self, checkpoint: usize) {
        self.deductions.clear();
        while self.undo_list.len() > checkpoint {
            let (rc, prev_trace) = self.undo_list.pop().unwrap();
            self.grid[rc.r as usize][rc.c as usize] = prev_trace;
        }
    }

    fn solve_part2(&mut self) -> Option<u64> {
        let best = self.grid.iter().enumerate()
            .flat_map(|(r, row)| row.iter().enumerate().map(move |(c, t)| (r, c, t)))
            .filter(|(_, _, t)| !t.is_obstruction() && t.get_solution().is_none())
            .min_by_key(|(_, _, t)| (t.options.count_ones(), std::cmp::Reverse(t.forced.count_ones())))
            .map(|(r, c, _)| (r, c));

        let Some((r, c)) = best else {
            return Some(self.print_time());
        };

        let rc = RC::new(r as i32, c as i32);
        let trace = self.grid[r][c];
        let dir = [Direction::Up, Direction::Down, Direction::Left, Direction::Right]
            .into_iter()
            .find(|&d| (trace.options & (d as u8)) != 0 && (trace.forced & (d as u8)) == 0)
            .unwrap();

        for kind in [DeductionKind::Forced, DeductionKind::Elimination] {
            let cp = self.undo_list.len();
            self.deductions.push(Deduction::new(rc, dir, kind));

            if self.propagate() {
                if let Some(ans) = self.solve_part2() {
                    return Some(ans);
                }
            }

            self.rollback(cp);
        }

        None
    }

    fn is_partial_loop(&mut self, rc: &RC) -> bool {
        let (start_r, start_c) = rc.as_usize_tuple();
        let Some(start_mask) = self.grid[start_r][start_c].get_solution() else {
            return false;
        };
        if start_mask == OBSTRUCTION {
            return false;
        }
        let mut dir = [Direction::Up, Direction::Down, Direction::Left, Direction::Right]
            .into_iter()
            .find(|&d| start_mask & (d as u8) != 0)
            .unwrap();
        let mut r = start_r;
        let mut c = start_c;
        let mut steps = 0;
        let total_traces = (self.grid.len() * self.grid[0].len()) as u32 - self.obstructions;
        loop {
            match dir {
                Direction::Up => r -= 1,
                Direction::Down => r += 1,
                Direction::Left => c -= 1,
                Direction::Right => c += 1,
            };
            steps += 1;
            if r == start_r && c == start_c {
                return steps < total_traces;
            }
            let Some(mask) = self.grid[r][c].get_solution() else {
                return false;
            };
            let forbid_dir = dir.flip();
            dir = [Direction::Up, Direction::Down, Direction::Left, Direction::Right]
                .into_iter()
                .find(|&d| d != forbid_dir && mask & (d as u8) != 0)
                .unwrap();
        }
    }
}

impl fmt::Debug for Grid {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let max_r = self.grid.len() - 1;
        let max_c = self.grid[0].len() - 1;
        for r in 0..=max_r {
            for c in 0..=max_c {
                let ch = self.grid[r][c].to_char();
                write!(f, "{}", ch)?;
            }
            if r < max_r {
                writeln!(f)?;
            }
        }
        Ok(())
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
struct Trace {
    options: u8,
    forced: u8,
}

impl Trace {
    fn is_obstruction(&self) -> bool {
        self.options == 0 && self.forced == 0
    }

    fn is_contradiction(&self) -> bool {
        if self.is_obstruction() {
            return false;
        }
        self.forced & self.options != self.forced
            || self.forced.count_ones() > 2
            || self.options.count_ones() < 2
    }

    fn apply_deduction(&mut self, deduction: Deduction) -> Result {
        let before = self.clone();
        match deduction.kind {
            DeductionKind::Forced => self.force(deduction.direction),
            DeductionKind::Elimination => self.eliminate(deduction.direction),
        };
        if self.is_contradiction() {
            Result::Contradiction
        } else if &before == self {
            Result::Unchanged
        } else {
            Result::Changed
        }
    }

    fn force(&mut self, direction: Direction) {
        self.forced |= direction as u8
    }

    fn eliminate(&mut self, direction: Direction) {
        self.options &= !(direction as u8)
    }

    fn get_deductions(&self, rc: &RC) -> Vec<Deduction> {
        let Some(solution) = self.get_solution() else { return Vec::new() };
        [Direction::Up, Direction::Down, Direction::Left, Direction::Right]
            .iter()
            .map(|&dir| {
                let deduction_kind = if solution & (dir as u8) == 0 {
                    DeductionKind::Elimination
                } else {
                    DeductionKind::Forced
                };
                Deduction::new(dir.add(rc), dir.flip(), deduction_kind)
            })
            .collect::<Vec<_>>()
    }

    fn get_solution(&self) -> Option<u8> {
        if self.is_obstruction() {
            Some(OBSTRUCTION)
        } else if self.is_contradiction() {
            None
        } else if self.forced.count_ones() == 2 {
            Some(self.forced)
        } else if self.options.count_ones() == 2 {
            Some(self.options)
        } else {
            None
        }
    }

    fn print_time(self, position: &RC) -> u64 {
        u64::try_from((position.r + 1000 * position.c + 1) * match self.get_solution().unwrap_or(DAMAGED) {
            VERTICAL => 2,
            HORIZONTAL => 3,
            DOWN_RIGHT => 5,
            DOWN_LEFT => 7,
            UP_RIGHT => 11,
            UP_LEFT => 13,
            _ => 0,
        }).unwrap()
    }

    fn to_char(self) -> char {
        match self.get_solution().unwrap_or(DAMAGED) {
            OBSTRUCTION => '█',
            VERTICAL => '│',
            HORIZONTAL => '─',
            DOWN_RIGHT => '╭',
            DOWN_LEFT => '╮',
            UP_RIGHT => '╰',
            UP_LEFT => '╯',
            _ => '?',
        }
    }

    fn from_char(ch: char) -> Trace {
        let options = match ch {
            '#' => OBSTRUCTION,
            '.' => DAMAGED,
            '|' => VERTICAL,
            '-' => HORIZONTAL,
            'F' => DOWN_RIGHT,
            '7' => DOWN_LEFT,
            'L' => UP_RIGHT,
            'J' => UP_LEFT,
            _ => unreachable!(),
        };
        Trace {options, forced: 0}
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Result {
    Changed,
    Unchanged,
    Contradiction,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Deduction {
    rc: RC,
    direction: Direction,
    kind: DeductionKind,
}

impl Deduction {
    fn new(rc: RC, direction: Direction, kind: DeductionKind) -> Self {
        Self { rc, direction, kind }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum DeductionKind {
    Forced,
    Elimination,
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = include_str!("example.txt");

    #[test]
    fn test_part1() {
        assert_eq!(solve(EXAMPLE).0, 1853455);
    }

    #[test]
    fn test_part2() {
        assert_eq!(solve(EXAMPLE).1, 2663193);
    }
}
