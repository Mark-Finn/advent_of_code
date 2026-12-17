use std::collections::{HashSet};

pub fn explore<T, F, I>(start: T, mut get_nodes: F) -> HashSet<T>
where
    T: std::cmp::Eq + std::hash::Hash + Copy,
    F: FnMut(T) -> I,
    I: Iterator<Item = T>,
{
    let mut visited = HashSet::new();
    let mut queue = Vec::new();
    visited.insert(start);
    queue.push(start);
    while !queue.is_empty() {
        for node in get_nodes(queue.pop().unwrap()) {
            if !visited.contains(&node) {
                visited.insert(node);
                queue.push(node);
            }
        }
    }
    visited
}