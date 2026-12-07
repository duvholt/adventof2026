use std::{
    collections::{HashMap, HashSet, VecDeque},
    hash::Hash,
};

use rand::seq::SliceRandom;
use regex::Regex;

#[derive(Debug, Clone, Hash, PartialEq, Eq)]
enum Instruction {
    Exact {
        pos: String,
        x: isize,
        y: isize,
    },
    Rel {
        to: String,
        from: String,
        rel_x: isize,
        rel_y: isize,
    },
    Between {
        pos: String,
        first: String,
        second: String,
    },
}

pub fn part1(contents: String) -> String {
    solve(contents, "SHOVEL")
}

pub fn part2(contents: String) -> String {
    solve(contents, "X")
}

fn solve(contents: String, start: &str) -> String {
    let mut instructions = Vec::new();
    let re_exact_coord = Regex::new(r"(\w+) is at (\d+),(\d+)").unwrap();
    let re_rel_coord = Regex::new(r"(\w+) is ([\+|\-|\d]+),([\+|\-|\d]+) from (\w+)").unwrap();
    let re_between = Regex::new(r"(\w+) is between (\w+) and (\w+)").unwrap();
    for line in contents.lines() {
        let instr = if let Some(exact) = re_exact_coord.captures(line) {
            Instruction::Exact {
                pos: exact.get(1).unwrap().as_str().to_string(),
                x: exact.get(2).unwrap().as_str().parse().unwrap(),
                y: exact.get(3).unwrap().as_str().parse().unwrap(),
            }
        } else if let Some(cap) = re_rel_coord.captures(line) {
            Instruction::Rel {
                to: cap.get(1).unwrap().as_str().to_string(),
                rel_x: cap.get(2).unwrap().as_str().parse().unwrap(),
                rel_y: cap.get(3).unwrap().as_str().parse().unwrap(),
                from: cap.get(4).unwrap().as_str().to_string(),
            }
        } else if let Some(cap) = re_between.captures(line) {
            Instruction::Between {
                pos: cap.get(1).unwrap().as_str().to_string(),
                first: cap.get(2).unwrap().as_str().to_string(),
                second: cap.get(3).unwrap().as_str().to_string(),
            }
        } else {
            panic!("");
        };
        instructions.push(instr);
    }

    let mut instr_map: HashMap<String, Vec<Instruction>> = HashMap::new();
    let mut rev_instr_map: HashMap<String, Vec<Instruction>> = HashMap::new();
    let mut coordinates = HashMap::new();
    let mut edges: HashMap<String, HashSet<String>> = HashMap::new();
    let insert_edge = |edges: &mut HashMap<String, HashSet<String>>, vertice: &str, edge: &str| {
        if vertice == edge {
            edges.entry(vertice.to_string()).or_default();
            return;
        }
        edges
            .entry(vertice.to_string())
            .or_default()
            .insert(edge.to_string());

        // edges
        //     .entry(edge.to_string())
        //     .or_default()
        //     .insert(vertice.to_string());
    };

    let mut rev_between: HashMap<(String, String), Vec<String>> = HashMap::new();

    for instr in instructions {
        match &instr {
            Instruction::Exact { pos, x, y } => {
                coordinates.insert(pos.clone(), (*x, *y));
                // instr_map.insert(pos.clone(), instr.clone());
                instr_map
                    .entry(pos.clone())
                    .or_default()
                    .push(instr.clone());

                // edge to self
                insert_edge(&mut edges, pos, pos);
            }
            Instruction::Rel {
                to,
                from,
                rel_x,
                rel_y,
            } => {
                // instr_map.insert(to.clone(), instr.clone());
                instr_map.entry(to.clone()).or_default().push(instr.clone());
                rev_instr_map
                    .entry(from.clone())
                    .or_default()
                    .push(instr.clone());
                insert_edge(&mut edges, to, from);

                // empty
                insert_edge(&mut edges, from, from);
            }
            Instruction::Between { pos, first, second } => {
                // instr_map.insert(pos.clone(), instr.clone());
                instr_map
                    .entry(pos.clone())
                    .or_default()
                    .push(instr.clone());
                rev_instr_map
                    .entry(first.clone())
                    .or_default()
                    .push(instr.clone());
                rev_instr_map
                    .entry(second.clone())
                    .or_default()
                    .push(instr.clone());

                let rev_between_coord = if first > second {
                    (first.clone(), second.clone())
                } else {
                    (second.clone(), first.clone())
                };
                let rels = rev_between.entry(rev_between_coord).or_default();
                rels.push(pos.clone());

                insert_edge(&mut edges, pos, first);
                insert_edge(&mut edges, pos, second);

                // empty
                insert_edge(&mut edges, first, first);
                insert_edge(&mut edges, second, second);
            }
        };
    }

    let mut equal: HashMap<String, HashSet<String>> = HashMap::new();

    for b in rev_between.values().filter(|v| v.len() > 1) {
        for b1 in b.iter() {
            for b2 in b.iter() {
                if b1 != b2 {
                    let entry = equal.entry(b1.to_string()).or_default();
                    entry.insert(b2.to_string());
                    let e2 = edges.entry(b1.to_string()).or_default();
                    e2.insert(b2.to_string());
                }
            }
        }
    }

    // dbg!(equal);

    let mut top = topological_sort(&edges);

    top.reverse();

    dbg!(top.len(), edges.len());

    // panic!("");

    let mut queue: Vec<&str> = top.iter().map(|f| f.as_str()).collect(); // vec![start];
    let mut added_to_queue = HashSet::new();

    let mut prev = None;
    let mut checked = 0;

    while !queue.is_empty() {
        let peek = queue.last().copied().unwrap();

        if prev == Some(peek) {
            checked += 1;
        } else {
            checked = 0;
            prev = Some(peek);
        }

        if checked > 10 {
            // queue.shuffle(&mut rand::rng());
            
            queue.pop();
            // dbg!()
            panic!("WHAT");
            println!("Shuffle useless node hack!");
            checked = 0;
            continue;
        }

        println!("Checking {peek} {queue:?}");
        if coordinates.contains_key(peek) {
            println!("Coord already found for {peek}");
            queue.pop();
            continue;
        }

        if let Some(equals) = equal.get(peek) {
            println!("Found equal {peek}: {equals:?}");
            for e in equals {
                if let Some(v) = coordinates.get(e) {
                    coordinates.insert(peek.to_string(), *v);
                }
                try_queue(&mut queue, &mut added_to_queue, e);
            }
        }

        let instr_list = instr_map.get(peek);
        if let Some(instr_list) = instr_list {
            for instr in instr_list {
                match instr {
                    Instruction::Exact { pos, x, y } => panic!("should be in coord"),
                    Instruction::Rel {
                        to,
                        from,
                        rel_x,
                        rel_y,
                    } => {
                        if let Some(&from) = coordinates.get(from) {
                            let v = (from.0 + rel_x, from.1 + rel_y);
                            println!("New rel found for {peek}: {v:?}");
                            coordinates.insert(peek.to_string(), v);
                        } else {
                            try_queue(&mut queue, &mut added_to_queue, from);
                        }
                    }
                    Instruction::Between { pos, first, second } => {
                        let c_first = coordinates.get(first);
                        let c_second = coordinates.get(second);
                        if let Some(first) = c_first
                            && let Some(second) = c_second
                        {
                            let min_x = first.0.min(second.0);
                            let max_x = first.0.max(second.0);
                            let min_y = first.1.min(second.1);
                            let max_y = first.1.max(second.1);
                            let x = min_x + ((max_x - min_x) / 2);
                            let y = min_y + ((max_y - min_y) / 2);
                            println!("New between found for {peek}: {x},{y}");
                            coordinates.insert(peek.to_string(), (x, y));
                        } else {
                            if c_first.is_none() {
                                try_queue(&mut queue, &mut added_to_queue, first);
                            }
                            if c_second.is_none() {
                                try_queue(&mut queue, &mut added_to_queue, second);
                            }
                        }
                    }
                }
            }
            // continue;
        }

        let rev_instr_list = rev_instr_map.get(peek);
        if let Some(rev_instr_list) = rev_instr_list {
            for rev_instr in rev_instr_list {
                match rev_instr {
                    Instruction::Exact { pos, x, y } => panic!("should be in coord"),
                    Instruction::Rel {
                        to,
                        from,
                        rel_x,
                        rel_y,
                    } => {
                        assert_eq!(peek, from);
                        if let Some(&to) = coordinates.get(to) {
                            let v = (to.0 - rel_x, to.1 - rel_y);
                            println!("New rel found for {peek}: {v:?}");
                            coordinates.insert(peek.to_string(), v);
                        } else {
                            try_queue(&mut queue, &mut added_to_queue, to);
                        }
                    }
                    Instruction::Between { pos, first, second } => {
                        if first == peek {
                            let c_pos = coordinates.get(pos);
                            let c_second = coordinates.get(second);
                            if let Some(pos) = c_pos
                                && let Some(second_pos) = c_second
                            {
                                // let min_x = first.0.min(second.0);
                                // let max_x = first.0.max(second.0);
                                // let min_y = first.1.min(second.1);
                                // let max_y = first.1.max(second.1);
                                // let pos_x = min_x + ((max_x - min_x) / 2);
                                // let pos_y = min_y + ((max_y - min_y) / 2);

                                let x = 0;
                                let y = 0;

                                println!("New between found for {peek}: {x},{y}");
                                coordinates.insert(peek.to_string(), (x, y));
                            } else {
                                if c_pos.is_none() {
                                    try_queue(&mut queue, &mut added_to_queue, pos);
                                }
                                if c_second.is_none() {
                                    try_queue(&mut queue, &mut added_to_queue, second);
                                }
                            }
                        } else if second == peek {
                            let c_pos = coordinates.get(pos);
                            let c_first = coordinates.get(first);
                            if let Some(pos) = c_pos
                                && let Some(first_pos) = c_first
                            {
                                // let min_x = first.0.min(second.0);
                                // let max_x = first.0.max(second.0);
                                // let min_y = first.1.min(second.1);
                                // let max_y = first.1.max(second.1);
                                // let pos_x = min_x + ((max_x - min_x) / 2);
                                // let pos_y = min_y + ((max_y - min_y) / 2);

                                let x = 0;
                                let y = 0;

                                println!("New between found for {peek}: {x},{y}");
                                coordinates.insert(peek.to_string(), (x, y));
                            } else {
                                if c_pos.is_none() {
                                    try_queue(&mut queue, &mut added_to_queue, pos);
                                }
                                if c_first.is_none() {
                                    try_queue(&mut queue, &mut added_to_queue, first);
                                }
                            }
                        } else {
                            panic!("Between wrong!");
                        }
                    }
                }
                // continue;
            }
        }
    }

    let c = coordinates.get(start).unwrap();

    format!("{},{}", c.0, c.1).to_string()
}

fn try_queue<'a>(queue: &mut Vec<&'a str>, added_to_queue: &mut HashSet<&'a str>, from: &'a str) {
    // if !added_to_queue.contains(from) {
    //     queue.push(from);
    //     added_to_queue.insert(from);
    // }
}

fn topological_sort<'a>(
    reversed_count_map: &'a HashMap<String, HashSet<String>>,
    // source: &'a str,
) -> Vec<String> {
    // Kahn’s algorithm
    let mut fre: HashMap<String, usize> = HashMap::default();

    for (key, value) in reversed_count_map.iter() {
        fre.entry(key.clone()).or_default();
        for v in value {
            let entry = fre.entry(v.clone()).or_default();
            *entry += 1;
        }
    }

    let mut queue = VecDeque::new();

    for (node, _) in fre.iter().filter(|(_, n)| **n == 0) {
        queue.push_back(node.clone());
    }

    // queue.push_back(source);

    dbg!(&fre, &queue);

    let mut nodes = Vec::new();
    while let Some(node) = queue.pop_front() {
        if (nodes.contains(&node)) {
            dbg!(node);
            panic!("DUPE!");
        }
        nodes.push(node.clone());
        let parts = reversed_count_map.get(&node);
        // dbg!(&parts);
        if parts.is_none() || parts.unwrap().is_empty() {
            continue;
        }
        for p in parts.unwrap() {
            let edges = fre.get_mut(p).unwrap();
            *edges -= 1;
            dbg!(p, &edges);
            if *edges == 0 {
                queue.push_back(p.clone());
            }
        }
    }

    // dbg!(&fre.len(), nodes.len(), reversed_count_map.len());

    // panic!("what");

    nodes
}

#[cfg(test)]
mod tests {
    use std::fs;

    use super::*;

    #[test]
    fn test_part1() {
        assert_eq!(part1(fs::read_to_string("./input/7/real.txt").unwrap()), "");
    }

    #[test]
    fn test_part2() {
        assert_eq!(part2(fs::read_to_string("./input/7/real.txt").unwrap()), "");
    }
}
