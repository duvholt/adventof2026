use std::{
    collections::{HashMap, HashSet, VecDeque},
    fmt::Display,
};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
enum Direction {
    Up,
    Down,
    Left,
    Right,
}

impl Display for Direction {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let arrow = match self {
            Direction::Up => '↑',
            Direction::Down => '↓',
            Direction::Left => '←',
            Direction::Right => '→',
        };
        write!(f, "{}", arrow)
    }
}

impl Direction {
    fn from_i(i: usize) -> Self {
        match i {
            0 => Direction::Up,
            1 => Direction::Down,
            2 => Direction::Left,
            3 => Direction::Right,
            _ => unreachable!(),
        }
    }

    fn rel_position(&self) -> (isize, isize) {
        match self {
            Direction::Up => (0, -1),
            Direction::Down => (0, 1),
            Direction::Left => (-1, 0),
            Direction::Right => (1, 0),
        }
    }

    fn opposite(&self) -> Self {
        match self {
            Direction::Up => Direction::Down,
            Direction::Down => Direction::Up,
            Direction::Left => Direction::Right,
            Direction::Right => Direction::Left,
        }
    }
}

#[derive(Debug, Clone)]
struct MundaneMaze {
    connections: Vec<MundanePath>,
}

impl MundaneMaze {
    fn paths(&self, direction: &Direction) -> Vec<(Direction, u64)> {
        self.connections
            .iter()
            .filter_map(|c| c.path(direction))
            .collect()
    }

    fn symbol(&self) -> char {
        let up_connections: HashSet<Direction> = self
            .paths(&Direction::Up)
            .into_iter()
            .map(|c| c.0)
            .collect();
        let down_connections: HashSet<Direction> = self
            .paths(&Direction::Down)
            .into_iter()
            .map(|c| c.0)
            .collect();
        let left_connections: HashSet<Direction> = self
            .paths(&Direction::Left)
            .into_iter()
            .map(|c| c.0)
            .collect();
        if up_connections == HashSet::from([Direction::Right])
            && down_connections == HashSet::from([Direction::Left])
        {
            '╄'
        } else if up_connections == HashSet::from([Direction::Left])
            && down_connections == HashSet::from([Direction::Right])
        {
            '╃'
        } else if up_connections
            == HashSet::from([Direction::Down, Direction::Left, Direction::Right])
        {
            '┼'
        } else if up_connections == HashSet::from([Direction::Left, Direction::Right]) {
            '┴'
        } else if up_connections == HashSet::from([Direction::Down, Direction::Right]) {
            '├'
        } else if up_connections == HashSet::from([Direction::Down, Direction::Left]) {
            '┤'
        } else if up_connections == HashSet::from([Direction::Down]) {
            '│'
        } else if up_connections == HashSet::from([Direction::Left]) {
            '┘'
        } else if up_connections == HashSet::from([Direction::Right]) {
            '└'
        } else if down_connections == HashSet::from([Direction::Left, Direction::Right]) {
            '┬'
        } else if down_connections == HashSet::from([Direction::Right]) {
            '┌'
        } else if down_connections == HashSet::from([Direction::Left]) {
            '┐'
        } else if left_connections == HashSet::from([Direction::Right]) {
            '─'
        } else if self.connections.is_empty() {
            '■'
        } else {
            dbg!(&self.connections);
            '?'
        }
    }
}

#[derive(Debug, Clone)]
struct MundanePath {
    path1: Direction,
    path2: Direction,
    steps: u64,
}

impl MundanePath {
    fn path(&self, direction: &Direction) -> Option<(Direction, u64)> {
        if &self.path1 == direction {
            Some((self.path2, self.steps))
        // } else if &self.path2 == direction {
        //     Some((self.path1, self.steps))
        } else {
            None
        }
    }
}

pub fn part1(contents: String) -> String {
    let mut mundane_map = HashMap::new();
    let mut recursive_map = HashMap::new();

    for room_group in contents.split("\n\n\n") {
        let mut parts = room_group.split("\n\n");
        let name = parts
            .next()
            .unwrap()
            .strip_prefix("Room \"")
            .unwrap()
            .strip_suffix("\":")
            .unwrap()
            .chars()
            .next()
            .unwrap();
        let recursive = parts.next().unwrap();
        let mundane = parts.next().unwrap();

        // let mundane_maze = mundane_directions(mundane);
        let maze_grid = mundane_to_maze_grid(mundane);
        draw_maze_grid(&maze_grid, None);
        let collapsed = collapse_recursion(&maze_grid);
        dbg!(&collapsed, &name, collapsed.symbol());
        mundane_map.insert(name, collapsed);

        let recursive_grid: Vec<Vec<char>> =
            recursive.lines().map(|l| l.chars().collect()).collect();
        recursive_map.insert(name, recursive_grid);
    }

    for rec in 1..=8 {
        let mut new_mundane_map = HashMap::new();
        for rec_c in recursive_map.keys() {
            println!("[{}] Checking {}", rec, rec_c);
            // char_grid = 92tt9
            let char_grid = recursive_map.get(rec_c).unwrap();
            // rec_maze_grid = directions in char grid
            // want:
            let rec_maze_grid: Vec<Vec<_>> = char_grid
                .iter()
                .map(|row| {
                    row.iter()
                        .map(|c| mundane_map.get(c).cloned().unwrap())
                        .collect()
                })
                .collect();

            draw_maze_grid(&rec_maze_grid, None);
            let collapsed = collapse_recursion(&rec_maze_grid);

            // dbg!(&rec_maze_grid, &collapsed);
            println!("Rec collapsed {}={}", rec_c, collapsed.symbol());

            new_mundane_map.insert(*rec_c, collapsed);
        }
        mundane_map = new_mundane_map;
    }

    let char_grid = recursive_map.get(&'T').unwrap();
    let rec_maze_grid: Vec<Vec<_>> = char_grid
        .iter()
        .map(|row| {
            row.iter()
                .map(|c| mundane_map.get(c).cloned().unwrap())
                .collect()
        })
        .collect();

    draw_maze_grid(&rec_maze_grid, None);
    let collapsed = collapse_recursion(&rec_maze_grid);

    dbg!(collapsed.paths(&Direction::Right));

    // dbg!(&collapsed.paths(&Direction::Left).first().unwrap().1 - 1);

    // for _ in 0..8 {

    //     let mut new_grid: Vec<Vec<_>> = char_grid
    //     .iter()
    //     .map(|row| {
    //         row.iter()
    //             .map(|c| mundane_map.get(c).cloned().unwrap())
    //             .collect()
    //     })
    //     .collect();
    // }

    // draw_maze_grid(&rec_maze_grid);

    (collapsed.paths(&Direction::Left).first().unwrap().1 - 1).to_string()
}

fn mundane_to_maze_grid(mundane: &str) -> Vec<Vec<MundaneMaze>> {
    let grid: Vec<Vec<_>> = mundane
        .lines()
        .map(|l| {
            l.chars()
                .map(|c| match c {
                    '#' => false,
                    '.' => true,
                    _ => unreachable!(),
                })
                .collect()
        })
        .collect();

    let mut new_grid = Vec::new();
    for (y, row) in grid.iter().enumerate() {
        let mut new_row = Vec::new();
        for (x, reachable) in row.iter().enumerate() {
            let maze = if *reachable {
                let neighbors = [
                    Direction::Up,
                    Direction::Down,
                    Direction::Left,
                    Direction::Right,
                ];
                let mut connections = Vec::new();
                for n1 in neighbors.iter() {
                    for n2 in neighbors.iter() {
                        if n1 == n2 {
                            continue;
                        }
                        connections.push(MundanePath {
                            path1: *n1,
                            path2: *n2,
                            steps: 1,
                        })
                    }
                }

                MundaneMaze { connections }
            } else {
                MundaneMaze {
                    connections: Vec::new(),
                }
            };
            new_row.push(maze);
        }
        new_grid.push(new_row);
    }

    new_grid
}

fn collapse_recursion(grid: &Vec<Vec<MundaneMaze>>) -> MundaneMaze {
    let length = grid.len();
    // starting points (direction entered)
    let starts = [
        // up: 0
        ((length / 2, 0), Direction::Down),
        // down: 1
        ((length / 2, length - 1), Direction::Up),
        // left: 2
        ((0, length / 2), Direction::Right),
        // right: 3
        ((length - 1, length / 2), Direction::Left),
    ];
    let mut connections = Vec::new();
    for (start_i, start) in starts.iter().cloned().enumerate() {
        // todo: bfs/dijkstra
        let mut queue = vec![(start, 0)];
        let mut visited = HashSet::new();
        while let Some((direction_pos, steps)) = queue.pop() {
            if visited.contains(&direction_pos) {
                continue;
            }

            let ((x, y), from_direction) = direction_pos;

            // draw_maze_grid(grid, Some(direction_pos.0));
            if let Some(start2_i) = starts.iter().position(|s| s.0 == direction_pos.0)
                && (start2_i != start_i)
            {
                let goal_pos = &starts[start2_i];
                let goal_maze = &grid[goal_pos.0.1][goal_pos.0.0];
                let paths = goal_maze.paths(&direction_pos.1.opposite());
                if let Some(path) = paths
                    .iter()
                    .find(|(path_direction, _path_steps)| path_direction.opposite() == goal_pos.1)
                {
                    connections.push(((start_i, start2_i), steps + path.1));
                    // println!("Goal found {},{}", x, y);
                    continue;
                }
                // TODO: check direction
            }
            visited.insert(direction_pos);

            let maze = &grid[y][x];

            let directions = maze.paths(&from_direction.opposite());
            // if start_i == 2 {
            //     println!(
            //         "Coming from {}, checking {}",
            //         from_direction,
            //         from_direction.opposite()
            //     );
            //     println!(
            //         "{},{}->{} ={}",
            //         x,
            //         y,
            //         from_direction.opposite(),
            //         maze.symbol()
            //     );
            //     dbg!(&directions);
            // }
            for (direction, path_steps) in directions {
                // println!("Direction! {},{}->{:?}", x, y, direction);
                let (rel_x, rel_y) = direction.rel_position();
                let n_x = (x as isize) + rel_x;
                let n_y = (y as isize) + rel_y;
                if n_x < 0 || n_x >= length as isize {
                    continue;
                }
                if n_y < 0 || n_y >= length as isize {
                    continue;
                }
                let n_x = n_x as usize;
                let n_y = n_y as usize;

                let other_maze = &grid[n_y][n_x];
                let to_direction = direction.opposite();
                if !other_maze.paths(&to_direction).is_empty() {
                    queue.push((((n_x, n_y), direction), steps + path_steps));
                }
            }
        }
    }
    // dbg!(connections);
    let connections = connections
        .into_iter()
        .map(|((from, to), steps)| MundanePath {
            path1: Direction::from_i(from),
            path2: Direction::from_i(to),
            steps,
        })
        .collect();
    MundaneMaze { connections }
}

#[allow(unused)]
fn draw_mundane_grid(grid: &[Vec<bool>], pos: (usize, usize)) {
    for y in 0..grid.len() {
        let mut s = String::new();
        for x in 0..grid[0].len() {
            let c = if (x, y) == pos {
                '@'
            } else if grid[y][x] {
                '.'
            } else {
                '#'
            };
            s.push(c);
        }
        println!("{}", s);
    }
    println!();
    println!();
}

fn draw_maze_grid(grid: &Vec<Vec<MundaneMaze>>, pos: Option<(usize, usize)>) {
    for (y, row) in grid.into_iter().enumerate() {
        let mut s = String::new();
        for (x, maze) in row.into_iter().enumerate() {
            s.push(if Some((x, y)) == pos {
                '@'
            } else {
                maze.symbol()
            })
        }
        println!("{}", s);
    }
    println!();
    println!();
}

#[allow(unused)]
fn draw_recursive_grid(grid: &[Vec<bool>], pos: (usize, usize)) {
    for y in 0..grid.len() {
        let mut s = String::new();
        for x in 0..grid[0].len() {
            let c = if (x, y) == pos {
                '@'
            } else if grid[y][x] {
                '.'
            } else {
                '#'
            };
            s.push(c);
        }
        println!("{}", s);
    }
    println!();
    println!();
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
            part1(fs::read_to_string("./input/12/real.txt").unwrap()),
            ""
        );
    }

    #[test]
    fn test_part2() {
        assert_eq!(
            part2(fs::read_to_string("./input/12/real.txt").unwrap()),
            ""
        );
    }
}
