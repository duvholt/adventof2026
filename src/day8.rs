pub fn part1(contents: String) -> String {
    // example
    let seed = "abcde";
    let length = 8;
    let start = 60;
    let start: usize = 60 + 100000000000000;

    let seed = "mqgvswdt";
    let length = 16;
    let start: usize = 1243 + 100000000000000;

    let mut password: Vec<(char)> = seed.chars().collect();
    let mut size = 1;
    let mut index = 0;

    let mut letter_index = password.len();
    let mut real_password = vec!['?'; length];

    while index < (start + length) {
        // only pros hardcode arbitrary numbers
        if letter_index < 28_284_271 + 1000 {
            for i in (index..index + size).rev() {
                // dbg!(i, &password, index, size);
                let letter = password[i];
                password.push((letter));
            }
        }

        if letter_index + size >= start {
            // 1+2+3+5...n = (n(n+1))/2
            let real_index_base = (index * (index + 1)) / 2 + seed.len();
            for rel_i in (0..size) {
                let real_index = real_index_base + rel_i;
                if real_index >= start && real_index < start + length {
                    let letter = password[index + (size - rel_i)];
                    real_password[real_index % start] = letter;
                }
            }
        }
        letter_index += size;
        index += 1;
        size += 1;
    }
    real_password.iter().collect()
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
