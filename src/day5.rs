use std::collections::HashSet;

#[derive(Debug)]
enum Command {
    Add(u32),
    Multiply(u32),
    Divide(u32),
    Replace(u32, u32),
    Oct,
    BkSp,
}

pub fn part1(contents: String) -> String {
    let commands = parse_commands(contents);

    let start: u32 = 0;
    let mut digits = HashSet::new();

    for command1 in &commands {
        let result1 = run_command(command1, start);

        for command2 in &commands {
            let result2 = run_command(command2, result1);
            for command3 in &commands {
                let result3 = run_command(command3, result2);
                digits.insert(result3);
            }
        }
    }

    digits.iter().sum::<u32>().to_string()
}

pub fn part2(contents: String) -> String {
    let commands = parse_commands(contents);

    let start = 0;
    let mut visited = HashSet::new();
    rec(&commands, start, &mut visited);

    visited.iter().sum::<u32>().to_string()
}

fn rec(commands: &[Command], start: u32, visited: &mut HashSet<u32>) {
    for command in commands {
        let result = run_command(command, start);
        if result > 9999 || visited.contains(&result) {
            continue;
        }
        visited.insert(result);
        rec(commands, result, visited);
    }
}

fn parse_commands(contents: String) -> Vec<Command> {
    let commands: Vec<_> = contents
        .split_whitespace()
        .map(|command| {
            let c = command
                .strip_prefix("[")
                .unwrap()
                .strip_suffix("]")
                .unwrap();
            if c.starts_with("*") {
                let num = c.strip_prefix("*").unwrap().parse().unwrap();
                Command::Multiply(num)
            } else if c.contains("->") {
                let mut nums = c.split("->");
                let num1 = nums.next().unwrap().parse().unwrap();
                let num2 = nums.next().unwrap().parse().unwrap();
                Command::Replace(num1, num2)
            } else if c.starts_with("/") {
                let num = c.strip_prefix("/").unwrap().parse().unwrap();
                Command::Divide(num)
            } else if c == "oct" {
                Command::Oct
            } else if c == "bksp" {
                Command::BkSp
            } else {
                let num = c.parse().unwrap();
                Command::Add(num)
            }
        })
        .collect();
    commands
}

fn run_command(command: &Command, input: u32) -> u32 {
    match command {
        Command::Add(num) => {
            if input == 0 {
                *num
            } else {
                input * 10 + num
            }
        }
        Command::Multiply(num) => input * num,
        Command::Divide(num) => input / num,
        Command::Replace(num1, num2) => {
            let input_s = input.to_string();
            input_s
                .replace(&num1.to_string(), &num2.to_string())
                .parse()
                .unwrap()
        }
        Command::Oct => format!("{input:o}").parse().unwrap(),
        Command::BkSp => input / 10,
    }
}

#[cfg(test)]
mod tests {
    use std::fs;

    use super::*;

    #[test]
    fn test_part1() {
        assert_eq!(
            part1(fs::read_to_string("./input/5/real.txt").unwrap()),
            "23815"
        );
    }

    #[test]
    fn test_part2() {
        assert_eq!(
            part2(fs::read_to_string("./input/5/real.txt").unwrap()),
            "38437889"
        );
    }
}
