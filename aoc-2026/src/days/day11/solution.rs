use std::collections::VecDeque;

pub fn solve(input: &str) -> (i64, i64) {
    let statements = parse_statements(input);
    let part1 = statements.iter()
        .fold(2026, |acc, statement| statement.accumulate(acc));
    let part2 = statements.iter()
        .rev()
        .fold(vec![Range::new(2026, 2026)], |goals, statement|
            goals.iter()
                .flat_map(|&g| statement.goal_seek(g))
                .collect::<Vec<_>>()
                .merge_ranges()
        );
    (part1, part2.iter().map(|r| r.len()).sum())
}

fn parse_statements(input: &str) -> Vec<Statement> {
    input.lines()
        .map(|line| {
            let parts = line.split(' ').collect::<Vec<_>>();
            let negated = parts[4] == "acc";
            let addend = if negated {
                parts[2].parse::<i64>().unwrap()
            } else {
                parts[4].parse::<i64>().unwrap()
            };
            if parts.len() == 5 {
                Statement::new(addend, negated)
            } else {
                let comparator = match parts[7] {
                    ">" => Comparator::GreaterThan,
                    "<" => Comparator::LessThan,
                    _ => unreachable!(),
                };
                let comparand = parts[8].parse::<i64>().unwrap();
                Statement::new_conditioned(addend, negated, comparator, comparand)
            }
        })
        .collect()
}

// convention: treating as inclusive
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
struct Range {
    start: i64,
    end: i64,
}

impl Range {
    fn new(start: i64, end: i64) -> Self {
        if start <= end {
            Self { start, end }
        } else {
            Self { start: end, end: start }
        }
    }

    fn try_new(start: i64, end: i64) -> Option<Self> {
        if start <= end {
            Some(Self { start, end })
        } else {
            None
        }
    }

    fn greater_than(&self, n: i64) -> Option<Self> {
        Self::try_new((n + 1).max(self.start), self.end)
    }

    fn greater_than_or_equal(&self, n: i64) -> Option<Self> {
        Self::try_new(n.max(self.start), self.end)
    }

    fn less_than(&self, n: i64) -> Option<Self> {
        Self::try_new(self.start, (n - 1).min(self.end))
    }

    fn less_than_or_equal(&self, n: i64) -> Option<Self> {
        Self::try_new(self.start, n.min(self.end))
    }

    fn does_intersect(&self, other: &Range) -> bool {
        self.start <= (other.end + 1) && (self.end + 1) >= other.start
    }

    fn merge(&self, other: &Range) -> Option<Self> {
        self.does_intersect(other).then(|| Self {
            start: self.start.min(other.start),
            end: self.end.max(other.end),
        })
    }

    fn len(&self) -> i64 {
        self.end - self.start + 1 // may overflow, maybe switch to u64
    }
}

trait RangeVec {
    fn merge_ranges(&self) -> Self;
}

impl RangeVec for Vec<Range> {
    fn merge_ranges(&self) -> Self {
        let mut sorted = self.clone();
        sorted.sort_unstable();
        let mut queue = VecDeque::from(sorted);
        let mut result: Vec<Range> = Vec::with_capacity(queue.len());

        while let Some(mut range) = queue.pop_front() {
            while let Some(&next) = queue.front() && let Some(merged) = range.merge(&next) {
                range = merged;
                queue.pop_front();
            }
            result.push(range);
        }

        result
    }
}

enum Comparator {
    GreaterThan,
    LessThan,
    None,
}

struct Statement {
    addend: i64,
    negated: bool,
    comparator: Comparator,
    comparand: i64,
}

impl Statement {
    fn new(addend: i64, negated: bool) -> Statement {
        Self { addend, negated, comparator: Comparator::None, comparand: 0 }
    }

    fn new_conditioned(addend: i64, negated: bool, comparator: Comparator, comparand: i64) -> Statement {
        Self { addend, comparator, comparand, negated }
    }

    fn accumulate(&self, acc: i64) -> i64 {
        let condition_passed = match self.comparator {
            Comparator::GreaterThan => acc > self.comparand,
            Comparator::LessThan => acc < self.comparand,
            Comparator::None => true,
        };
        if !condition_passed {
            return acc;
        }
        if self.negated {
            -acc + self.addend
            // goal = -acc + addend
            // acc = addend - goal
        } else {
            acc + self.addend
            // goal = acc + addend
            // acc = goal - addend
        }
    }

    fn goal_seek(&self, goal: Range) -> Vec<Range> {
        let acc = if self.negated {
            Range::new(self.addend - goal.start, self.addend - goal.end)
        } else {
            Range::new(goal.start - self.addend, goal.end - self.addend)
        };
        let pass_condition_range = match self.comparator {
            Comparator::GreaterThan => acc.greater_than(self.comparand), // acc > c
            Comparator::LessThan => acc.less_than(self.comparand), // acc < c
            Comparator::None => Some(acc),
        };
        let fail_condition_range = match self.comparator {
            Comparator::GreaterThan => goal.less_than_or_equal(self.comparand), // !(acc > c) -> acc <= c
            Comparator::LessThan => goal.greater_than_or_equal(self.comparand), // !(acc < c) -> acc >= c
            Comparator::None => None,
        };
        let mut result = Vec::new();
        if let Some(range) = pass_condition_range {
            result.push(range);
        }
        if let Some(range) = fail_condition_range {
            result.push(range);
        }
        result
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = include_str!("example.txt");

    #[test]
    fn test_part1() {
        assert_eq!(solve(EXAMPLE).0, 3545);
    }

    #[test]
    fn test_part2() {
        assert_eq!(solve(EXAMPLE).1, 40);
    }
}
