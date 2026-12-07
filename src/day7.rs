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
    let instructions = parse(contents);

    let instructions = deduplicate(instructions.clone());
    // let instructions3 = deduplicate(instructions2.clone());

    // dbg!(instructions.len(), instructions2.len(), instructions3.len());

    // panic!("sdfsdf");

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

                insert_edge(&mut edges, pos, first);
                insert_edge(&mut edges, pos, second);

                // empty
                insert_edge(&mut edges, first, first);
                insert_edge(&mut edges, second, second);
            }
        };
    }

    let mut equal: HashMap<String, HashSet<String>> = HashMap::new();

    // for b in rev_between.values().filter(|v| v.len() > 1) {
    //     for b1 in b.iter() {
    //         for b2 in b.iter() {
    //             if b1 != b2 {
    //                 let entry = equal.entry(b1.to_string()).or_default();
    //                 entry.insert(b2.to_string());
    //             }
    //         }
    //     }

    //     let b_first = b.iter().next().unwrap();
    //     for b1 in b.iter().skip(1) {
    //         edges.remove(b1);
    //         for (v, edges) in edges.iter_mut() {
    //             if edges.remove(b1) {
    //                 edges.insert(b_first.clone());
    //             }
    //         }
    //     }
    // }

    // dbg!(rev_between.len(), equal.len());

    // dbg!(equal);
    // panic!("sdf");

    // let mut top = topological_sort(&edges);

    // dbg!(top.len(), edges.len());

    // panic!("");

    // let mut queue: Vec<&str> = top.iter().map(|f| f.as_str()).collect(); // vec![start];
    let mut queue = vec![start.to_string()];
    let mut added_to_queue = HashSet::from([start]);

    let mut prev: Option<String> = None;
    let mut checked = 0;

    // let mut visited = HashSet::new();

    let mut queue_edges = HashMap::new();

    while !queue.is_empty() {
        let peek = queue.last().unwrap().to_string();
        // let peek = peek_val.as_str();
        // if ["CP", "QM"].contains(&peek.as_str()) {
        //     queue.pop();
        //     continue;
        // }

        // dbg!(&queue_edges);

        if prev.as_ref() == Some(&peek) {
            checked += 1;
        } else {
            checked = 0;
            prev = Some(peek.clone());
        }

        if checked > 2 {
            // queue.shuffle(&mut rand::rng());

            queue.pop();
            // dbg!()
            // if peek == start {
            // if !["RQSVPR", "CP"].contains(&peek.as_str()) {
            //     panic!("WHAT");
            // }
            // }

            println!("Shuffle useless node hack! {peek}");
            checked = 0;
            continue;
        }

        // println!("Checking {peek} {queue:?}");
        if coordinates.contains_key(&peek) {
            println!("Coord already found for {peek}");
            queue.pop();
            continue;
        }

        // if let Some(equals) = equal.get(peek) {
        //     println!("Found equal {peek}: {equals:?}");
        //     for e in equals {
        //         if let Some(v) = coordinates.get(e) {
        //             coordinates.insert(peek.to_string(), *v);
        //         }
        //         try_queue(&mut queue, &mut added_to_queue, e);
        //     }
        // }

        let instr_list = instr_map.get(&peek);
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
                            try_queue(
                                &mut queue,
                                &mut added_to_queue,
                                &mut queue_edges,
                                to,
                                from,
                                "instr rel",
                            );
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
                                dbg!(instr);
                                try_queue(
                                    &mut queue,
                                    &mut added_to_queue,
                                    &mut queue_edges,
                                    pos,
                                    first,
                                    "between missing first",
                                );
                            }
                            if c_second.is_none() {
                                try_queue(
                                    &mut queue,
                                    &mut added_to_queue,
                                    &mut queue_edges,
                                    pos,
                                    second,
                                    "between missing second",
                                );
                            }
                        }
                    }
                }
            }
            // continue;
        }

        let rev_instr_list = rev_instr_map.get(&peek);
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
                        assert_eq!(&peek, from);
                        if let Some(&to) = coordinates.get(to) {
                            let v = (to.0 - rel_x, to.1 - rel_y);
                            println!("New rel found for {peek}: {v:?}");
                            coordinates.insert(peek.to_string(), v);
                        } else {
                            try_queue(
                                &mut queue,
                                &mut added_to_queue,
                                &mut queue_edges,
                                from,
                                to,
                                "rev rel",
                            );
                        }
                    }
                    Instruction::Between { pos, first, second } => {
                        if first == &peek {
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
                                    try_queue(
                                        &mut queue,
                                        &mut added_to_queue,
                                        &mut queue_edges,
                                        first,
                                        pos,
                                        "rev peek=first between missing pos",
                                    );
                                }
                                if c_second.is_none() {
                                    try_queue(
                                        &mut queue,
                                        &mut added_to_queue,
                                        &mut queue_edges,
                                        first,
                                        second,
                                        "rev peek=first between missing second",
                                    );
                                }
                            }
                        } else if second == &peek {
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
                                    try_queue(
                                        &mut queue,
                                        &mut added_to_queue,
                                        &mut queue_edges,
                                        second,
                                        pos,
                                        "rev peek=second between missing pos",
                                    );
                                }
                                if c_first.is_none() {
                                    try_queue(
                                        &mut queue,
                                        &mut added_to_queue,
                                        &mut queue_edges,
                                        second,
                                        first,
                                        "rev peek=second between missing first",
                                    );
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

fn deduplicate(instructions: Vec<Instruction>) -> Vec<Instruction> {
    let mut new_instructions: Vec<Instruction> = Vec::new();
    // from -> to
    let mut dupe_map: HashMap<String, String> = HashMap::new();
    for instr1 in &instructions {
        let mut dupe = 0;
        for instr2 in &new_instructions {
            match (instr1, instr2) {
                (
                    Instruction::Exact {
                        pos: pos1,
                        x: x1,
                        y: y1,
                    },
                    Instruction::Exact {
                        pos: pos2,
                        x: x2,
                        y: y2,
                    },
                ) => {
                    if (x1 == x2 && y1 == y2) {
                        // pos1 == pos2
                        dupe_map.insert(pos1.clone(), pos2.clone());
                        dupe += 1;
                    }
                }
                (
                    Instruction::Rel {
                        to: to1,
                        from: from1,
                        rel_x: rel_x1,
                        rel_y: rel_y1,
                    },
                    Instruction::Rel {
                        to: to2,
                        from: from2,
                        rel_x: rel_x2,
                        rel_y: rel_y2,
                    },
                ) => {
                    if rel_x1 == rel_x2 && rel_y1 == rel_y2 {
                        if from1 == from2 {
                            // to1 == to2
                            dupe_map.insert(to1.clone(), to2.clone());
                            dupe += 1;
                        }
                        if to1 == to2 {
                            // from1 == from2
                            dupe_map.insert(from1.clone(), from2.clone());
                            dupe += 1;
                        }
                    }
                }
                (
                    Instruction::Between {
                        pos: pos1,
                        first: first1,
                        second: second1,
                    },
                    Instruction::Between {
                        pos: pos2,
                        first: first2,
                        second: second2,
                    },
                ) => {
                    if first1 == first2 && second1 == second2 {
                        // pos1 == pos2
                        dupe_map.insert(pos1.clone(), pos2.clone());
                        dupe += 1;
                    }
                    if pos1 == pos2 && first1 == first2 {
                        // second1 == second2
                        dupe_map.insert(second1.clone(), second2.clone());
                        dupe += 1;
                    }
                    if pos1 == pos2 && second1 == second2 {
                        // first1 == first2
                        dupe_map.insert(first1.clone(), first2.clone());
                        dupe += 1;
                    }
                }
                _ => {}
            }
        }
        if dupe == 0 {
            new_instructions.push(instr1.clone());
        } else if dupe > 1 {
            dbg!(instr1, dupe);
            panic!("multi dupe!!");
        }
    }

    dbg!(&dupe_map, instructions.len(), new_instructions.len());

    dupe_map.remove("X");

    for new_instr in &mut new_instructions {
        // println!("{:?}", new_instr);
        match new_instr {
            Instruction::Exact { pos, x, y } => {
                if let Some(new) = dupe_map.get(pos) {
                    println!("new exact {}->{}", pos, new);
                    *pos = new.clone();
                }
            }
            Instruction::Rel {
                to,
                from,
                rel_x,
                rel_y,
            } => {
                if let Some(new) = dupe_map.get(to) {
                    println!("new rel to {}->{}", to, new);
                    *to = new.clone();
                }
                if let Some(new) = dupe_map.get(from) {
                    println!("new rel from {}->{}", from, new);
                    *from = new.clone();
                }
            }
            Instruction::Between { pos, first, second } => {
                if let Some(new) = dupe_map.get(pos) {
                    println!("new between pos {}->{}", pos, new);
                    *pos = new.clone();
                }
                if let Some(new) = dupe_map.get(first) {
                    println!("new between first {}->{}", first, new);
                    *first = new.clone();
                }
                if let Some(new) = dupe_map.get(second) {
                    println!("new between second {}->{}", second, new);
                    *second = new.clone();
                }
            }
        }
    }

    new_instructions
}

fn parse(contents: String) -> Vec<Instruction> {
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
    instructions
}

fn try_queue<'a>(
    queue: &mut Vec<String>,
    added_to_queue: &mut HashSet<&'a str>,
    queue_edges: &mut HashMap<String, HashSet<String>>,
    before: &'a str,
    new: &'a str,
    reason: &'static str,
) {
    println!("Adding edge from {} to {}: {}", new, before, reason);
    let edges = queue_edges.entry(new.to_string()).or_default();
    edges.insert(before.to_string());

    let mut new_queue = topological_sort(queue_edges);
    new_queue.retain(|q| queue.contains(q));
    new_queue.reverse();
    // assert_eq!(queue.len(), new_queue.len());
    println!("New queue {:?}->{:?}", queue, new_queue);
    *queue = new_queue;


    if !added_to_queue.contains(new) {
        // let pos = queue.iter().position(|v| *v == new);
        // if let Some(pos) = pos {
        //     let pos_before = queue.iter().position(|v| *v == before).unwrap();
        //     if pos < pos_before {
        //         dbg!(pos, pos_before, before, new);
        //         queue.remove(pos);
        //     }
        // }
        queue.push(new.to_string());
        added_to_queue.insert(new);
    }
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

    // dbg!(&fre, &queue);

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
            // dbg!(p, &edges);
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
