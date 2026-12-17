use std::cmp::max;
use std::collections::{HashMap, HashSet, VecDeque};
use crate::common::grid::RC;
use crate::common::parse::extract_numbers;

pub fn run(input: &str, is_example: bool) -> (usize, String) {
    let unfolded: HashMap<usize, RC> = unfold(input);
    let max = unfolded
        .values()
        .max()
        .unwrap();
    let mid = RC::new(max.r / 2, max.c / 2);
    let part1 = *unfolded
        .iter()
        .find(|&(_, &rc)| rc == mid)
        .unwrap()
        .0;

    let track = part2(is_example, unfolded.clone());
    let track2 = part2(is_example, unfolded.iter()
        .map(|(&i, rc)| (i, RC::new(-rc.r, rc.c)))
        .collect()
    );

    (part1, track.or(track2).unwrap().to_string())
}

fn part2(is_example: bool, unfolded: HashMap<usize, RC>) -> Option<RC> {
    let (goal, a1, a2) = if is_example {
        (7usize, RC::new(11, 20), RC::new(10, 22))
    } else {
        (2026usize, RC::new(47, 30), RC::new(29, 59))
    };

    let mut track = *unfolded.get(&goal).unwrap();
    let n1 = *unfolded.get(&1).unwrap();
    let mut n2 = *unfolded.get(&2).unwrap();

    let diff = a1.diff(n1);
    track = track.add_rc(diff);
    n2 = n2.add_rc(diff);

    let rotation = n2.get_rotation(a2, a1);

    if rotation.is_none() {
        return None;
    }

    Some(track.rotate(rotation.unwrap(), a1))
}

fn unfold(input: &str) -> HashMap<usize, RC> {
    let mut g = Graph::new();
    input.lines()
        .map(extract_numbers::<usize>)
        .for_each(|mut nums| {
            let from = nums.next().unwrap();
            for to in nums {
                g.add_edge(from, to);
            }
        });

    let mut unfolded: HashMap<usize, RC> = HashMap::new();
    let corner = (0..).find(|&n: &usize| g.is_corner(n)).unwrap();
    let mut neighbors = g.neighbors(corner);
    let a = neighbors.next().unwrap();
    let b = neighbors.next().unwrap();
    unfolded.insert(corner, RC::new(0, 0));
    unfolded.insert(*a, RC::new(1, 0));
    unfolded.insert(*b, RC::new(0, 1));

    let mut q = VecDeque::new();
    q.push_back(a);
    q.push_back(b);
    while !q.is_empty() {
        let u = q.pop_front().unwrap();
        let rc = unfolded[u];
        for v in g.neighbors(*u) {
            if unfolded.contains_key(v) {
                continue;
            }
            let shared = g.neighbors(*v)
                .find(|&w| unfolded.contains_key(w) && w != u);
            match shared {
                Some(w) => {
                    let urc = unfolded.get(u).unwrap();
                    let wrc = unfolded.get(w).unwrap();
                    unfolded.insert(*v, RC::new(
                        max(urc.r, wrc.r),
                        max(urc.c, wrc.c),
                    ));
                    q.push_back(v);
                },
                None => {
                    if !g.is_inner(*v) && (rc.r == 0 || rc.c == 0) {
                        unfolded.insert(*v, if rc.r == 0 {
                            RC::new(0, rc.c + 1)
                        } else {
                            RC::new(rc.r + 1, 0)
                        });
                        q.push_back(v);
                    }
                }
            }
        }
    }
    unfolded
}

struct Graph {
    adj: Vec<HashSet<usize>>,
}

impl Graph {
    pub fn new() -> Graph {
        Self { adj: Vec::new() }
    }

    pub fn add_edge(&mut self, from: usize, to: usize) {
        let max_node = from.max(to);
        if max_node >= self.adj.len() {
            self.adj.resize_with(max_node + 1, HashSet::new);
        }
        self.adj[from].insert(to);
        self.adj[to].insert(from);
    }

    pub fn is_corner(&self, n: usize) -> bool {
        self.adj[n].len() == 2
    }

    pub fn is_inner(&self, n: usize) -> bool {
        self.adj[n].len() == 4
    }

    pub fn neighbors(&self, n: usize) -> impl Iterator<Item = &usize> {
        self.adj[n].iter()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = include_str!("example.txt");

    #[test]
    fn test_part1() {
        assert_eq!(run(EXAMPLE, true).0, 6);
    }

    #[test]
    fn test_part2() {
        assert_eq!(run(EXAMPLE, true).1, "12,22");
    }
}
