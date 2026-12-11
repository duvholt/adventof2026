use std::collections::{HashSet, VecDeque};

use crate::day9::SolvedStatus::Incomplete;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum ShapeType {
    Connectable,
    Blocked,
    Open,
}

enum SelfShapeType {
    Single(char),
    Multi(Vec<char>),
    None,
    Impossible,
}

pub fn part1(contents: String) -> String {
    let mut grid = parse(contents);

    fill_possible(&mut grid);
    // draw_grid(&grid);

    let time = calc_time(grid);

    time.to_string()
}

pub fn part2(contents: String) -> String {
    let mut grid = parse(contents);

    let visited = HashSet::new();

    let queue = Vec::from([(0, 0)]);

    let mut iter = 0;
    fill_possible(&mut grid);
    let solved_grid = backtrack(grid, queue, visited, &mut iter).unwrap();

    draw_grid(&solved_grid);

    let time = calc_time(solved_grid);

    time.to_string()
}

fn backtrack(
    mut grid: Vec<Vec<char>>,
    mut queue: Vec<(usize, usize)>,
    mut visited: HashSet<(usize, usize)>,
    iter: &mut usize,
) -> Option<Vec<Vec<char>>> {
    // fill_possible(&mut grid);

    // let mut visited = HashSet::new();

    'queue: while let Some(item) = queue.pop() {
        if item.1 >= grid.len() {
            // println!("Grid done!");
            break;
        }

        match is_solved(&grid) {
            SolvedStatus::Solved => {
                break;
            }
            SolvedStatus::IncompleteLoop => {
                continue;
            }
            Incomplete => {}
            SolvedStatus::Invalid => {
                break;
            },
        }

        // if visited.contains(&item) {
        //     continue;
        // }
        // visited.insert(item);
        // println!("New from queue! {:?}", item);
        // draw_grid(&grid);
        let x = item.0;
        let y = item.1;

        *iter += 1;
        if iter.is_multiple_of(10000) {
            draw_grid(&grid);
        }

        let shape = grid[y][x];
        // match shape {
        //     '.' => {},
        //     '#' =>
        // }
        // if shape != '.' {
        //     println!("Invalid solution!: {},{}", x, y);
        //     draw_grid(&grid);
        //     return None;
        // }

        let (top, bottom, left, right) = neighbor_shapes(&grid, y, x);
        let new_shape = find_self_shape(top, bottom, left, right);

        // dbg!(x, y);

        let mut new_x = x + 1;
        let mut new_y = y;
        if new_x >= grid[0].len() {
            new_y += 1;
            new_x = 0;
        }

        // dbg!(x, y);
        // dbg!(new_x, new_y);

        if shape == '#' {
            queue.push((new_x, new_y));
            continue;
        }

        match new_shape {
            SelfShapeType::Single(item) => {
                // println!("New single {},{}={}", x, y, item);
                if shape == '.' || shape == item {
                    grid[y][x] = item;
                    // let rel_positions = shape_to_rel_positions(item);
                    queue.push((new_x, new_y));
                    // println!("New rel positions: {:?}", rel_positions);
                    // for (rel_x, rel_y) in rel_positions {
                    //     let new_pos =
                    //         ((x as isize + rel_x) as usize, (y as isize + rel_y) as usize);
                    //     // println!("Checking {:?}", new_pos);
                    //     if !visited.contains(&new_pos) {
                    //         // println!("Check good! {:?}", new_pos);
                    //         queue.push(new_pos);
                    //         continue 'queue;
                    //     }
                    // }
                } else {
                    // println!("Invalid solution!: {},{}", x, y);
                    // draw_grid(&grid);
                    return None;
                }
            }
            SelfShapeType::Multi(choices) => {
                if shape == '.' {
                    // println!("Multi ball! {}, {}: {:?}", x, y, choices);
                    for choice in choices {
                        let mut new_grid = grid.clone();
                        new_grid[y][x] = choice;

                        let mut new_queue = queue.clone();
                        new_queue.push((new_x, new_y));
                        if let Some(solution) =
                            backtrack(new_grid.clone(), new_queue, visited.clone(), iter)
                        {
                            return Some(solution);
                        }

                        // let rel_positions = shape_to_rel_positions(choice);
                        // for (rel_x, rel_y) in rel_positions {
                        //     let new_pos =
                        //         ((x as isize + rel_x) as usize, (y as isize + rel_y) as usize);
                        //     if !visited.contains(&new_pos) {
                        //         let mut new_queue = queue.clone();
                        //         new_queue.push(new_pos);
                        //         if let Some(solution) =
                        //             backtrack(new_grid.clone(), new_queue, visited.clone())
                        //         {
                        //             return Some(solution);
                        //         }
                        //     }
                        // }
                    }
                } else {
                    if choices.contains(&shape) {
                        queue.push((new_x, new_y));
                        continue 'queue;
                        // let rel_positions = shape_to_rel_positions(shape);
                        // for (rel_x, rel_y) in rel_positions {
                        //     let new_pos =
                        //         ((x as isize + rel_x) as usize, (y as isize + rel_y) as usize);
                        //     if !visited.contains(&new_pos) {
                        //         queue.push(new_pos);
                        //         continue 'queue;
                        //     }
                        // }
                    } else {
                        // println!("Wrong choice {}, {:?}", shape, choices);
                    }
                };

                // println!("Multiball failed");
                return None;
            }
            SelfShapeType::None => {
                panic!("wtf");
            }
            SelfShapeType::Impossible => {
                // println!("Impossible!");
                return None;
            }
        }
    }

    match is_solved(&grid) {
        SolvedStatus::Solved => Some(grid),
        _ => {
            // println!("Failed");
            // draw_grid(&grid);
            None
        }
    }
}

fn shape_to_rel_positions(item: char) -> Vec<(isize, isize)> {
    let rel_positions = match item {
        '|' => vec![(0, -1), (0, 1)],
        '-' => vec![(-1, 0), (1, 0)],
        'F' => vec![(0, 1), (1, 0)],
        '7' => vec![(-1, 0), (0, 1)],
        'L' => vec![(1, 0), (0, -1)],
        'J' => vec![(-1, 0), (0, -1)],
        _ => panic!("unknown shape"),
    };
    rel_positions
}

enum SolvedStatus {
    Incomplete,
    IncompleteLoop,
    Invalid,
    Solved,
}

fn is_solved(grid: &Vec<Vec<char>>) -> SolvedStatus {
    // if grid.concat().contains(&'.') {
    //     return SolvedStatus::Incomplete;
    // }
    let mut visited = HashSet::new();

    let mut queue = vec![(0, 0)];
    let mut init = true;

    while let Some(item) = queue.pop() {
        if visited.contains(&item) {
            continue;
        }
        if !init && item == (0, 0) && queue.is_empty() {
            dbg!(init, item, queue);
            let blocked = grid.concat().iter().filter(|c| **c == '#').count();
            if visited.len() + blocked == grid.len() * grid[0].len() {
                return SolvedStatus::Solved;
            }
            // println!("Unable to find a solution");
            // draw_grid(grid);
            dbg!(visited.len(), grid.len() * grid[0].len() + blocked);
            return SolvedStatus::IncompleteLoop;
        }
        init = false;
        visited.insert(item);
        let (top, bottom, left, right) = neighbor_shapes(grid, item.0, item.1);
        if top == ShapeType::Connectable {
            queue.push((item.0 - 1, item.1));
        } else if top == ShapeType::Open {
            return Incomplete;
        }
        if bottom == ShapeType::Connectable {
            queue.push((item.0 + 1, item.1));
        } else if bottom == ShapeType::Open {
            return Incomplete;
        }
        if left == ShapeType::Connectable {
            queue.push((item.0, item.1 - 1));
        } else if left == ShapeType::Open {
            return Incomplete;
        }
        if right == ShapeType::Connectable {
            queue.push((item.0, item.1 + 1));
        } else if right == ShapeType::Open {
            return Incomplete;
        }
    }

    let blocked = grid.concat().iter().filter(|c| **c == '#').count();
    if visited.len() + blocked == grid.len() * grid[0].len() {
        return SolvedStatus::Solved;
    }
    // println!("Unable to find a solution");
    // draw_grid(grid);
    // dbg!(visited.len(), grid.len() * grid[0].len() + blocked);
    SolvedStatus::Invalid
}

fn fill_possible(grid: &mut Vec<Vec<char>>) {
    let mut changed = true;

    while changed {
        changed = false;
        for y in 0..grid.len() {
            for x in 0..grid[y].len() {
                let shape = grid[y][x];
                if shape != '.' {
                    continue;
                }

                let (top, bottom, left, right) = neighbor_shapes(&*grid, y, x);

                let new_shape = find_self_shape(top, bottom, left, right);

                if let SelfShapeType::Single(new_shape) = new_shape {
                    grid[y][x] = new_shape;
                    changed = true;
                }
            }
        }
        // draw_grid(&grid);
    }
}

fn calc_time(grid: Vec<Vec<char>>) -> usize {
    let mut time = 0;
    for y in 0..grid.len() {
        for x in 0..grid[y].len() {
            let shape = grid[y][x];
            let shape_time = match shape {
                '|' => 2,
                '-' => 3,
                'F' => 5,
                '7' => 7,
                'L' => 11,
                'J' => 13,
                _ => 0,
            };

            let total_shape_time = shape_time * (1 + x * 1000 + y);
            time += total_shape_time;
        }
    }
    time
}

fn parse(contents: String) -> Vec<Vec<char>> {
    let mut grid = Vec::new();
    for line in contents.lines() {
        let mut row = Vec::new();
        for char in line.chars() {
            row.push(char);
        }
        grid.push(row);
    }
    grid
}

fn neighbor_shapes(
    grid: &[Vec<char>],
    y: usize,
    x: usize,
) -> (ShapeType, ShapeType, ShapeType, ShapeType) {
    let top = if (y as isize - 1) >= 0 {
        match grid[y - 1][x] {
            '#' => ShapeType::Blocked,
            '.' => ShapeType::Open,
            '|' => ShapeType::Connectable,
            '-' => ShapeType::Blocked,
            'F' => ShapeType::Connectable,
            '7' => ShapeType::Connectable,
            'L' => ShapeType::Blocked,
            'J' => ShapeType::Blocked,
            _ => unreachable!(),
        }
    } else {
        ShapeType::Blocked
    };
    let bottom = if (y + 1) < grid.len() {
        match grid[y + 1][x] {
            '#' => ShapeType::Blocked,
            '.' => ShapeType::Open,
            '|' => ShapeType::Connectable,
            '-' => ShapeType::Blocked,
            'F' => ShapeType::Blocked,
            '7' => ShapeType::Blocked,
            'L' => ShapeType::Connectable,
            'J' => ShapeType::Connectable,
            _ => unreachable!(),
        }
    } else {
        ShapeType::Blocked
    };
    let left = if (x as isize - 1) >= 0 {
        match grid[y][x - 1] {
            '#' => ShapeType::Blocked,
            '.' => ShapeType::Open,
            '|' => ShapeType::Blocked,
            '-' => ShapeType::Connectable,
            'F' => ShapeType::Connectable,
            '7' => ShapeType::Blocked,
            'L' => ShapeType::Connectable,
            'J' => ShapeType::Blocked,
            _ => unreachable!(),
        }
    } else {
        ShapeType::Blocked
    };
    let right = if (x + 1) < grid[y].len() {
        match grid[y][x + 1] {
            '#' => ShapeType::Blocked,
            '.' => ShapeType::Open,
            '|' => ShapeType::Blocked,
            '-' => ShapeType::Connectable,
            'F' => ShapeType::Blocked,
            '7' => ShapeType::Connectable,
            'L' => ShapeType::Blocked,
            'J' => ShapeType::Connectable,
            _ => unreachable!(),
        }
    } else {
        ShapeType::Blocked
    };
    (top, bottom, left, right)
}

fn find_self_shape(
    top: ShapeType,
    bottom: ShapeType,
    left: ShapeType,
    right: ShapeType,
) -> SelfShapeType {
    match (top, bottom, left, right) {
        // Connectable top
        (ShapeType::Connectable, ShapeType::Connectable, _, _) => SelfShapeType::Single('|'),
        (ShapeType::Connectable, _, ShapeType::Connectable, _) => SelfShapeType::Single('J'),
        (ShapeType::Connectable, _, _, ShapeType::Connectable) => SelfShapeType::Single('L'),

        // Connectable bottom
        (_, ShapeType::Connectable, ShapeType::Connectable, _) => SelfShapeType::Single('7'),
        (_, ShapeType::Connectable, _, ShapeType::Connectable) => SelfShapeType::Single('F'),

        // Connectable horizontal
        (_, _, ShapeType::Connectable, ShapeType::Connectable) => SelfShapeType::Single('-'),

        // impossible?
        (_, ShapeType::Blocked, ShapeType::Blocked, ShapeType::Blocked) => {
            SelfShapeType::Impossible
        }
        (ShapeType::Blocked, _, ShapeType::Blocked, ShapeType::Blocked) => {
            SelfShapeType::Impossible
        }
        (ShapeType::Blocked, ShapeType::Blocked, _, ShapeType::Blocked) => {
            SelfShapeType::Impossible
        }
        (ShapeType::Blocked, ShapeType::Blocked, ShapeType::Blocked, _) => {
            SelfShapeType::Impossible
        }

        // connectable?
        (ShapeType::Connectable, ShapeType::Blocked, ShapeType::Blocked, ShapeType::Open) => {
            SelfShapeType::Single('L')
        }
        (ShapeType::Open, ShapeType::Blocked, ShapeType::Blocked, ShapeType::Connectable) => {
            SelfShapeType::Single('L')
        }
        (ShapeType::Connectable, ShapeType::Blocked, ShapeType::Open, ShapeType::Blocked) => {
            SelfShapeType::Single('J')
        }
        (ShapeType::Open, ShapeType::Blocked, ShapeType::Connectable, ShapeType::Blocked) => {
            SelfShapeType::Single('J')
        }
        (ShapeType::Connectable, ShapeType::Open, ShapeType::Blocked, ShapeType::Blocked) => {
            SelfShapeType::Single('|')
        }
        (ShapeType::Open, ShapeType::Connectable, ShapeType::Blocked, ShapeType::Blocked) => {
            SelfShapeType::Single('|')
        }
        (ShapeType::Blocked, ShapeType::Connectable, ShapeType::Blocked, ShapeType::Open) => {
            SelfShapeType::Single('F')
        }
        (ShapeType::Blocked, ShapeType::Open, ShapeType::Blocked, ShapeType::Connectable) => {
            SelfShapeType::Single('F')
        }
        (ShapeType::Blocked, ShapeType::Connectable, ShapeType::Open, ShapeType::Blocked) => {
            SelfShapeType::Single('7')
        }
        (ShapeType::Blocked, ShapeType::Open, ShapeType::Connectable, ShapeType::Blocked) => {
            SelfShapeType::Single('7')
        }
        (ShapeType::Blocked, ShapeType::Blocked, ShapeType::Connectable, ShapeType::Open) => {
            SelfShapeType::Single('-')
        }
        (ShapeType::Blocked, ShapeType::Blocked, ShapeType::Open, ShapeType::Connectable) => {
            SelfShapeType::Single('-')
        }

        // maybe?
        (ShapeType::Blocked, ShapeType::Blocked, ShapeType::Open, ShapeType::Open) => {
            SelfShapeType::Single('-')
        }
        (ShapeType::Blocked, ShapeType::Open, ShapeType::Blocked, ShapeType::Open) => {
            SelfShapeType::Single('F')
        }
        (ShapeType::Blocked, ShapeType::Open, ShapeType::Open, ShapeType::Blocked) => {
            SelfShapeType::Single('7')
        }
        (ShapeType::Open, ShapeType::Blocked, ShapeType::Blocked, ShapeType::Open) => {
            SelfShapeType::Single('L')
        }
        (ShapeType::Open, ShapeType::Blocked, ShapeType::Open, ShapeType::Blocked) => {
            SelfShapeType::Single('J')
        }
        (ShapeType::Open, ShapeType::Open, ShapeType::Blocked, ShapeType::Blocked) => {
            SelfShapeType::Single('|')
        }

        // unknown?
        (ShapeType::Connectable, ShapeType::Blocked, ShapeType::Open, ShapeType::Open) => {
            SelfShapeType::Multi(vec!['J', 'L'])
        }
        (ShapeType::Connectable, ShapeType::Open, ShapeType::Blocked, ShapeType::Open) => {
            SelfShapeType::Multi(vec!['|', 'L'])
        }
        (ShapeType::Connectable, ShapeType::Open, ShapeType::Open, ShapeType::Blocked) => {
            SelfShapeType::Multi(vec!['|', 'J'])
        }
        (ShapeType::Connectable, ShapeType::Open, ShapeType::Open, ShapeType::Open) => {
            SelfShapeType::Multi(vec!['|', 'J', 'L'])
        }
        (ShapeType::Blocked, ShapeType::Connectable, ShapeType::Open, ShapeType::Open) => {
            SelfShapeType::Multi(vec!['7', 'F'])
        }
        (ShapeType::Blocked, ShapeType::Open, ShapeType::Connectable, ShapeType::Open) => {
            SelfShapeType::Multi(vec!['7', '-'])
        }
        (ShapeType::Blocked, ShapeType::Open, ShapeType::Open, ShapeType::Open) => {
            // todo: maybe
            // SelfShapeType::Multi(vec![])
            SelfShapeType::None
        }
        (ShapeType::Blocked, ShapeType::Open, ShapeType::Open, ShapeType::Connectable) => {
            SelfShapeType::Multi(vec!['F', '-'])
        }
        (ShapeType::Open, ShapeType::Connectable, ShapeType::Blocked, ShapeType::Open) => {
            SelfShapeType::Multi(vec!['|', 'F'])
        }
        (ShapeType::Open, ShapeType::Connectable, ShapeType::Open, ShapeType::Blocked) => {
            SelfShapeType::Multi(vec!['|', '7'])
        }
        (ShapeType::Open, ShapeType::Connectable, ShapeType::Open, ShapeType::Open) => {
            SelfShapeType::Multi(vec!['|', '7', 'F'])
        }
        (ShapeType::Open, ShapeType::Blocked, ShapeType::Connectable, ShapeType::Open) => {
            SelfShapeType::Multi(vec!['J', '-'])
        }
        (ShapeType::Open, ShapeType::Blocked, ShapeType::Open, ShapeType::Connectable) => {
            SelfShapeType::Multi(vec!['L', '-'])
        }
        (ShapeType::Open, ShapeType::Blocked, ShapeType::Open, ShapeType::Open) => {
            // SelfShapeType::Multi(vec![])
            SelfShapeType::None
        }
        (ShapeType::Open, ShapeType::Open, ShapeType::Connectable, ShapeType::Blocked) => {
            SelfShapeType::Multi(vec!['J', '7'])
        }
        (ShapeType::Open, ShapeType::Open, ShapeType::Connectable, ShapeType::Open) => {
            SelfShapeType::Multi(vec!['J', '7', '-'])
        }
        (ShapeType::Open, ShapeType::Open, ShapeType::Blocked, ShapeType::Connectable) => {
            SelfShapeType::Multi(vec!['L', 'F'])
        }
        (ShapeType::Open, ShapeType::Open, ShapeType::Blocked, ShapeType::Open) => {
            // SelfShapeType::Multi(vec![])
            SelfShapeType::None
        }
        (ShapeType::Open, ShapeType::Open, ShapeType::Open, ShapeType::Connectable) => {
            SelfShapeType::Multi(vec!['L', 'F', '-'])
        }
        (ShapeType::Open, ShapeType::Open, ShapeType::Open, ShapeType::Blocked) => {
            // SelfShapeType::Multi(vec![])
            SelfShapeType::None
        }
        (ShapeType::Open, ShapeType::Open, ShapeType::Open, ShapeType::Open) => SelfShapeType::None,
    }
}

#[allow(unused)]
fn draw_grid(grid: &[Vec<char>]) {
    for line in grid {
        println!("{}", line.iter().collect::<String>());
    }
    println!();
    println!();
}

#[cfg(test)]
mod tests {
    use std::fs;

    use super::*;

    #[test]
    fn test_part1() {
        assert_eq!(part1(fs::read_to_string("./input/9/real.txt").unwrap()), "");
    }

    #[test]
    fn test_part2() {
        assert_eq!(part2(fs::read_to_string("./input/9/real.txt").unwrap()), "");
    }
}
