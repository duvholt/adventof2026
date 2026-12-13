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
    let mut accs = [300, 411, 412, 413, 415, 416, 462, 463, 1000];
    let mut accs = hardcoded;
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
    greater_than: Option<i64>,
    less_than: Option<i64>,
}

impl RangeConstraints {
    fn add_constraint(&mut self, constraint: Constraint) {
        match constraint {
            Constraint::GreaterThan(o) => match self.greater_than {
                Some(gt) => {
                    if o > gt {
                        self.greater_than = Some(o)
                    }
                }
                None => self.greater_than = Some(o),
            },
            Constraint::LessThan(o) => match self.less_than {
                Some(lt) => {
                    if o < lt {
                        self.less_than = Some(o)
                    }
                }
                None => self.less_than = Some(o),
            },
        }
    }
    fn modify_inner<F>(&mut self, mut f: F)
    where
        F: FnMut(&mut i64),
    {
        if let Some(o) = &mut self.greater_than {
            f(o);
        }
        if let Some(o) = &mut self.less_than {
            f(o);
        }
    }

    fn opposite(&mut self) {
        match (
            self.greater_than.as_ref().cloned(),
            self.less_than.as_ref().cloned(),
        ) {
            (None, None) => {}
            (None, Some(o)) => {
                self.greater_than = Some(o + 1);
                self.less_than = None;
            }
            (Some(o), None) => {
                self.greater_than = None;
                self.less_than = Some(o - 1);
            }
            (Some(o1), Some(o2)) => {
                self.greater_than = Some(o2 + 1);
                self.less_than = Some(o1 - 1);
            }
        };
    }

    fn valid(&self) -> bool {
        match (self.greater_than, self.less_than) {
            (None, None) => true,
            (None, Some(_)) => true,
            (Some(_), None) => true,
            (Some(gt), Some(lt)) => gt <= lt,
        }
    }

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
        greater_than: None,
        less_than: None,
        // constraints: vec![Constraint::GreaterThan(2000), Constraint::LessThan(3000)],
    }];

    let total_length = instructions.len();
    for (i, instr) in instructions.into_iter().enumerate() {
        // println!("Length {}/{}={}", i + 1, total_length, accs.len());
        // dbg!(&accs);
        let mut new_accs = Vec::with_capacity(accs.len());

        println!("Running {:?}", instr);
        for acc in accs {
            match instr {
                Instruction::Add(n) => {
                    let op = |x| x - n;
                    let mut new_acc = acc;
                    new_acc.modify_inner(|o| *o = op(*o));
                    new_accs.push(new_acc);
                }
                Instruction::AddAndSubstractAcc(n) => {
                    let op = |x| n - x;
                    // let mut constraints = acc.constraints;
                    // for c in &mut constraints {
                    //     c.modify_inner(|o| *o = op(*o));
                    //     *c = c.opposite();
                    // }
                    let mut new_acc = acc;
                    new_acc.modify_inner(|o| *o = op(*o));
                    new_acc.opposite();

                    new_accs.push(new_acc);
                    // new_accs.push(RangeConstraints {
                    //     // start: op(acc.start),
                    //     // end: op(acc.end),
                    //     constraints,
                    // });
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
                        // let mut constraints = acc.constraints.clone();
                        // for c in &mut constraints {
                        //     c.modify_inner(|o| *o = op(*o));
                        // }
                        // constraints.push(constraint.clone());
                        // let constraints = vec![constraint.clone()];
                        let mut new_acc = acc.clone();
                        new_acc.modify_inner(|o| *o = op(*o));
                        new_acc.add_constraint(constraint.clone());
                        new_accs.push(new_acc);
                        // new_accs.push(RangeConstraints {
                        //     // start: op(acc.start),
                        //     // end: op(acc.end),
                        //     constraints,
                        // });
                    }
                    // opposite constraint
                    {
                        let mut new_acc = acc.clone();
                        new_acc.add_constraint(constraint.opposite());
                        new_accs.push(new_acc);
                        // let mut constraints = acc.constraints.clone();
                        // constraints.push(constraint.opposite());
                        // new_accs.push(RangeConstraints {
                        //     // start: acc.start,
                        //     // end: acc.end,
                        //     constraints,
                        // });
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
                        new_acc.add_constraint(constraint.clone());
                        new_accs.push(new_acc);

                        // let mut constraints = acc.constraints.clone();
                        // for c in &mut constraints {
                        //     c.modify_inner(|o| *o = op(*o));
                        //     *c = c.opposite();
                        // }
                        // constraints.push(constraint.clone());
                        // // let constraints = vec![constraint.clone()];
                        // new_accs.push(RangeConstraints {
                        //     // start: op(acc.start),
                        //     // end: op(acc.end),
                        //     constraints,
                        // });
                    }
                    // opposite constraint
                    {
                        let mut new_acc = acc.clone();
                        new_acc.add_constraint(constraint.opposite());
                        new_accs.push(new_acc);
                        // let mut constraints = acc.constraints.clone();
                        // constraints.push(constraint.opposite());
                        // // let constraints = vec![constraint.opposite()];
                        // new_accs.push(RangeConstraints {
                        //     // start: acc.start,
                        //     // end: acc.end,
                        //     constraints,
                        // });
                    }
                }
            }
        }
        dbg!(&new_accs);

        new_accs.retain_mut(|range_constraint| {
            let valid = range_constraint.valid();
            if !valid {
                println!("Removing invalid constraint {:?}", range_constraint);
            }
            valid
        });
        accs = new_accs;

        dbg!(&accs);
    }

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
