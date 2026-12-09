#[derive(Debug, Clone, Copy)]
enum ShapeType {
    Connectable,
    Blocked,
    Open,
}

enum SelfShapeType {
    Single(char),
    Multi(Vec<char>),
    None,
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

                let (top, bottom, left, right) = neighbor_shapes(&grid, y, x);

                let new_shape = find_self_shape(top, bottom, left, right);

                if let SelfShapeType::Single(new_shape) = new_shape {
                    grid[y][x] = new_shape;
                    changed = true;
                }
            }
        }
        // draw_grid(&grid);
    }

    // draw_grid(&grid);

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

    time.to_string()
}

pub fn part2(contents: String) -> String {
    contents.to_string()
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
            unreachable!("Walled off")
        }
        (ShapeType::Blocked, _, ShapeType::Blocked, ShapeType::Blocked) => {
            unreachable!("Walled off")
        }
        (ShapeType::Blocked, ShapeType::Blocked, _, ShapeType::Blocked) => {
            unreachable!("Walled off")
        }
        (ShapeType::Blocked, ShapeType::Blocked, ShapeType::Blocked, _) => {
            unreachable!("Walled off")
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
        (ShapeType::Connectable, ShapeType::Blocked, ShapeType::Open, ShapeType::Open)
        | (ShapeType::Connectable, ShapeType::Open, ShapeType::Blocked, ShapeType::Open)
        | (ShapeType::Connectable, ShapeType::Open, ShapeType::Open, ShapeType::Blocked)
        | (ShapeType::Connectable, ShapeType::Open, ShapeType::Open, ShapeType::Open)
        | (ShapeType::Blocked, ShapeType::Connectable, ShapeType::Open, ShapeType::Open)
        | (ShapeType::Blocked, ShapeType::Open, ShapeType::Connectable, ShapeType::Open)
        | (ShapeType::Blocked, ShapeType::Open, ShapeType::Open, ShapeType::Open)
        | (ShapeType::Blocked, ShapeType::Open, ShapeType::Open, ShapeType::Connectable)
        | (ShapeType::Open, ShapeType::Connectable, ShapeType::Blocked, ShapeType::Open)
        | (ShapeType::Open, ShapeType::Connectable, ShapeType::Open, ShapeType::Blocked)
        | (ShapeType::Open, ShapeType::Connectable, ShapeType::Open, ShapeType::Open)
        | (ShapeType::Open, ShapeType::Blocked, ShapeType::Connectable, ShapeType::Open)
        | (ShapeType::Open, ShapeType::Blocked, ShapeType::Open, ShapeType::Connectable)
        | (ShapeType::Open, ShapeType::Blocked, ShapeType::Open, ShapeType::Open)
        | (ShapeType::Open, ShapeType::Open, ShapeType::Connectable, ShapeType::Blocked)
        | (ShapeType::Open, ShapeType::Open, ShapeType::Connectable, ShapeType::Open)
        | (ShapeType::Open, ShapeType::Open, ShapeType::Blocked, ShapeType::Connectable)
        | (ShapeType::Open, ShapeType::Open, ShapeType::Blocked, ShapeType::Open)
        | (ShapeType::Open, ShapeType::Open, ShapeType::Open, ShapeType::Connectable)
        | (ShapeType::Open, ShapeType::Open, ShapeType::Open, ShapeType::Blocked)
        | (ShapeType::Open, ShapeType::Open, ShapeType::Open, ShapeType::Open) => {
            SelfShapeType::None
        }
    }
}

#[allow(unused)]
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
