use regex::Regex;
use std::{cmp::Ordering, collections::HashSet};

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

    // let mut accs: Vec<_> = (0..100_000_000_i64).collect();
    let mut accs = [300, 411, 412, 413, 415, 416, 462, 463, 1000];
    let mut accs = [413];
    // let mut accs = hardcoded;
    for (i, instr) in instructions.into_iter().enumerate() {
        println!(
            "Running Instruction {}: {}",
            i,
            contents.lines().nth(i).unwrap()
        );
        for (acc_i, acc) in accs.iter_mut().enumerate() {
            let old = *acc;
            run_instruction(acc, &instr);
            if old != *acc {
                println!("[{}] Changed {}=>{}", acc_i, old, acc);
            } else {
                println!("[{}] Unchanged ={}", acc_i, old);
            }
        }
        // println!("{:?}", accs);
    }

    let accs: Vec<_> = accs
        .into_iter()
        .enumerate()
        .filter_map(|(i, acc)| if acc == 2026 { Some(i) } else { None })
        .collect();

    dbg!(&accs);

    accs.len().to_string()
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

#[derive(Debug, Clone)]
enum Constraint {
    GreaterThan(i64),
    LessThan(i64),
}

impl Constraint {
    fn modify_inner<F>(&mut self, mut f: F)
    where
        F: FnMut(&mut i64),
    {
        match self {
            Constraint::GreaterThan(o) => f(o),
            Constraint::LessThan(o) => f(o),
        }
    }

    fn opposite(&self) -> Self {
        match self {
            Constraint::GreaterThan(o) => Constraint::LessThan(o + 1),
            Constraint::LessThan(o) => Constraint::GreaterThan(o - 1),
        }
    }
}

#[derive(Debug, Clone)]
struct RangeConstraints {
    greater_than: i64,
    less_than: i64,
}

impl RangeConstraints {
    fn add_constraint(&mut self, constraint: Constraint) -> bool {
        // >RangeConstraints { greater_than: Some(1031), less_than: Some(1032) }: GreaterThan(1055)
        let gt = self.greater_than;
        let lt = self.less_than;
        match constraint {
            Constraint::GreaterThan(o) => {
                // println!("Checking gt={} lt={}, o={}", gt, lt, o);
                if o > gt && o > lt {
                    //   println!("Very outside range! gt={}, gt2={}, lt={}", gt, o, lt);
                      return false;
                }
                // check if outside
                if o >= gt {
                    if o <= lt {
                        // println!("Reducing greater than range  gt={}->{}, lt={}", gt, o, lt);
                        self.greater_than = o;
                    } else {
                        // println!("Outside range! gt={}, gt2={}, lt={}", gt, o, lt);
                        return false;
                    }
                } else {

                }
            }
            Constraint::LessThan(o) => {
                // println!("Checking gt={} lt={}, o={}", gt, lt, o);
                if o <= lt {
                    if o <= gt {
                        // println!("Reducing less than range gt={}, lt={}->{}", gt, lt, o);
                        self.less_than = o;
                    } else {
                        // println!("Outside range! lt={}, gt={}, lt2={}", lt, gt, o);
                        return false;
                    }
                }
            }
        }
        true
    }
    fn modify_inner<F>(&mut self, mut f: F)
    where
        F: FnMut(&mut i64),
    {
        f(&mut self.greater_than);
        f(&mut self.less_than);
    }

    fn opposite(&mut self) {
        let lt = self.less_than;
        let gt = self.greater_than;
        self.greater_than = lt;
        self.less_than = gt;
    }

    fn valid(&self) -> bool {
        self.greater_than <= self.less_than
        // match (self.greater_than, self.less_than) {
        //     (None, None) => true,
        //     (None, Some(_)) => true,
        //     (Some(_), None) => true,
        //     (Some(gt), Some(lt)) => gt <= lt,
        // }
    }

    // fn merge(&mut self, new_acc: &RangeConstraints) -> bool {
    //     merged
    //     if let Some(gt1) = self.greater_than && let Some(gt2) = new_acc.greater_than {
    //         if let Some(lt1) = self.less_than && let Some(lt2) = new_acc.less_than {
    //             if gt1 >= gt2 && lt1 <= lt2 {
    //                 return true;
    //             }
    //         }
    //     }
    //     false
    // }

    // fn prune(&mut self) -> bool {
    //     for constraint in &self.constraints {
    //         println!("[{}..{}] Checking {:?}", self.start, self.end, constraint);
    //         match constraint {
    //             Constraint::GreaterThan(o) => {
    //                 if *o > self.end {
    //                     println!("Invalid >{}!", o);
    //                     return false;
    //                 }
    //                 if *o > self.start {
    //                     println!("Cutting >{}! {}=>{}", o, self.start, o + 1);
    //                     self.start = o + 1;
    //                 }
    //             }
    //             Constraint::LessThan(o) => {
    //                 if *o < self.start {
    //                     println!("Invalid >{}!", o);
    //                     return false;
    //                 }
    //                 if *o < self.end {
    //                     println!("Cutting >{}! {}=>{}", o, self.end, o - 1);
    //                     self.end = o - 1;
    //                 }
    //             }
    //         }
    //     }
    //     true
    // }
}

pub fn part2(contents: String) -> String {
    let mut instructions = parse(contents);

    instructions.reverse();

    let mut accs = vec![RangeConstraints {
        greater_than: 2026,
        less_than: 2026,
        // greater_than: None,
        // less_than: None,
        // constraints: vec![Constraint::GreaterThan(2000), Constraint::LessThan(3000)],
    }];

    let total_length = instructions.len();
    for (i, instr) in instructions.into_iter().enumerate() {
        // println!("Length {}/{}={}", i + 1, total_length, accs.len());
        // dbg!(&accs);
        let mut new_accs = Vec::with_capacity(accs.len());

        println!("Running {:?}", instr);
        for acc in accs {
            let old = acc.clone();
            match instr {
                Instruction::Add(n) => {
                    let op = |x| x - n;
                    let mut new_acc = acc;
                    new_acc.modify_inner(|o| *o = op(*o));
                    // println!("Add: {:?}->{:?}", old, new_acc);
                    compare_acc(&instr, &old, &new_acc);
                    new_accs.push(new_acc);
                }
                Instruction::AddAndSubstractAcc(n) => {
                    let op = |x| n - x;
                    let mut new_acc = acc;
                    new_acc.modify_inner(|o| *o = op(*o));
                    new_acc.opposite();
                    // println!("Subtract: {:?}->{:?}", old, new_acc);
                    compare_acc(&instr, &old, &new_acc);
                    new_accs.push(new_acc);
                }
                Instruction::AddIf(n, ordering, o) => {
                    let op = |x| x - n;
                    let constraint = match ordering {
                        Ordering::Less => Constraint::LessThan(o),
                        Ordering::Greater => Constraint::GreaterThan(o),
                        Ordering::Equal => unreachable!(),
                    };
                    // with operation
                    {
                        let mut new_acc = acc.clone();
                        new_acc.modify_inner(|o| *o = op(*o));
                        if new_acc.add_constraint(constraint.clone()) {
                            // println!("Add if true: {:?}->{:?}", old, new_acc);
                            compare_acc(&instr, &old, &new_acc);
                            new_accs.push(new_acc);
                        } else {
                            // println!("Add if true: outside range, {:?}->{:?}", old, new_acc);
                        }
                    }
                    // opposite constraint
                    {
                        let mut new_acc = acc.clone();
                        if new_acc.add_constraint(constraint.opposite()) {
                            // println!("Add if false: {:?}->{:?}", old, new_acc);
                            compare_acc(&instr, &old, &new_acc);
                            new_accs.push(new_acc);
                        }
                    }
                }
                Instruction::AddAndSubstractAccIf(n, ordering, o) => {
                    let op = |x| n - x;
                    let constraint = match ordering {
                        Ordering::Less => Constraint::LessThan(o),
                        Ordering::Greater => Constraint::GreaterThan(o),
                        Ordering::Equal => unreachable!(),
                    };
                    // with operation
                    {
                        let mut new_acc = acc.clone();
                        new_acc.modify_inner(|o| *o = op(*o));
                        // println!("Subtract if true before opposite: {:?}->{:?}", new_acc);
                        new_acc.opposite();
                        // println!("Subtract if true before new constraint: {:?}->{:?}", new_acc);
                        if new_acc.add_constraint(constraint.clone()) {
                            // println!("Subtract if true: {:?}->{:?}", old, new_acc);
                            compare_acc(&instr, &old, &new_acc);
                            new_accs.push(new_acc);
                        }
                    }
                    // opposite constraint
                    {
                        let mut new_acc = acc.clone();
                        if new_acc.add_constraint(constraint.opposite()) {
                            // println!(
                            //     "Subtract if false: {:?}->{:?}: {:?}",
                            //     old, new_acc, constraint
                            // );
                            // Subtract if false: { greater_than: Some(1031), less_than: Some(1032) }->{ greater_than: Some(1031), less_than: Some(1032) }
                            compare_acc(&instr, &old, &new_acc);
                            new_accs.push(new_acc);
                        }
                    }
                }
            }
        }
        // dbg!(&new_accs);
        new_accs.retain_mut(|range_constraint| {
            let valid = range_constraint.valid();
            if !valid {
                // println!("Removing invalid constraint {:?}", range_constraint);
            }
            valid
        });
        new_accs.sort_by_key(|range| range.greater_than);
        let mut merged: Vec<RangeConstraints> = Vec::new();
        for range in new_accs {
            let start = range.greater_than;
            let end = range.less_than;
            if merged.is_empty() || merged[merged.len() - 1].less_than + 1 < start {
                merged.push(range);
            } else {
                let last = merged.len() - 1;
                merged[last].less_than = merged[last].less_than.max(end);
            }
        }

        // dbg!(&merged);

        accs = merged;
    }
    // dbg!(&accs);

    
    // println!("{:?}", accs);
    
    let sum: i64 = accs.into_iter().map(|acc| {
        (acc.less_than + 1 - acc.greater_than)
    }).sum();
    sum.to_string()
}

fn compare_acc(instr: &Instruction, old: &RangeConstraints, new: &RangeConstraints) {
    let old_gt = old.greater_than;
    let old_lt = old.less_than;
    let mut new_gt = new.greater_than;
    let mut new_lt = new.less_than;
    run_instruction(&mut new_gt, instr);
    run_instruction(&mut new_lt, instr);
    // if old_gt != new_gt {
    //     println!("GT not matching {}={}", old_gt, new_gt);
    // }
    // if old_lt != new_lt {
    //     println!("LT not matching {}={}", old_lt, new_lt);
    // }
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
