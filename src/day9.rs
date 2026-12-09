use std::collections::HashMap;

#[derive(Debug, Clone, Copy)]
enum ShapeType {
    Connectable,
    Blocked,
    Open,
}

pub fn part1(contents: String) -> String {
    let mut grid = Vec::new();
    for line in contents.lines() {
        let mut row = Vec::new();
        for char in line.chars() {
            row.push(char);
        }
        grid.push(row);
    }


    let mut changed = true;

    while changed {
        changed = false;
        for y in 0..grid.len() {
            for x in 0..grid[y].len() {
                let shape = grid[y][x];
                if shape != '.' {
                    continue;
                }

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
                        _ => unreachable!()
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
                        _ => unreachable!()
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
                        _ => unreachable!()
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
                        _ => unreachable!()
                    }
                } else {
                    ShapeType::Blocked
                };

                if (x == 0 && y == 0) {
                    dbg!(top, bottom, left, right);
                }

                let new_shape = match (top, bottom, left, right) {
                    // Connectable top
                    (ShapeType::Connectable, ShapeType::Connectable, _, _) => '|',
                    (ShapeType::Connectable, _, ShapeType::Connectable, _) => 'J',
                    (ShapeType::Connectable, _, _, ShapeType::Connectable) => 'L',

                    // Connectable bottom
                    (_, ShapeType::Connectable, ShapeType::Connectable, _) => '7',
                    (_, ShapeType::Connectable, _, ShapeType::Connectable) => 'F',

                    // Connectable horizontal
                    (_, _, ShapeType::Connectable, ShapeType::Connectable) => '-',

                    // impossible?
                    (_, ShapeType::Blocked, ShapeType::Blocked, ShapeType::Blocked) => unreachable!("Walled off"),
                    (ShapeType::Blocked,_, ShapeType::Blocked, ShapeType::Blocked) => unreachable!("Walled off"),
                    (ShapeType::Blocked,ShapeType::Blocked, _, ShapeType::Blocked) => unreachable!("Walled off"),
                    (ShapeType::Blocked,ShapeType::Blocked, ShapeType::Blocked, _) => unreachable!("Walled off"),


                    // connectable?
                    (ShapeType::Connectable, ShapeType::Blocked, ShapeType::Blocked, ShapeType::Open) => 'L',
                    (ShapeType::Open, ShapeType::Blocked, ShapeType::Blocked, ShapeType::Connectable) => 'L',
                    (ShapeType::Connectable, ShapeType::Blocked, ShapeType::Open, ShapeType::Blocked) => 'J',
                    (ShapeType::Open, ShapeType::Blocked, ShapeType::Connectable, ShapeType::Blocked) => 'J',
                    (ShapeType::Connectable, ShapeType::Open, ShapeType::Blocked, ShapeType::Blocked) => '|',
                    (ShapeType::Open, ShapeType::Connectable, ShapeType::Blocked, ShapeType::Blocked) => '|',
                    (ShapeType::Blocked, ShapeType::Connectable, ShapeType::Blocked, ShapeType::Open) => 'F',
                    (ShapeType::Blocked, ShapeType::Open, ShapeType::Blocked, ShapeType::Connectable) => 'F',
                    (ShapeType::Blocked, ShapeType::Connectable, ShapeType::Open, ShapeType::Blocked) => '7',
                    (ShapeType::Blocked, ShapeType::Open, ShapeType::Connectable, ShapeType::Blocked) => '7',
                    (ShapeType::Blocked, ShapeType::Blocked, ShapeType::Connectable, ShapeType::Open) => '-',
                    (ShapeType::Blocked, ShapeType::Blocked, ShapeType::Open, ShapeType::Connectable) => '-',
                    
                    // maybe?
                    (ShapeType::Blocked, ShapeType::Blocked, ShapeType::Open, ShapeType::Open) => '-',
                    (ShapeType::Blocked, ShapeType::Open, ShapeType::Blocked, ShapeType::Open) => 'F',
                    (ShapeType::Blocked, ShapeType::Open, ShapeType::Open, ShapeType::Blocked) => '7',
                    (ShapeType::Open, ShapeType::Blocked, ShapeType::Blocked, ShapeType::Open) => 'L',
                    (ShapeType::Open, ShapeType::Blocked, ShapeType::Open, ShapeType::Blocked) => 'J',
                    (ShapeType::Open, ShapeType::Open, ShapeType::Blocked, ShapeType::Blocked) => '|',
                    
                    // unknown?
                    (ShapeType::Connectable, ShapeType::Blocked, ShapeType::Open, ShapeType::Open)|
                    (ShapeType::Connectable, ShapeType::Open, ShapeType::Blocked, ShapeType::Open)|
                    (ShapeType::Connectable, ShapeType::Open, ShapeType::Open, ShapeType::Blocked)|
                    (ShapeType::Connectable, ShapeType::Open, ShapeType::Open, ShapeType::Open)|
                    (ShapeType::Blocked, ShapeType::Connectable, ShapeType::Open, ShapeType::Open)|
                    (ShapeType::Blocked, ShapeType::Open, ShapeType::Connectable, ShapeType::Open)|
                    (ShapeType::Blocked, ShapeType::Open, ShapeType::Open, ShapeType::Open)|
                    (ShapeType::Blocked, ShapeType::Open, ShapeType::Open, ShapeType::Connectable)|
                    (ShapeType::Open, ShapeType::Connectable, ShapeType::Blocked, ShapeType::Open)|
                    (ShapeType::Open, ShapeType::Connectable, ShapeType::Open, ShapeType::Blocked)|
                    (ShapeType::Open, ShapeType::Connectable, ShapeType::Open, ShapeType::Open)|
                    (ShapeType::Open, ShapeType::Blocked, ShapeType::Connectable, ShapeType::Open)|
                    (ShapeType::Open, ShapeType::Blocked, ShapeType::Open, ShapeType::Connectable)|
                    (ShapeType::Open, ShapeType::Blocked, ShapeType::Open, ShapeType::Open)|
                    (ShapeType::Open, ShapeType::Open, ShapeType::Connectable, ShapeType::Blocked)|
                    (ShapeType::Open, ShapeType::Open, ShapeType::Connectable, ShapeType::Open)|
                    (ShapeType::Open, ShapeType::Open, ShapeType::Blocked, ShapeType::Connectable)|
                    (ShapeType::Open, ShapeType::Open, ShapeType::Blocked, ShapeType::Open)|
                    (ShapeType::Open, ShapeType::Open, ShapeType::Open, ShapeType::Connectable)|
                    (ShapeType::Open, ShapeType::Open, ShapeType::Open, ShapeType::Blocked)|
                    (ShapeType::Open, ShapeType::Open, ShapeType::Open, ShapeType::Open) => '.',

                    
                };

                if grid[y][x] != new_shape {
                    dbg!("New!", x, y, new_shape);
                    grid[y][x] = new_shape;
                    changed = true;
                }

            }
        }
        draw_grid(&grid);
    }

    draw_grid(&grid);


    let mut time = 0;
    for y in 0..grid.len() {
        for x in 0..grid[y].len() {
            let shape = grid[y][x];
                    let shape_time =            match shape {
                        '|' => 2,
                        '-' => 3,
                        'F' => 5,
                        '7' => 7,
                        'L' => 11,
                        'J' => 13,
                        _ => 0
                    };

                    let total_shape_time =  shape_time * (1 + x * 1000 + y);
                    time += total_shape_time;
        }
    }

    time.to_string()
}

pub fn part2(contents: String) -> String {
    contents.to_string()
}

fn draw_grid(grid: &[Vec<char>]) {
    for line in grid {
        println!("{}", line.iter().collect::<String>());
    }
    println!()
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
