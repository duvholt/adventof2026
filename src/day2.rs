use std::collections::HashMap;

pub fn part1(contents: String) -> String {
    let points = vec!['r', 'o', 'y', 'g', 'b', 'v'];
    let chars = contents.chars();
    let mut current = 'r';
    let mut sum = 0;
    for letter in chars {
        sum += distance(&points, current, letter);
        current = letter;
    }
    sum.to_string()
}

fn distance(points: &[char], current: char, next: char) -> usize {
    let current_i = points.iter().position(|p| *p == current).unwrap();
    let next_i = points.iter().position(|p| *p == next).unwrap();
    if current_i == next_i {
        points.len()
    } else if current_i < next_i {
        next_i - current_i
    } else {
        next_i + (points.len() - current_i)
    }
}

pub fn part2(contents: String) -> String {
    let waypoints: Vec<char> = contents.chars().collect();
    let mut waypoint_count: HashMap<char, usize> = HashMap::new();
    for w in waypoints {
        *waypoint_count.entry(w).or_default() += 1;
    }
    let mut waypoint_count: Vec<(char, usize)> = waypoint_count.into_iter().collect();
    let longest_distance_points = ['r', 'v', 'b', 'g', 'y', 'o'];
    waypoint_count.sort_by_key(|(c, _i)| longest_distance_points.iter().position(|c1| c1 == c));
    let mut s = String::new();
    for (letter, count) in waypoint_count {
        for _ in 0..count {
            s.push(letter);
        }
    }
    part1(s)
}

#[cfg(test)]
mod tests {
    use std::fs;

    use super::*;

    #[test]
    fn test_part1() {
        assert_eq!(
            part1(fs::read_to_string("./input/2/real.txt").unwrap()),
            "3963"
        );
    }

    #[test]
    fn test_part2() {
        assert_eq!(
            part2(fs::read_to_string("./input/2/real.txt").unwrap()),
            "6427"
        );
    }
}
