use std::collections::{HashMap, HashSet};

pub fn part1(contents: String) -> String {
    let mut connections = parse_connections(contents);

    // slowly remove edges
    while connections.len() > 1 {
        let edges: Vec<(u32, HashSet<u32>)> = connections
            .iter()
            .filter(|(_node, edges)| edges.len() < 4)
            .map(|(n, e)| (*n, e.clone()))
            .collect();
        for (node, edges) in edges {
            connections.remove(&node);
            for edge in edges {
                connections.entry(edge).and_modify(|nodes| {
                    nodes.remove(&node);
                });
            }
        }
    }

    connections.iter().next().unwrap().0.to_string()
}

pub fn part2(contents: String) -> String {
    let connections = parse_connections(contents);

    let length = connections.len().isqrt();

    let grid: Vec<Vec<Option<u32>>> = vec![vec![None; length]; length];
    let remaining: HashSet<_> = connections.keys().cloned().collect();
    let position = 0;
    let grid = backtrack(&connections, grid, remaining, position, length);

    if let Some((diff, grid)) = grid {
        for (y, row) in grid.iter().enumerate() {
            for (x, node) in row.iter().enumerate() {
                let node = node.unwrap();
                if node == 2026 {
                    return format!("{},{}", x as isize + diff.0, y as isize + diff.1);
                }
            }
        }
    }

    "no solution".to_string()
}

type Coord = (isize, isize);
type Grid = Vec<Vec<Option<u32>>>;

fn backtrack(
    connections: &HashMap<u32, HashSet<u32>>,
    grid: Grid,
    remaining: HashSet<u32>,
    position: usize,
    length: usize,
) -> Option<(Coord, Grid)> {
    let x = position % length;
    let y = position / length;

    if position == connections.len() {
        let mut nodes = [(-1, -1); 3];
        for (y, row) in grid.iter().enumerate() {
            for (x, node) in row.iter().enumerate() {
                let node = node.unwrap();
                if let 1..=3 = node {
                    nodes[node as usize - 1] = (x as isize, y as isize);
                }
            }
        }
        let diff = |n1: (isize, isize), node2: (isize, isize)| (n1.0 - node2.0, n1.1 - node2.1);

        let expected_nodes = vec![(47, 30), (29, 59), (56, 35)];

        for (i1, (&node1, &e_node1)) in nodes.iter().zip(&expected_nodes).enumerate() {
            for (i2, (&node2, &e_node2)) in nodes.iter().zip(&expected_nodes).enumerate() {
                let node1_2_diff = diff(node1, node2);
                let e_diff = diff(e_node1, e_node2);
                if node1_2_diff != diff(e_node1, e_node2) {
                    println!(
                        "Wrong diff! {:?} {:?} ({}, {})",
                        node1_2_diff, e_diff, i1, i2
                    );
                    return None;
                }
            }
        }

        let actual_diff = diff(expected_nodes[0], nodes[0]);

        return Some((actual_diff, grid));
    }
    'node: for &node in &remaining {
        let node_connections = connections.get(&node).unwrap();
        let mut remaining = remaining.clone();
        remaining.remove(&node);
        let mut grid = grid.clone();
        grid[y][x] = Some(node);

        if x == 0 && y == 0 {
            // top-left corner
            if node_connections.len() != 2 {
                continue 'node;
            }
        } else {
            for (rel_x, rel_y) in [(0, -1), (-1, 0)] {
                let n_x: isize = (x as isize) + rel_x;
                let n_y: isize = (y as isize) + rel_y;
                // top row
                if n_y < 0 {
                    if n_x == (length as isize - 1) {
                        // top-right corner
                        if node_connections.len() != 2 {
                            continue 'node;
                        }
                    } else {
                        if node_connections.len() != 3 {
                            continue 'node;
                        }
                    }
                    continue;
                }
                // left column
                if n_x < 0 {
                    if n_y == (length as isize - 1) {
                        // bottom-right corner
                        if node_connections.len() != 2 {
                            continue 'node;
                        }
                    } else {
                        if node_connections.len() != 3 {
                            continue 'node;
                        }
                    }
                    continue;
                }

                let n_node = grid[n_y as usize][n_x as usize];
                match n_node {
                    Some(n_node) => {
                        // must be connected to previous nodes
                        if !node_connections.contains(&n_node) {
                            continue 'node;
                        }
                    }
                    None => panic!("Iterating wrong"),
                }
            }
        }

        if let Some(node) = backtrack(connections, grid, remaining, position + 1, length) {
            return Some(node);
        }
    }
    None
}

#[allow(unused)]
fn print_grid(grid: &[Vec<Option<u32>>]) {
    for row in grid {
        let mut s = Vec::new();
        for node in row {
            match node {
                Some(n) => {
                    s.push(format!("{: >4}", n));
                }
                None => {
                    s.push(format!("{: >4}", '.'));
                }
            }
        }
        println!("{}", s.into_iter().collect::<String>());
    }
}

fn parse_connections(contents: String) -> HashMap<u32, HashSet<u32>> {
    let mut connections: HashMap<u32, HashSet<u32>> = HashMap::new();
    for line in contents.lines() {
        let mut nodes = line.split("-");
        let from: u32 = nodes.next().unwrap().parse().unwrap();
        let to: Vec<u32> = nodes
            .next()
            .unwrap()
            .split(",")
            .map(|n| n.parse().unwrap())
            .collect();

        connections.entry(from).or_default().extend(to.clone());
        for to1 in to {
            connections.entry(to1).or_default().insert(from);
        }
    }
    connections
}

#[cfg(test)]
mod tests {
    use std::fs;

    use super::*;

    #[test]
    fn test_part1() {
        assert_eq!(
            part1(fs::read_to_string("./input/6/real.txt").unwrap()),
            "215"
        );
    }

    #[test]
    fn test_part2() {
        assert_eq!(
            part2(fs::read_to_string("./input/6/real.txt").unwrap()),
            "37,52"
        );
    }
}
