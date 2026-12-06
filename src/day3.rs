use std::collections::HashSet;

pub fn part1(contents: String) -> String {
    let mut tree_coord = HashSet::new();
    let mut max_y = 0;
    let mut max_x = 0;

    for (y, line) in contents.lines().enumerate() {
        for (x, char) in line.chars().enumerate() {
            if char == '#' {
                tree_coord.insert((x, y));
            }
            max_x = x;
        }
        max_y = y;
    }

    let mut found = HashSet::new();
    for x1 in 0..max_x {
        for y1 in 0..max_y {
            let c1 = (x1, y1);
            if !tree_coord.contains(&c1) {
                continue;
            }
            for y2 in y1 + 1..=max_y {
                let c2 = (x1, y2);
                if !tree_coord.contains(&c2) {
                    continue;
                }
                let x2 = x1 + (y2 - y1);
                let c3 = (x2, y1);
                let c4 = (x2, y2);
                if tree_coord.contains(&c3) && tree_coord.contains(&c4) {
                    found.insert((c1, c2, c3, c4));
                }
            }
        }
    }

    found.len().to_string()
}

pub fn part2(contents: String) -> String {
    let mut tree_coord = HashSet::new();
    let mut max_y = 0;
    let mut max_x = 0;

    for (y, line) in contents.lines().enumerate() {
        for (x, char) in line.chars().enumerate() {
            if char == '#' {
                tree_coord.insert((x, y));
            }
            max_x = x;
        }
        max_y = y;
    }

    let mut found = HashSet::new();
    for x1 in 0..max_x {
        for y1 in 0..max_y {
            let c1 = (x1, y1);
            for y2 in y1 + 1..=max_y {
                let c2 = (x1, y2);
                let length = y2 - y1;
                let x2 = x1 + length;
                let c3 = (x2, y1);
                let c4 = (x2, y2);

                for offset in 0..length {
                    let c1 = (c1.0 + offset, c1.1);
                    let c2 = (c2.0, c2.1 - offset);
                    let c3 = (c3.0, c3.1 + offset);
                    let c4 = (c4.0 - offset, c4.1);

                    if tree_coord.contains(&c1)
                        && tree_coord.contains(&c2)
                        && tree_coord.contains(&c3)
                        && tree_coord.contains(&c4)
                    {
                        found.insert((c1, c2, c3, c4));
                    }
                }
            }
        }
    }

    found.len().to_string()
}

#[cfg(test)]
mod tests {
    use std::fs;

    use super::*;

    #[test]
    fn test_part1() {
        assert_eq!(
            part1(fs::read_to_string("./input/3/real.txt").unwrap()),
            "288"
        );
    }

    #[test]
    fn test_part2() {
        assert_eq!(
            part2(fs::read_to_string("./input/3/real.txt").unwrap()),
            "1164"
        );
    }
}
