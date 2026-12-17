use std::collections::{HashMap};
use std::iter;
use pathfinding::prelude::{dijkstra_all};

pub fn part1(input: &str) -> u64 {
    let mut rooms = input.split("\r\n\r\n\r\n")
        .map(parse_room)
        .collect::<HashMap<_, _>>();
    let max_depth = 9;
    for depth in 1..=max_depth {
        let room_catalog: HashMap<_, _> = rooms
            .iter()
            .map(|(&id, room)| (id, room.graph.clone()))
            .collect();
        for (&id, r) in rooms.iter_mut() {
            if depth != max_depth || id == (b'T') {
                r.recur(depth, &|id| room_catalog.get(id).unwrap());
            }
        }
    }
    // assume only one left to right edge
    rooms.get(&b'T').unwrap().graph.get_left_to_right_cost().unwrap()
}

fn parse_room(input: &str) -> (u8, Room) {
    let parts = input.split("\r\n\r\n").collect::<Vec<_>>();
    let name_parts = parts[0].as_bytes();
    let recursive = parts[1].lines()
        .map(|line| line.as_bytes().to_vec())
        .collect::<Vec<_>>();
    let mundane = RoomGraph::mundane(&parts[2].lines()
        .map(|line| line.as_bytes())
        .collect::<Vec<_>>());
    (name_parts[6], Room::new(recursive, mundane))
}

struct Room {
    recursion_template: Vec<Vec<u8>>,
    graph: RoomGraph,
}

impl Room {
    fn new(recursion_template: Vec<Vec<u8>>, mundane: RoomGraph) -> Self {
        Self { recursion_template, graph: mundane }
    }

    fn recur<'a>(&mut self, depth: u32, room_factory: &impl Fn(&u8) -> &'a RoomGraph) {
        let mut outside_nodes = Vec::new();
        let mut edges: HashMap<Node, HashMap<Node, u64>> = HashMap::new();
        let row_count = self.recursion_template.len() as i64;

        for (r, row) in self.recursion_template.iter().enumerate() {
            let r = r as i64;
            let col_count = row.len() as i64;

            for (c, room_id) in row.iter().enumerate() {
                let c = c as i64;
                let room = room_factory(room_id);
                let offset_room = room.offset(r * col_count.pow(depth), c * row_count.pow(depth));

                if r == 0 {
                    outside_nodes.extend(offset_room.get_nodes_with_door(Direction::Up));
                } else if r == row_count - 1 {
                    outside_nodes.extend(offset_room.get_nodes_with_door(Direction::Down));
                }
                if c == 0 {
                    outside_nodes.extend(offset_room.get_nodes_with_door(Direction::Left));
                } else if c == col_count - 1 {
                    outside_nodes.extend(offset_room.get_nodes_with_door(Direction::Right));
                }

                edges.extend(offset_room.edges);
            }
        }

        let mut new_edges: HashMap<Node, HashMap<Node, u64>> = HashMap::new();
        for &start in &outside_nodes {
            let costs = dijkstra_all(&start, |n| {
                edges
                    .get(n)
                    .into_iter()
                    .flatten()
                    .map(|(&next, &cost)| (next, cost))
                    .chain(iter::once((n.get_node_through_door(), 1)))
            });
            for &end in &outside_nodes {
                if let Some(&(_, cost)) = costs.get(&end) {
                    new_edges.entry(start)
                        .or_default()
                        .insert(end, cost);
                }
            }
        }

        self.graph = RoomGraph::new(new_edges)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
enum Direction {
    Up,
    Down,
    Left,
    Right,
}

impl Direction {
    fn flip(&self) -> Direction {
        match self {
            Direction::Up => Direction::Down,
            Direction::Down => Direction::Up,
            Direction::Left => Direction::Right,
            Direction::Right => Direction::Left,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
struct Node {
    r: i64,
    c: i64,
    door_direction: Direction,
}

impl Node {
    fn new(r: i64, c: i64, door_direction: Direction) -> Self {
        Self { r, c, door_direction }
    }

    fn get_node_through_door(&self) -> Self {
        let mut r = self.r;
        let mut c = self.c;
        match self.door_direction {
            Direction::Up => r -= 1,
            Direction::Down => r += 1,
            Direction::Left => c -= 1,
            Direction::Right => c += 1,
        }
        Self::new(r, c, self.door_direction.flip())
    }

    fn offset(&self, dr: i64, dc: i64) -> Self {
        Self::new(self.r + dr, self.c + dc, self.door_direction)
    }
}

#[derive(Clone)]
struct RoomGraph {
    edges: HashMap<Node, HashMap<Node, u64>>,
}

impl RoomGraph {
    fn new(edges: HashMap<Node, HashMap<Node, u64>>) -> Self {
        Self { edges }
    }

    fn mundane(grid: &[&[u8]]) -> Self {
        // assume grid square with doors in middle of each side
        let size = grid.len() as i64;
        let mid = size / 2;
        let mut edges: HashMap<Node, HashMap<Node, u64>> = HashMap::new();
        let doors = [
            (0, mid, Direction::Up),
            (mid, 0, Direction::Left),
            (size - 1, mid, Direction::Down),
            (mid, size - 1, Direction::Right),
        ];
        for &(start_r, start_c, door_direction) in doors.iter() {
            let node_start = Node::new(start_r, start_c, door_direction);
            let start = (start_r, start_c);
            let costs = dijkstra_all(&start, |&(r, c)| {
                [(0, 1), (0, -1), (-1, 0), (1, 0)]
                    .into_iter()
                    .filter_map(move |(dr, dc)| {
                        let nr = r + dr;
                        let nc = c + dc;
                        if nr >= 0 && nc >= 0 && nr < size && nc < size && grid[nr as usize][nc as usize] == b'.' {
                            Some(((nr, nc), 1u64))
                        } else {
                            None
                        }
                    })
            });
            for &(end_r, end_c, door_direction) in doors.iter() {
                let node_end = Node::new(end_r, end_c, door_direction);
                let end = (end_r, end_c);
                if let Some(&(_, cost)) = costs.get(&end) {
                    edges.entry(node_start)
                        .or_default()
                        .insert(node_end, cost);
                }
            }
        }
        Self { edges }
    }

    fn get_left_to_right_cost(&self) -> Option<u64> {
        self.edges
            .iter()
            .flat_map(|(k1, inner_map)| {
                inner_map.iter().map(move |(k2, v)| (k1, k2, v))
            })
            .find(|(a, b, _)| {
                a.door_direction == Direction::Left && b.door_direction == Direction::Right
            })
            .and_then(|(_, _, cost)| Some(*cost))
    }

    fn offset(&self, dr: i64, dc: i64) -> Self {
        Self::new(self
            .edges
            .iter()
            .map(|(from_node, inner_map)| {
                let new_inner = inner_map
                    .iter()
                    .map(|(to_node, &cost)| (to_node.offset(dr, dc), cost))
                    .collect();

                (from_node.offset(dr, dc), new_inner)
            })
            .collect()
        )
    }

    fn get_nodes_with_door(&self, door_direction: Direction) -> Vec<Node> {
        self.edges.keys().into_iter()
            .filter(|&node| node.door_direction == door_direction)
            .map(|node| node.clone())
            .collect()
    }
}


#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = include_str!("example.txt");

    #[test]
    fn test_part1() {
        assert_eq!(part1(EXAMPLE), 19472200);
    }
}
