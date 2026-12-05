pub fn part1(contents: String) -> String {
    solve(contents)
}

fn solve(contents: String) -> String {
    let mut inststructions = 0;

    for line in contents.lines() {
        let mut substr = Vec::new();
        let line_chars: Vec<_> = line.chars().collect();
        'out: for char in line.chars() {
            substr.push(char);

            let mut i = 0;

            let mut substr = substr.clone();

            while i < line_chars.len() {
                for (li, l) in line_chars.iter().enumerate() {
                    let si = li % substr.len();
                    let s1 = substr[si];
                    match (l, s1) {
                        (l, '?') => {
                            substr[si] = *l;
                        }
                        ('?', _s1) => {
                            continue;
                        }
                        (l, s1) => {
                            if *l == s1 {
                                continue;
                            }
                            continue 'out;
                        }
                    }
                }
                i += substr.len();
            }
            break;
        }
        inststructions += substr.len();
    }

    inststructions.to_string()
}

pub fn part2(contents: String) -> String {
    let one = contents.replace("\n", "");
    solve(one)
}

pub fn part3(contents: String) -> String {
    let mut inststructions = 0;

    let mut big_contents = String::new();
    for line in contents.lines() {
        big_contents.extend(line.chars());
    }

    for line in big_contents.lines() {
        let mut substr = Vec::new();
        let line_chars: Vec<_> = line.chars().collect();
        'out: for char in line.chars() {
            substr.push(char);

            let mut i = 0;

            let mut substr = substr.clone();

            while i < line_chars.len() {
                for (li, l) in line_chars.iter().enumerate() {
                    let si = li % substr.len();
                    let s1 = substr[si];
                    match (l, s1) {
                        (l, '?') => {
                            // println!("Replacing! {:?} {} {}", substr, l, s1);
                            substr[si] = *l;
                        }
                        ('?', s1) => {
                            // println!("Skipping! {} {}", l, s1);
                            continue;
                        }
                        (l, s1) => {
                            if *l == s1 {
                                // println!("Equal! {} {}", l, s1);
                                continue;
                            }
                            // println!("WRONG! {:?} {} {}", substr, l, s1);
                            continue 'out;
                        }
                    }
                }
                i += substr.len();
            }
            // println!("valid substr?, {:?}", substr);
            break;
        }
        dbg!(&line, &substr);
        inststructions += substr.len();
    }

    inststructions.to_string()
}

#[cfg(test)]
mod tests {
    use std::fs;

    use super::*;

    #[test]
    fn test_part1() {
        assert_eq!(part1(fs::read_to_string("./input/4/real.txt").unwrap()), "");
    }

    #[test]
    fn test_part2() {
        assert_eq!(
            part2(fs::read_to_string("./input/4/real.txt").unwrap()),
            "1803"
        );
    }
}
