pub fn part1(_contents: String) -> String {
    // example
    // let seed = "abcde";
    // let length = 8;
    // let start: usize = 60;

    let seed = "mqgvswdt";
    let length = 16;
    let start: usize = 1243;

    solve(seed, length, start)
}

pub fn part2(_contents: String) -> String {
    // example
    // let seed = "abcde";
    // let length = 8;
    // let start: usize = 60 + 100000000000000;

    let seed = "mqgvswdt";
    let length = 16;
    let start: usize = 1243 + 100000000000000;

    solve(seed, length, start)
}

fn solve(seed: &str, length: usize, start: usize) -> String {
    let mut password: Vec<char> = seed.chars().collect();
    let mut size = 1;
    let mut index = 0;

    let mut real_password = vec!['?'; length];

    while index < (start + length) {
        let real_index_base = (index * (index + 1)) / 2 + seed.len();
        // only pros hardcode arbitrary numbers
        if real_index_base < 28_284_271 + 1000 {
            for i in (index..index + size).rev() {
                let letter = password[i];
                password.push(letter);
            }
        }

        if real_index_base + size >= start {
            for rel_i in 0..size {
                let real_index = real_index_base + rel_i;
                if real_index >= start && real_index < start + length {
                    let letter = password[index + (size - rel_i)];
                    real_password[real_index % start] = letter;
                }
            }
        }
        if real_index_base > start + size {
            break;
        }

        index += 1;
        size += 1;
    }
    real_password.iter().collect()
}

#[cfg(test)]
mod tests {
    use std::fs;

    use super::*;

    #[test]
    fn test_part1() {
        assert_eq!(part1(fs::read_to_string("./input/8/real.txt").unwrap()), "");
    }

    #[test]
    fn test_part2() {
        assert_eq!(
            part2(fs::read_to_string("./input/8/real.txt").unwrap()),
            "qgmtddgvmtdwsqgm"
        );
    }
}
