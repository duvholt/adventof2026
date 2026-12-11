use core::num;
use std::{cmp::Ordering};

use regex::Regex;

#[derive(Debug, Clone)]
enum Instruction {
    Add(i64),
    AddAndSubstractAcc(i64),
    AddIf(i64, Ordering, i64),
    AddAndSubstractAccIf(i64, Ordering, i64),
}

pub fn part1(contents: String) -> String {
    let re_acc =
        Regex::new(r"acc = (acc|\-?\d+) (\+|\-) (acc|\-?\d+)( if acc (<|>) (\-?\d+))?").unwrap();

    let mut instructions = Vec::new();

    for line in contents.lines() {
        let groups = re_acc.captures(line).unwrap();
        let acc_or_number1 = groups.get(1).unwrap().as_str();
        let add_symbol = groups.get(2).unwrap().as_str();
        let acc_or_number2 = groups.get(3).unwrap().as_str();
        let than_symbol = groups.get(5).map(|t| match t.as_str() {
            ">" => Ordering::Less,
            "<" => Ordering::Greater,
            _ => unreachable!()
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
            let number= acc_or_number2.parse().unwrap();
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


    let mut acc = 2026;

    for instr in instructions {
        match instr {
            Instruction::Add(n) => {
                acc += n;
            },
            Instruction::AddAndSubstractAcc(n) => {
                acc = n - acc;
            },
            Instruction::AddIf(n1, ordering, o1) => {
                if o1.cmp(&acc) == ordering {
                    acc += n1;
                }
            },
            Instruction::AddAndSubstractAccIf(n1, ordering, o1) => {
                if o1.cmp(&acc) == ordering {
                    acc = n1 - acc;
                }
            },
        }
    }

    acc.to_string()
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
