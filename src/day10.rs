use std::collections::{HashSet, VecDeque};

use itertools::Itertools;

enum Block {
    Crystal,
    Shelter,
    Path,
    Empty,
}

#[derive(Debug, Clone)]
struct RobotPosition {
    x: usize,
    y: usize,
    region: usize,
    steps: usize,
}

pub fn part1(contents: String) -> String {
    let mut robot_regions = Vec::new();
    let mut grid = Vec::new();
    let mut robot_region = Vec::new();
    for (y, line) in contents.lines().enumerate() {
        if line.is_empty() {
            robot_regions.push(robot_region);
            robot_region = Vec::new();
        }
        let mut row = Vec::new();
        for (x, c) in line.chars().enumerate() {
            let block = match c {
                '@' => {
                    robot_region.push((x, y));
                    Block::Path
                }
                '.' => Block::Path,
                '#' => Block::Crystal,
                ' ' => Block::Empty,
                'S' => Block::Shelter,
                _ => panic!("unknown char"),
            };
            row.push(block);
        }
        grid.push(row);
    }
    robot_regions.push(robot_region);

    draw_grid(&grid, &robot_regions);

    let mut visited: HashSet<(usize, usize)> = HashSet::new();
    let mut queues: Vec<VecDeque<RobotPosition>> = Vec::new();
    for (region_id, robot_region) in robot_regions.iter().enumerate() {
        for r in robot_region.iter() {
            queues.push(VecDeque::from([RobotPosition {
                x: r.0,
                y: r.1,
                steps: 0,
                region: region_id,
            }]));
        }
    }

    let mut solved = Vec::new();

    for mut queue in queues {
        'robot_queue: while let Some(robot_position) = queue.pop_front() {
            let coord = (robot_position.x, robot_position.y);
            if visited.contains(&coord) {
                continue;
            }
            visited.insert(coord);
            let new_steps = robot_position.steps + 1;
            let rel_positions: [(isize, isize); 4] = [(0, 1), (0, -1), (1, 0), (-1, 0)];
            for (rel_x, rel_y) in rel_positions {
                let n_x = ((robot_position.x as isize) + rel_x) as usize;
                let n_y = ((robot_position.y as isize) + rel_y) as usize;
                // dbg!(n_x, n_y);
                let block = &grid[n_y][n_x];
                match block {
                    Block::Crystal => {}
                    Block::Shelter => {
                        println!("Robot done! {:?}={}", (n_x, n_y), new_steps);
                        solved.push((robot_position.region, new_steps));
                        break 'robot_queue;
                    }
                    Block::Path => {
                        queue.push_back(RobotPosition {
                            x: n_x,
                            y: n_y,
                            steps: new_steps,
                            region: robot_position.region,
                        });
                    }
                    Block::Empty => todo!(),
                }
            }
        }
    }

    // dbg!(solved);

    let grouped: usize = solved
        .into_iter()
        .chunk_by(|s| s.0)
        .into_iter()
        .map(|(r, chunked)| chunked.into_iter().map(|c| c.1).sum::<usize>())
        .product();

    grouped.to_string()
}

fn draw_grid(grid: &[Vec<Block>], robots: &[Vec<(usize, usize)>]) {
    for (y, row) in grid.iter().enumerate() {
        let row_s: String = row
            .iter()
            .enumerate()
            .map(|(x, row)| {
                if robots.concat().contains(&(x, y)) {
                    '@'
                } else {
                    match row {
                        Block::Crystal => '#',
                        Block::Path => '.',
                        Block::Empty => ' ',
                        Block::Shelter => 'S',
                    }
                }
            })
            .collect();
        println!("{}", row_s)
    }
    println!()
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
        assert_eq!(
            part1(fs::read_to_string("./input/10/real.txt").unwrap()),
            ""
        );
    }

    #[test]
    fn test_part2() {
        assert_eq!(
            part2(fs::read_to_string("./input/10/real.txt").unwrap()),
            ""
        );
    }
}
