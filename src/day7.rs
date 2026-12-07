use std::collections::HashMap;

use regex::Regex;

#[derive(Debug, Clone)]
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

    let mut instr_map = HashMap::new();
    let mut rev_instr_map: HashMap<String, Vec<Instruction>> = HashMap::new();
    let mut coordinates = HashMap::new();

    for instr in instructions {
        match &instr {
            Instruction::Exact { pos, x, y } => {
                coordinates.insert(pos.clone(), (*x, *y));
                instr_map.insert(pos.clone(), instr.clone());
            }
            Instruction::Rel {
                to,
                from,
                rel_x,
                rel_y,
            } => {
                instr_map.insert(to.clone(), instr.clone());
                rev_instr_map
                    .entry(from.clone())
                    .or_default()
                    .push(instr.clone());
            }
            Instruction::Between { pos, first, second } => {
                instr_map.insert(pos.clone(), instr.clone());
                rev_instr_map
                    .entry(first.clone())
                    .or_default()
                    .push(instr.clone());
                rev_instr_map
                    .entry(second.clone())
                    .or_default()
                    .push(instr.clone());
            }
        };
    }

    let mut queue = vec![start];

    while !queue.is_empty() {
        let peek = queue.last().unwrap().clone();
        println!("Checking {peek}");
        if coordinates.contains_key(peek) {
            println!("Coord already found for {peek}");
            queue.pop();
            continue;
        }
        let instr = instr_map.get(peek);
        if let Some(instr) = instr {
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
                        queue.push(from);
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
                            queue.push(first);
                        }
                        if c_second.is_none() {
                            queue.push(second);
                        }
                    }
                }
            }
            continue;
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
                            queue.push(to);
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

                                println!("New between found for {second}: {x},{y}");
                                coordinates.insert(second.to_string(), (x, y));
                            } else {
                                if c_pos.is_none() {
                                    queue.push(first);
                                }
                                if c_second.is_none() {
                                    queue.push(second);
                                }
                            }
                        } else if second == peek {
                            // todo
                            let x = 0;
                            let y = 0;

                            println!("New between found for {peek}: {x},{y}");
                            coordinates.insert(first.to_string(), (x, y));
                        } else {
                            panic!("Between wrong!");
                        }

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
                                queue.push(first);
                            }
                            if c_second.is_none() {
                                queue.push(second);
                            }
                        }
                    }
                }
                continue;
            }
        }
    }

    let c = coordinates.get(start).unwrap();

    format!("{},{}", c.0, c.1).to_string()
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
