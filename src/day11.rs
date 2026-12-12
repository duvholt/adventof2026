use core::num;
use gxhash::{HashSet, HashSetExt};
use itertools::Itertools;
use std::cmp::Ordering;

use regex::Regex;

#[derive(Debug, Clone)]
enum Instruction {
    Add(i64),
    AddAndSubstractAcc(i64),
    AddIf(i64, Ordering, i64),
    AddAndSubstractAccIf(i64, Ordering, i64),
}

pub fn part1(contents: String) -> String {
    let instructions = parse(contents.clone());

    let mut acc = 2026;

    let hardcoded = [
        412, 415, 416, 421, 422, 423, 424, 429, 430, 433, 438, 441, 442, 447, 448, 449, 450, 455,
        456, 459, 460, 463, 464, 469, 470, 471, 472, 477, 478, 481, 486, 489, 490, 495, 496, 497,
        498, 503, 504, 507,
    ];
    let mut accs = Vec::from(hardcoded);
    for (i, instr) in instructions.into_iter().enumerate() {
        println!("Running Instruction {}", contents.lines().nth(i).unwrap());
        for acc in accs.iter_mut() {
            let old = *acc;
            run_instruction(acc, &instr);
            if old != *acc {
                println!("Changed {}=>{}", old, acc);
            }
        }
        println!("{:?}", accs);
    }

    // for mut acc in hardcoded {
    //     let old_acc = acc;
    //     forward(&instructions, &mut acc);
    //     // dbg!(old_acc, acc);
    // }

    acc.to_string()
}

fn forward(instructions: &Vec<Instruction>, acc: &mut i64) {
    for instr in instructions {
        run_instruction(acc, instr);
    }
}

fn run_instruction(acc: &mut i64, instr: &Instruction) {
    match instr {
        Instruction::Add(n) => {
            *acc += n;
        }
        Instruction::AddAndSubstractAcc(n) => {
            *acc = n - *acc;
        }
        Instruction::AddIf(n1, ordering, o1) => {
            // wrong now
            if (*acc).cmp(o1) == *ordering {
                *acc += n1;
            }
        }
        Instruction::AddAndSubstractAccIf(n1, ordering, o1) => {
            // wrong now
            if (*acc).cmp(o1) == *ordering {
                *acc = n1 - *acc;
            }
        }
    }
}

pub fn part2(contents: String) -> String {
    let mut instructions = parse(contents);

    // let mut prev: HashSet<_> = (-10000..10000).collect();
    // let mut overlapping = Vec::new();
    // for instr in instructions {
    //     println!("Instructions length: {}", prev.len());
    //     let mut next = HashSet::new();
    //     for n in prev.clone() {
    //         let mut new_n = n;
    //         run_instruction(&mut new_n, &instr);
    //         next.insert(new_n);
    //     }
    //     let diff: Vec<_> = prev.clone().difference(&next).cloned().collect();
    //     dbg!(&diff);
    //     overlapping.push(diff);
    //     prev = next;
    //     break;
    // }
    // let mut next = HashSet::new();
    // for &i in &prev {
    //     // acc = acc + 48 if acc < 460
    //     if i < 460 {
    //         next.insert(i + 48);
    //     } else {
    //         next.insert(i);
    //     }
    // }

    // dbg!(prev.difference(&next).collect::<Vec<_>>());
    // dbg!(prev.len(), next.len());

    instructions.reverse();

    let mut accs = Vec::new();
    accs.push(2026);

    let total_length = instructions.len();
    for (i, instr) in instructions.into_iter().enumerate() {
        // println!("Length {}/{}={}", i + 1, total_length, accs.len());
        // dbg!(&accs);
        let mut new_accs = Vec::with_capacity(accs.len());
        println!("[{}] Accs {:?}", i, accs);
        println!("[{}] Instruction {:?}", i, instr);
        for acc in accs {
            match instr {
                Instruction::Add(n) => {
                    new_accs.push(acc - n);
                }
                Instruction::AddAndSubstractAcc(n) => {
                    let new_acc = n - acc;
                    new_accs.push(new_acc);
                }
                Instruction::AddIf(n, ordering, o) => {
                    if acc.cmp(&o) != ordering {
                        new_accs.push(acc);
                    } else {
                        println!("Add: Out of range not if! {}", acc);
                    }
                    let if_acc = acc - n;
                    if if_acc.cmp(&o) == ordering {
                        new_accs.push(if_acc);
                    } else {
                        println!("Add: Out of range if! {} {}", acc, if_acc);
                    }
                }
                Instruction::AddAndSubstractAccIf(n, ordering, o) => {
                    // dbg!(acc, o, acc.cmp(&o), ordering);
                    if acc.cmp(&o) != ordering {
                        new_accs.push(acc);
                    } else {
                        println!("AddAnd: Out of range not if! {}", acc);
                    }

                    // todo: check o
                    let if_acc = n - acc;
                    // dbg!(if_acc, if_acc.cmp(&o));
                    if if_acc.cmp(&o) == ordering {
                        new_accs.push(if_acc);
                    } else {
                        println!("AddAnd: Out of range if! {} {}", acc, if_acc);
                    }
                }
            }
        }
        accs = new_accs;
    }

    accs.sort();
    dbg!(&accs);

    accs.len().to_string()
}

fn parse(contents: String) -> Vec<Instruction> {
    let re_acc =
        Regex::new(r"acc = (acc|\-?\d+) (\+|\-) (acc|\-?\d+)( if acc (<|>) (\-?\d+))?").unwrap();

    let mut instructions = Vec::new();

    for line in contents.lines() {
        let groups = re_acc.captures(line).unwrap();
        let acc_or_number1 = groups.get(1).unwrap().as_str();
        let add_symbol = groups.get(2).unwrap().as_str();
        let acc_or_number2 = groups.get(3).unwrap().as_str();
        let than_symbol = groups.get(5).map(|t| match t.as_str() {
            ">" => Ordering::Greater,
            "<" => Ordering::Less,
            _ => unreachable!(),
        });
        let than_number = groups.get(6).map(|t| t.as_str().parse::<i64>().unwrap());

        let instr = if add_symbol == "-" {
            let number = acc_or_number1.parse().unwrap();
            if let Some(ordering) = than_symbol {
                Instruction::AddAndSubstractAccIf(number, ordering, than_number.unwrap())
            } else {
                Instruction::AddAndSubstractAcc(number)
            }
        } else if add_symbol == "+" {
            let number = acc_or_number2.parse().unwrap();
            if let Some(ordering) = than_symbol {
                Instruction::AddIf(number, ordering, than_number.unwrap())
            } else {
                Instruction::Add(number)
            }
        } else {
            panic!()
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
        assert_eq!(
            part1(fs::read_to_string("./input/11/real.txt").unwrap()),
            ""
        );
    }

    #[test]
    fn test_part2() {
        assert_eq!(
            part2(fs::read_to_string("./input/11/real.txt").unwrap()),
            ""
        );
    }
}
