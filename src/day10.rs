use std::collections::{BinaryHeap, HashMap, HashSet, VecDeque};

use itertools::Itertools;

enum Block {
    Crystal,
    Shelter,
    Path,
    Empty,
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct RobotPosition {
    x: usize,
    y: usize,
    region: usize,
    steps: usize,
    sheltered: bool,
    goal_distance: usize,
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct RobotRegion {
    robots: Vec<RobotPosition>,
    steps: usize,
    // debug_steps: Vec<usize>,
}

impl PartialOrd for RobotRegion {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        Some(self.cmp(other))
    }
}

impl RobotRegion {
    fn total_distance(&self) -> usize {
        let distance: usize = self.robots.iter().map(|r| r.goal_distance).sum();
        self.steps * self.robots.len() + distance
    }
}

impl Ord for RobotRegion {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        other.total_distance().cmp(&self.total_distance())
    }
}

pub fn part1(contents: String) -> String {
    let (robot_regions, _goals, grid) = parse(contents);

    // draw_grid(&grid, &robot_regions);

    let mut visited: HashSet<(usize, usize)> = HashSet::new();
    let mut queues: Vec<VecDeque<RobotPosition>> = Vec::new();
    for (region_id, robot_region) in robot_regions.iter().enumerate() {
        for r in robot_region.iter() {
            queues.push(VecDeque::from([RobotPosition {
                x: r.0,
                y: r.1,
                steps: 0,
                region: region_id,
                sheltered: false,
                // unused
                goal_distance: 0,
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

            for new_position in neighbors(&grid, &robot_position).into_iter().flatten() {
                if new_position.sheltered {
                    solved.push((robot_position.region, new_steps));
                    break 'robot_queue;
                }
                queue.push_back(new_position);
            }
        }
    }

    let grouped: usize = solved
        .into_iter()
        .chunk_by(|s| s.0)
        .into_iter()
        .map(|(r, chunked)| chunked.into_iter().map(|c| c.1).sum::<usize>())
        .product();

    grouped.to_string()
}

pub fn part2(contents: String) -> String {
    let (robot_regions, goals, grid) = parse(contents);

    let mut distance_map = HashMap::new();

    let mut distance_queue = VecDeque::new();
    for goal in goals {
        distance_queue.push_back((goal, 0));
    }

    while let Some((coord, distance)) = distance_queue.pop_front() {
        if distance_map.contains_key(&coord) {
            continue;
        }
        distance_map.insert(coord, distance);

        for new_position in neighbors(
            &grid,
            // hacky
            &RobotPosition {
                x: coord.0,
                y: coord.1,
                region: 0,
                steps: 0,
                sheltered: false,
                goal_distance: 0,
            },
        )
        .into_iter()
        .flatten()
        {
            distance_queue.push_back(((new_position.x, new_position.y), distance + 1));
        }
    }

    // draw_grid(&grid, &robot_regions.concat());

    let mut queues: Vec<BinaryHeap<RobotRegion>> = Vec::new();
    for (region_id, robot_region) in robot_regions.iter().enumerate() {
        let mut queue = BinaryHeap::new();
        let robots = robot_region
            .iter()
            .map(|&r| RobotPosition {
                x: r.0,
                y: r.1,
                steps: 0,
                region: region_id,
                sheltered: false,
                goal_distance: *distance_map.get(&r).unwrap(),
            })
            .collect();
        queue.push(RobotRegion {
            robots,
            steps: 0,
            // debug_steps: Vec::new(),
        });
        queues.push(queue);
    }

    // dbg!(&distance_map);

    // draw_grid(&grid, &vec![], Some(&distance_map));

    // panic!("yo");

    let mut solutions: HashMap<usize, usize> = HashMap::new();

    dbg!(&queues);

    for (region_i, mut queue) in queues.into_iter().enumerate() {
        let mut visited: HashSet<_> = HashSet::new();
        let mut depth = 0;

        'robot_queue: while let Some(robot_region) = queue.pop() {
            let coords: (Vec<_>, usize) = (
                robot_region
                    .robots
                    .iter()
                    .map(|robot_position| (robot_position.x, robot_position.y))
                    .collect(),
                robot_region.steps,
            );
            // dbg!(&coords);
            if visited.contains(&coords) {
                continue;
            }
            visited.insert(coords);

            if robot_region.steps > depth {
                depth = robot_region.steps;
                dbg!(depth);
            }


            if let Some(s) = solutions.get(&region_i) && robot_region.total_distance() > *s {
                continue;
            }
            // draw_grid(&grid, &robot_region.robots, None);
                

            // dbg!(robot_region.steps);
            // if robot_region.steps > 35 {
            //     draw_grid(&grid, &robot_region.robots, None);
            //     panic!("WHAT");
            // }


            let neighborhood: Vec<_> = robot_region
                .robots
                .iter()
                .map(|robot_position| (robot_position, neighbors(&grid, &robot_position)))
                .collect();

            // for position_i in [hardcoded[robot_region.steps]] {
            for position_i in 0..4 {
                let m: Vec<_> = (0..robot_region.robots.len())
                    .map(|robot_i| &neighborhood[robot_i].1[position_i])
                    .collect();
                let has_move = m.iter().any(|m| m.is_some());
                if !has_move {
                    continue;
                }
                let solved = m.iter().enumerate().all(|(i, m)| {
                    if let Some(m) = m {
                        m.sheltered
                    } else {
                        robot_region.robots[i].sheltered
                    }
                });

                // dbg!(solved, &m);
                if solved {
                    // dbg!(robot_region.debug_steps, position_i);
                    // draw_grid(&grid, &robot_region.robots, None);
                    
                    let new_steps = robot_region.steps + 1;
                    match solutions.entry(region_i) {
                        std::collections::hash_map::Entry::Occupied(mut occupied_entry) => {
                            if new_steps < *occupied_entry.get() {
                                occupied_entry.insert(new_steps);
                            } 
                            dbg!(&solutions);
                        },
                        std::collections::hash_map::Entry::Vacant(vacant_entry) => {
                            vacant_entry.insert(new_steps);
                            dbg!(&solutions);
                        },
                    }
                    // robot_region.steps + 1);
                    // solutions.push(m.into_iter().map(|m| m.as_ref().unwrap().steps).sum());
                    dbg!(&solutions);
                    // continue 'robot_queue;
                    break 'robot_queue;
                }
                let mut new_positions = Vec::new();
                for (r_i, new_position) in m.iter().enumerate() {
                    let new = match new_position {
                        Some(new) => {
                            let goal_distance = *distance_map.get(&(new.x, new.y)).unwrap();
                            RobotPosition {
                                goal_distance,
                                ..new.clone()
                            }
                        }
                        None => {
                            let r = &robot_region.robots[r_i];
                            RobotPosition {
                                steps: r.steps + 1,
                                ..r.clone()
                            }
                        }
                    };
                    new_positions.push(new);
                }
                // let mut debug_steps = robot_region.debug_steps.clone();
                // debug_steps.push(position_i);
                queue.push(RobotRegion {
                    robots: new_positions,
                    steps: robot_region.steps + 1,
                    // debug_steps,
                });
            }
        }
        // panic!("Out of moves!")
    }

    dbg!(&solutions);

    solutions.values().product::<usize>().to_string()
}

fn parse(
    contents: String,
) -> (
    Vec<Vec<(usize, usize)>>,
    Vec<(usize, usize)>,
    Vec<Vec<Block>>,
) {
    let mut robot_regions = Vec::new();
    let mut grid = Vec::new();
    let mut robot_region = Vec::new();
    let mut goals: Vec<(usize, usize)> = Vec::new();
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
                'S' => {
                    goals.push((x, y));
                    Block::Shelter
                }
                _ => panic!("unknown char"),
            };
            row.push(block);
        }
        grid.push(row);
    }
    robot_regions.push(robot_region);
    (robot_regions, goals, grid)
}

fn neighbors(grid: &[Vec<Block>], robot_position: &RobotPosition) -> Vec<Option<RobotPosition>> {
    let new_steps = robot_position.steps + 1;
    let mut new_positions = Vec::new();
    let rel_positions: [(isize, isize); 4] = [(0, 1), (0, -1), (1, 0), (-1, 0)];
    for (rel_x, rel_y) in rel_positions {
        let n_x = ((robot_position.x as isize) + rel_x) as usize;
        let n_y = ((robot_position.y as isize) + rel_y) as usize;
        let block = &grid[n_y][n_x];
        match block {
            Block::Crystal => {
                new_positions.push(None);
            }
            Block::Shelter => {
                new_positions.push(Some(RobotPosition {
                    x: n_x,
                    y: n_y,
                    steps: new_steps,
                    region: robot_position.region,
                    sheltered: true,
                    goal_distance: 0, // fix
                }));
            }
            Block::Path => {
                new_positions.push(Some(RobotPosition {
                    x: n_x,
                    y: n_y,
                    steps: new_steps,
                    region: robot_position.region,
                    sheltered: false,
                    goal_distance: 0, // fix
                }));
            }
            Block::Empty => todo!(),
        }
    }
    new_positions
}

fn draw_grid(
    grid: &[Vec<Block>],
    robots: &[RobotPosition],
    distance_map: Option<&HashMap<(usize, usize), usize>>,
) {
    for (y, row) in grid.iter().enumerate() {
        let row_s: String = row
            .iter()
            .enumerate()
            .map(|(x, row)| {
                if robots.iter().any(|r| r.x == x && r.y == y) {
                    '@'
                } else if let Some(distance) = distance_map.and_then(|d| d.get(&(x, y))) {
                    char::from_digit((distance % 10) as u32, 10).unwrap()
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
            "47145369600"
        );
    }
}
