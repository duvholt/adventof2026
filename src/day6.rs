use std::collections::{HashMap, HashSet};

pub fn part1(contents: String) -> String {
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
    contents.to_string()
}

#[cfg(test)]
mod tests {
    use std::fs;

    use super::*;

    #[test]
    fn test_part1() {
        assert_eq!(part1(fs::read_to_string("./input/6/real.txt").unwrap()), "");
    }

    #[test]
    fn test_part2() {
        assert_eq!(part2(fs::read_to_string("./input/6/real.txt").unwrap()), "");
    }
}
