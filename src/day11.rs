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
    for (i, instr) in instructions.into_iter().enumerate() {
        run_instruction(&mut acc, &instr);
    }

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
            if (*acc).cmp(o1) == *ordering {
                *acc += n1;
            }
        }
        Instruction::AddAndSubstractAccIf(n1, ordering, o1) => {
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
    // inclusive
    start: i64,
    // inclusive
    end: i64,
}

impl RangeConstraints {
    fn add_constraint(&mut self, constraint: Constraint) -> bool {
        let start = self.start;
        let end = self.end;
        match constraint {
            Constraint::GreaterThan(o) => {
                // println!("Checking [{}..{}] >{}", start, end, o);
                if (end <= o) {
                    // println!("Outside range! [{}..{}], >{}", start, end, o);
                    return false;
                }
                if o >= start {
                    // println!(
                    //     "Reducing greater than range  [{}->{}..{}] >{}",
                    //     start,
                    //     o + 1,
                    //     end,
                    //     o
                    // );
                    self.start = o + 1;
                }
            }
            Constraint::LessThan(o) => {
                // println!("Checking [{}..{}] <{}", start, end, o);
                if (start >= o) {
                    // println!("Outside range! [{}..{}], <{}", start, end, o);
                    return false;
                }
                if o <= end {
                    // println!("Reducing greater than range  [{}..{}=>{}] <{}", start, end, o - 1, o);
                    self.end = o - 1;
                }
            }
        }
        true
    }
    fn modify_inner<F>(&mut self, mut f: F)
    where
        F: FnMut(&mut i64),
    {
        f(&mut self.start);
        f(&mut self.end);
    }

    fn opposite(&mut self) {
        let lt = self.end;
        let gt = self.start;
        self.start = lt;
        self.end = gt;
    }

    fn valid(&self) -> bool {
        self.start <= self.end
    }
}

pub fn part2(contents: String) -> String {
    let mut instructions = parse(contents);

    instructions.reverse();

    let mut accs = vec![RangeConstraints {
        start: 2026,
        end: 2026,
    }];

    let total_length = instructions.len();
    for (i, instr) in instructions.into_iter().enumerate() {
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
                    new_accs.push(new_acc);
                }
                Instruction::AddAndSubstractAcc(n) => {
                    let op = |x| n - x;
                    let mut new_acc = acc;
                    new_acc.modify_inner(|o| *o = op(*o));
                    new_acc.opposite();
                    // println!("Subtract: {:?}->{:?}", old, new_acc);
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
                        new_acc.opposite();
                        if new_acc.add_constraint(constraint.clone()) {
                            // println!("Subtract if true: {:?}->{:?}", old, new_acc);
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
                            new_accs.push(new_acc);
                        }
                    }
                }
            }
        }
        // merge intervals
        new_accs.sort_by_key(|range| range.start);
        let mut merged: Vec<RangeConstraints> = Vec::new();
        for range in new_accs {
            let start = range.start;
            let end = range.end;
            if merged.is_empty() || merged[merged.len() - 1].end + 1 < start {
                merged.push(range);
            } else {
                let last = merged.len() - 1;
                merged[last].end = merged[last].end.max(end);
            }
        }

        accs = merged;
    }
    let sum: i64 = accs.into_iter().map(|acc| (acc.end + 1 - acc.start)).sum();
    sum.to_string()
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
            "142334843696220"
        );
    }
}
