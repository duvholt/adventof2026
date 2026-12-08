pub fn part1(contents: String) -> String {
    // example
    let seed = "abcde";
    let length = 8;
    let start = 60;
    let start = 60 + 100000000000000;

    // let seed = "mqgvswdt";
    // let length = 16;
    // let start: usize = 1243 + 100000000000000;
    // fake
    // let start = 1243;

    let mut password: Vec<(char)> = seed.chars().collect();
    let mut size = 1;
    let mut index = 0;

    let mut letter_index = password.len();
    let mut real_password = vec!['?'; length];

    // while letter_index < (start + length) {
    // while password.len() < (start + length) {
    while index < (start + length) {
        if letter_index < 28_284_271 + 1000 {
            for i in (index..index + size).rev() {
                // dbg!(i, &password, index, size);
                let letter = password[i];
                password.push((letter));
            }
        }

        // println!("{}", password.iter().map(|c| c).collect::<String>());
        // println!("{:?}", password.iter().map(|c| c.1).collect::<Vec<_>>());


        // println!("{}/{}={}", letter_index + size, start, ((letter_index + size) * 100)/ start);

        if letter_index + size >= start {
            println!("YO!!! {}", real_password.iter().collect::<String>());

            for i in (letter_index..letter_index + size).rev() {
                let real_index = i + 1;
                // println!("{}>={}, {}<{}", real_index, start, real_index, start + length);
                if real_index >= start && real_index < start + length {
                    // dbg!(i, index, real_index);
                    if i < password.len() {
                        let letter = password[i];
                        real_password[real_index % start] = letter;
                    }
                }
            }
        }
        
        letter_index += size; 
        index += 1;
        size += 1;
        
        // println!("{}->{}: {}", index + size, password.len(), letter_index);

    }


    // 4 196 241 863

    // 37011->684962586
    // 94 115->1 107 251 219
    // 100 000 000 000 000

    real_password.iter().collect()

    // password[start - 1..start - 1 + length]
    //     .iter()
    //     .map(|c| c)
    //     .collect()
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
        assert_eq!(part2(fs::read_to_string("./input/8/real.txt").unwrap()), "");
    }
}
