use std::collections::{HashMap, HashSet, VecDeque};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
enum Direction {
    Up,
    Down,
    Left,
    Right,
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
}

#[derive(Debug, Clone)]
struct MundaneMaze {
    connections: Vec<MundanePath>,
}

impl MundaneMaze {
    fn paths(&self, direction: &Direction) -> Vec<(Direction, u32)> {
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
            '?'
        }
    }
}

#[derive(Debug, Clone)]
struct MundanePath {
    path1: Direction,
    path2: Direction,
    steps: u32,
}

impl MundanePath {
    fn path(&self, direction: &Direction) -> Option<(Direction, u32)> {
        if &self.path1 == direction {
            Some((self.path2, self.steps))
        // } else if &self.path2 == direction {
        //     Some((self.path1, self.steps))
        } else {
            None
        }
    }
}

#[derive(Debug)]
struct RecursivePath {
    from: (usize, usize),
    to: (usize, usize),
    steps: u32,
}

pub fn part1(contents: String) -> String {
    // Room "T":

    // 92tt9
    // 2929t
    // TTt2T
    // ttt29
    // 99t9t

    // ##.##
    // ##..#
    // ..#..
    // #...#
    // ##.##

    // Room "t":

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

        let mundane_maze = mundane_directions(mundane);
        let maze_grid = mundane_to_maze_grid(mundane);
        // dbg!(&mundane_maze, &name, mundane_maze.symbol());
        mundane_map.insert(name, mundane_maze);

        draw_maze_grid(&maze_grid);

        let recursive_grid: Vec<Vec<char>> =
            recursive.lines().map(|l| l.chars().collect()).collect();
        recursive_map.insert(name, recursive_grid);
    }

    let big_t = recursive_map.get(&'T').unwrap();
    let rec_maze_grid: Vec<Vec<_>> = big_t
        .iter()
        .map(|row| {
            row.iter()
                .map(|c| mundane_map.get(c).cloned().unwrap())
                .collect()
        })
        .collect();
    draw_maze_grid(&rec_maze_grid);

    1.to_string()
}

fn draw_maze_grid(grid: &Vec<Vec<MundaneMaze>>) {
    for row in grid {
        let mut s = String::new();
        for maze in row {
            s.push(maze.symbol())
        }
        println!("{}", s);
    }
    println!();
    println!();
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
    let length = grid.len();

    let mut new_grid = Vec::new();
    for (y, row) in grid.iter().enumerate() {
        let mut new_row = Vec::new();
        for (x, reachable) in row.iter().enumerate() {
            let maze = if *reachable {
                let mut neighbors = Vec::new();
                let rel_positions: [(isize, isize); 4] = [(0, -1), (0, 1), (-1, 0), (1, 0)];
                for (direction, (rel_x, rel_y)) in rel_positions.into_iter().enumerate() {
                    let direction = Direction::from_i(direction);
                    let n_x = (x as isize) + rel_x;
                    let n_y = (y as isize) + rel_y;
                    if n_x < 0 || n_x >= length as isize {
                        neighbors.push(direction);
                        continue;
                    }
                    if n_y < 0 || n_y >= length as isize {
                        neighbors.push(direction);
                        continue;
                    }
                    let n_x = n_x as usize;
                    let n_y = n_y as usize;

                    if grid[n_y][n_x] {
                        neighbors.push(direction);
                    }
                }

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

fn mundane_directions(mundane: &str) -> MundaneMaze {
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
    let length = grid.len();
    // starting points
    let starts = [
        // up: 0
        (length / 2, 0),
        // down: 1
        (length / 2, length - 1),
        // left: 2
        (0, length / 2),
        // right: 3
        (length - 1, length / 2),
    ];
    let mut connections = Vec::new();
    for (start_i, start) in starts.iter().cloned().enumerate() {
        let mut queue = vec![(start, 0u32)];
        let mut visited = HashSet::new();
        while let Some((pos, steps)) = queue.pop() {
            if visited.contains(&pos) {
                continue;
            }
            // draw_mundane_grid(&grid, pos);
            if let Some(start2_i) = starts.iter().position(|s| *s == pos)
                && (start2_i != start_i)
            {
                connections.push(((start_i, start2_i), steps));
            }
            visited.insert(pos);
            let (x, y) = pos;
            let rel_positions: [(isize, isize); 4] = [(0, 1), (0, -1), (1, 0), (-1, 0)];
            for (rel_x, rel_y) in rel_positions {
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
                if grid[n_y][n_x] {
                    queue.push(((n_x, n_y), steps + 1));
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
