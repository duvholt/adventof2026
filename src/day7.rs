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

    // let instructions = deduplicate(instructions.clone());
    // let instructions3 = deduplicate(instructions2.clone());

    // dbg!(instructions.len(), instructions2.len(), instructions3.len());

    // panic!("sdfsdf");

    // let mut instr_map: HashMap<String, Vec<Instruction>> = HashMap::new();
    // let mut rev_instr_map: HashMap<String, Vec<Instruction>> = HashMap::new();
    // let mut coordinates = HashMap::new();
    // let mut edges: HashMap<String, HashSet<String>> = HashMap::new();
    // let insert_edge = |edges: &mut HashMap<String, HashSet<String>>, vertice: &str, edge: &str| {
    //     if vertice == edge {
    //         edges.entry(vertice.to_string()).or_default();
    //         return;
    //     }
    //     edges
    //         .entry(vertice.to_string())
    //         .or_default()
    //         .insert(edge.to_string());

    //     // edges
    //     //     .entry(edge.to_string())
    //     //     .or_default()
    //     //     .insert(vertice.to_string());
    // };

    // let mut rev_between: HashMap<(String, String), Vec<String>> = HashMap::new();

    let mut unique = HashSet::new();

    for instr in &instructions {
        match instr {
            Instruction::Exact { pos, x, y } => {
                // coordinates.insert(pos.clone(), (*x, *y));
                // // instr_map.insert(pos.clone(), instr.clone());
                // instr_map
                //     .entry(pos.clone())
                //     .or_default()
                //     .push(instr.clone());

                // // edge to self
                // insert_edge(&mut edges, pos, pos);
                unique.insert(pos);
            }
            Instruction::Rel {
                to,
                from,
                rel_x,
                rel_y,
            } => {
                // instr_map.insert(to.clone(), instr.clone());
                // instr_map.entry(to.clone()).or_default().push(instr.clone());
                // rev_instr_map
                //     .entry(from.clone())
                //     .or_default()
                //     .push(instr.clone());
                // insert_edge(&mut edges, to, from);

                // // empty
                // insert_edge(&mut edges, from, from);

                unique.insert(to);
                unique.insert(from);
            }
            Instruction::Between { pos, first, second } => {
                // instr_map.insert(pos.clone(), instr.clone());
                // instr_map
                //     .entry(pos.clone())
                //     .or_default()
                //     .push(instr.clone());
                // rev_instr_map
                //     .entry(first.clone())
                //     .or_default()
                //     .push(instr.clone());
                // rev_instr_map
                //     .entry(second.clone())
                //     .or_default()
                //     .push(instr.clone());

                // insert_edge(&mut edges, pos, first);
                // insert_edge(&mut edges, pos, second);

                // // empty
                // insert_edge(&mut edges, first, first);
                // insert_edge(&mut edges, second, second);

                unique.insert(pos);
                unique.insert(first);
                unique.insert(second);
            }
        };
    }

    let unique_map: HashMap<String, usize> = unique
        .into_iter()
        .enumerate()
        .map(|(i, item)| (item.to_string(), i))
        .collect();

    dbg!(&unique_map);

    let start_id = *unique_map.get(start).unwrap();

    let (m, n, mut matrix) = augmented_matrix(&instructions, &unique_map);    


    // print_matrix(&matrix);
    
    let matrix_where = reduced_row_echelon(m, n, &mut matrix);
    
    // print_matrix(&matrix);


    let mut ans = vec![0.0; m];

    for i in 0..m {
        if let Some(w) = matrix_where.get(i).unwrap() {
            ans[i] = matrix[*w][m] / matrix[*w][i];
        }
    }
    for i in 0..n {
        let mut sum = 0.0;
        for j in 0..m {
            sum += ans[j] * matrix[i][j];
        }
        if (sum - matrix[i][m]).abs() > EPSILON {
            dbg!(ans);
            panic!("WRONG!");
        }
    }

    dbg!(&ans, &ans[start_id]);

    // ans.assign (m, 0);
    // for (int i=0; i<m; ++i)
    //     if (where[i] != -1)
    //         ans[i] = a[where[i]][m] / a[where[i]][i];
    // for (int i=0; i<n; ++i) {
    //     double sum = 0;
    //     for (int j=0; j<m; ++j)
    //         sum += ans[j] * a[i][j];
    //     if (abs (sum - a[i][m]) > EPS)
    //         return 0;
    // }

    
    
    // dbg!(&matrix_where, &matrix_where[start_id]);
    // for (i, v) in matrix.iter().enumerate() {
    //     if v[start_id] == 1.0 {
    //         dbg!(v);
    //         break;
    //     }

    // }

    // dbg!(&matrix[start_id]);


    panic!("dsfdsf");

    // format!("{},{}", c.0, c.1).to_string()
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

const EPSILON: f64 = 1e-9;

fn reduced_row_echelon(m: usize, n: usize, a: &mut [Vec<f64>]) -> Vec<Option<usize>> {
    // reduced row echelon form form
    // https://cp-algorithms.com/linear_algebra/linear-system-gauss.html
    let mut where_v: Vec<Option<usize>> = vec![None; m];
    let mut row: usize = 0;
    for col in 0..m {
        if row >= n {
            break;
        }
        let mut sel = row;
        for i in row..n {
            if (a[i][col].abs()) > a[sel][col].abs() {
                sel = i;
            }
        }
        if a[sel][col].abs() < EPSILON {
            continue;
        }
        // Row switching
        a.swap(sel, row);

        where_v[col] = Some(row);

        // Row multiplication / reduction
        let c = a[row][col];
        for j in col..=m {
            a[row][j] /= c;
        }

        // Row addition
        for i in 0..n {
            if i != row {
                let c = a[i][col] / a[row][col];
                for j in col..=m {
                    a[i][j] -= a[row][j] * c
                }
            }
        }
        row += 1;
    }
    where_v
}

fn augmented_matrix(instructions: &[Instruction], unique_map: &HashMap<String, usize>) -> (usize, usize, Vec<Vec<f64>>) {
    // linear equations in the form of Ax = b
    // converted to augmented matrix where m+1 is joltage
    let m = unique_map.len(); // machine.buttons.len();
    let n = instructions.len(); // machine.joltage.len();
    let mut a: Vec<Vec<f64>> = vec![vec![0.0; m + 1]; n];
    for (n_i, instr) in instructions.iter().enumerate() {
        match instr {
            Instruction::Exact { pos, x, y } => {
                let m_i = *unique_map.get(pos).unwrap();
                a[n_i][m_i] = 1.0;
                a[n_i][m] = *x as f64;
                // a[n_i][m + 1] = *y as f64;
                // a[n_i][m] = *y as f64;
            },
            Instruction::Rel { to, from, rel_x, rel_y } => {
                let m_i_to = *unique_map.get(to).unwrap();
                let m_i_from = *unique_map.get(from).unwrap();


                a[n_i][m_i_to] = 1.0;
                a[n_i][m_i_from] = -1.0;
                a[n_i][m] = *rel_x as f64;
                // a[n_i][m + 1] = *rel_y as f64;
                // a[n_i][m] = *rel_y as f64;
            },
            Instruction::Between { pos, first, second } => {
                let m_i_pos = *unique_map.get(pos).unwrap();
                let m_i_first = *unique_map.get(first).unwrap();
                let m_i_second = *unique_map.get(second).unwrap();

                a[n_i][m_i_pos] = 1.0;
                a[n_i][m_i_first] = -0.5;
                a[n_i][m_i_second] = -0.5;
                a[n_i][m] = 0.0;
                // a[n_i][m + 1] = 0.0;
            },
        }
    }
    (m, n, a)
}

#[allow(unused)]
fn print_matrix(a: &Vec<Vec<f64>>) {
    for row in a.iter() {
        println!("{:?}", row);
    }
    println!();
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
