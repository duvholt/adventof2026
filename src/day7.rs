use std::collections::{HashMap, HashSet};
use std::hash::Hash;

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

    // map each position into a unique int
    let mut unique = HashSet::new();
    for instr in &instructions {
        match instr {
            Instruction::Exact { pos, x: _, y: _ } => {
                unique.insert(pos);
            }
            Instruction::Rel {
                to,
                from,
                rel_x: _,
                rel_y: _,
            } => {
                unique.insert(to);
                unique.insert(from);
            }
            Instruction::Between { pos, first, second } => {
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

    let start_pos_id = *unique_map.get(start).unwrap();

    let (m, n, mut matrix) = augmented_matrix(&instructions, &unique_map);

    reduced_row_echelon(m, n, &mut matrix);

    for row in matrix.iter() {
        if row[start_pos_id] == 1.0 {
            return format!("{},{}", row[m - 1], row[m]);
        }
    }

    panic!("No solution");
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

fn augmented_matrix(
    instructions: &[Instruction],
    unique_map: &HashMap<String, usize>,
) -> (usize, usize, Vec<Vec<f64>>) {
    // linear equations in the form of Ax = b
    // converted to augmented matrix where m is x and m+1 is y
    let m = unique_map.len();
    let n = instructions.len();
    let mut a: Vec<Vec<f64>> = vec![vec![0.0; m + 2]; n];
    for (n_i, instr) in instructions.iter().enumerate() {
        match instr {
            Instruction::Exact { pos, x, y } => {
                let m_i = *unique_map.get(pos).unwrap();
                a[n_i][m_i] = 1.0;
                a[n_i][m] = *x as f64;
                a[n_i][m + 1] = *y as f64;
            }
            Instruction::Rel {
                to,
                from,
                rel_x,
                rel_y,
            } => {
                let m_i_to = *unique_map.get(to).unwrap();
                let m_i_from = *unique_map.get(from).unwrap();

                a[n_i][m_i_to] = 1.0;
                a[n_i][m_i_from] = -1.0;
                a[n_i][m] = *rel_x as f64;
                a[n_i][m + 1] = *rel_y as f64;
            }
            Instruction::Between { pos, first, second } => {
                let m_i_pos = *unique_map.get(pos).unwrap();
                let m_i_first = *unique_map.get(first).unwrap();
                let m_i_second = *unique_map.get(second).unwrap();

                a[n_i][m_i_pos] = 1.0;
                a[n_i][m_i_first] = -0.5;
                a[n_i][m_i_second] = -0.5;
                a[n_i][m] = 0.0;
                a[n_i][m + 1] = 0.0;
            }
        }
    }
    (m + 1, n, a)
}

#[allow(unused)]
fn print_matrix(a: &[Vec<f64>]) {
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
            panic!("Unable to match instruction");
        };
        instructions.push(instr);
    }
    instructions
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
        assert_eq!(
            part2(fs::read_to_string("./input/7/real.txt").unwrap()),
            "18939,17049"
        );
    }
}
