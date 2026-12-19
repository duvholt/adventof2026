use std::{
    collections::{HashMap, HashSet, VecDeque},
    fmt::Display,
    hash::Hash,
    sync::LazyLock,
};

use itertools::Itertools;

use crate::day9::SolvedStatus::Incomplete;

#[derive(Debug, PartialEq, Eq, Clone, Copy, Hash)]
enum Direction {
    Up,
    Down,
    Left,
    Right,
}

impl Direction {
    fn char(&self) -> char {
        match self {
            Direction::Up => '↑',
            Direction::Down => '↓',
            Direction::Left => '←',
            Direction::Right => '→',
        }
    }
}

impl Direction {
    fn relative_direction(&self) -> (isize, isize) {
        match self {
            Direction::Up => (0, -1),
            Direction::Down => (0, 1),
            Direction::Left => (-1, 0),
            Direction::Right => (1, 0),
        }
    }

    fn opposite(&self) -> Direction {
        match self {
            Direction::Up => Direction::Down,
            Direction::Down => Direction::Up,
            Direction::Left => Direction::Right,
            Direction::Right => Direction::Left,
        }
    }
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

#[derive(Clone, Debug, Copy, PartialEq, Eq, Hash)]
struct Shape(char);

static UP_CONNECT: LazyLock<HashSet<Shape>> =
    LazyLock::new(|| HashSet::from([Shape('|'), Shape('F'), Shape('7')]));
static DOWN_CONNECT: LazyLock<HashSet<Shape>> =
    LazyLock::new(|| HashSet::from([Shape('|'), Shape('J'), Shape('L')]));
static LEFT_CONNECT: LazyLock<HashSet<Shape>> =
    LazyLock::new(|| HashSet::from([Shape('-'), Shape('F'), Shape('L')]));
static RIGHT_CONNECT: LazyLock<HashSet<Shape>> =
    LazyLock::new(|| HashSet::from([Shape('-'), Shape('J'), Shape('7')]));

static UP_BLOCKED: LazyLock<HashSet<Shape>> =
    LazyLock::new(|| HashSet::from([Shape('-'), Shape('J'), Shape('L'), Shape('#')]));
static DOWN_BLOCKED: LazyLock<HashSet<Shape>> =
    LazyLock::new(|| HashSet::from([Shape('-'), Shape('F'), Shape('7'), Shape('#')]));
static LEFT_BLOCKED: LazyLock<HashSet<Shape>> =
    LazyLock::new(|| HashSet::from([Shape('|'), Shape('7'), Shape('J'), Shape('#')]));
static RIGHT_BLOCKED: LazyLock<HashSet<Shape>> =
    LazyLock::new(|| HashSet::from([Shape('|'), Shape('L'), Shape('F'), Shape('#')]));

impl Shape {
    fn possible_neighbor_shapes(&self, relative_to_self: &Direction) -> &HashSet<Shape> {
        // let none = Vec::new();
        match relative_to_self {
            Direction::Up => match &self.0 {
                'J' | 'L' | '|' => &UP_CONNECT,
                _ => &UP_BLOCKED,
            },
            Direction::Down => match &self.0 {
                '7' | 'F' | '|' => &DOWN_CONNECT,
                _ => &DOWN_BLOCKED,
            },
            Direction::Left => match &self.0 {
                'J' | '7' | '-' => &LEFT_CONNECT,
                _ => &LEFT_BLOCKED,
            },
            Direction::Right => match &self.0 {
                'F' | 'L' | '-' => &RIGHT_CONNECT,
                _ => &RIGHT_BLOCKED,
            },
        }
    }

    fn possible_directions(&self) -> Vec<Direction> {
        let up = Direction::Up;
        let down = Direction::Down;
        let left = Direction::Left;
        let right = Direction::Right;
        match &self.0 {
            '#' => Vec::new(),
            '|' => vec![up, down],
            '-' => vec![left, right],
            'F' => vec![right, down],
            '7' => vec![left, down],
            'L' => vec![up, right],
            'J' => vec![up, left],
            '.' => vec![up, left, right, down],
            _ => unreachable!(),
        }
    }

    fn possible_neighbors(&self) -> Vec<(isize, isize, Direction)> {
        let up = (0, -1, Direction::Up);
        let down = (0, 1, Direction::Down);
        let left = (-1, 0, Direction::Left);
        let right = (1, 0, Direction::Right);
        match &self.0 {
            '#' => Vec::new(),
            '|' => vec![up, down],
            '-' => vec![left, right],
            'F' => vec![right, down],
            '7' => vec![left, down],
            'L' => vec![up, right],
            'J' => vec![up, left],
            _ => unreachable!(),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum ShapeType {
    Connectable,
    Blocked,
    Open,
}

#[derive(Clone, Debug)]
enum SelfShapeType {
    Single(Shape),
    Multi(Vec<Shape>),
    Impossible,
}

struct Node {
    edges: Vec<((usize, usize), Direction)>,
}

impl Node {
    fn char(&self) -> char {
        let directions: HashSet<Direction> = self.edges.iter().map(|e| e.1).collect();
        if directions.is_empty() {
            return '#';
        }
        if directions.len() == 2 {
            if directions.contains(&Direction::Up) {
                if directions.contains(&Direction::Down) {
                    '|'
                } else if directions.contains(&Direction::Left) {
                    'J'
                } else if directions.contains(&Direction::Right) {
                    'L'
                } else {
                    '?'
                }
            } else if directions.contains(&Direction::Down) {
                if directions.contains(&Direction::Left) {
                    '7'
                } else if directions.contains(&Direction::Right) {
                    'F'
                } else {
                    '?'
                }
            } else if directions.contains(&Direction::Left) {
                if directions.contains(&Direction::Right) {
                    '-'
                } else {
                    '?'
                }
            } else {
                '?'
            }
        } else {
            '.'
        }
    }
}

pub fn part1(contents: String) -> String {
    let mut grid = parse(contents);

    // fill_possible(&mut grid);
    // draw_grid(&grid);

    let time = calc_time(grid);

    time.to_string()
}

pub fn part2(contents: String) -> String {
    let mut char_grid = parse(contents);

    fill_possible(&mut char_grid);

    let mut grid = Vec::with_capacity(char_grid.len());
    for (y, row) in char_grid.iter().enumerate() {
        let mut new_row = Vec::with_capacity(row.len());
        for (x, shape) in row.iter().enumerate() {
            let shape = Shape(*shape);
            let mut neighbors = Vec::new();
            for direction in shape.possible_directions() {
                let (rel_x, rel_y) = direction.relative_direction();
                let n_x = (x as isize) + rel_x;
                let n_y = (y as isize) + rel_y;
                if n_x < 0 || n_x >= char_grid[y].len() as isize {
                    continue;
                }
                if n_y < 0 || n_y >= char_grid.len() as isize {
                    continue;
                }
                let n_x = n_x as usize;
                let n_y = n_y as usize;
                let neigh_char = Shape(char_grid[n_y][n_x]);

                if neigh_char
                    .possible_directions()
                    .contains(&direction.opposite())
                {
                    neighbors.push(((n_x, n_y), direction));
                }
            }

            new_row.push(Node { edges: neighbors });
        }
        grid.push(new_row);
    }

    draw_node_grid(&grid, &[]);

    let mut visited = HashSet::new();
    visited.insert((0, 0));
    let mut path = vec![];
    let goal = grid
        .iter()
        .flatten()
        .filter(|n| !n.edges.is_empty())
        .count();
    let mut iter = 0;
    let solution = backtrack_new(&grid, goal, &mut visited, (0, 0), &mut path, &mut iter).unwrap();

    draw_node_grid(&grid, &solution);

    let path_map = path_to_map(&solution);
    let mut solution_char_grid = Vec::new();
    for y in 0..grid.len() {
        let mut row = Vec::new();
        for x in 0..grid[0].len() {
            let node = &grid[y][x];
            if node.edges.is_empty() {
                row.push('#');
                continue;
            }
            let pos = (x, y);
            let node_dir = path_map.get(&(x, y)).unwrap();
            for (neighbor_pos, edge_direction) in &node.edges {
                let neighbor_dir = path_map.get(neighbor_pos).unwrap();
                if *edge_direction == neighbor_dir.opposite() {
                    let char = match (node_dir, edge_direction) {
                        (Direction::Up, Direction::Up) => '|',
                        (Direction::Up, Direction::Down) => '|',
                        (Direction::Down, Direction::Up) => '|',
                        (Direction::Down, Direction::Down) => '|',
                        (Direction::Up, Direction::Left) => 'J',
                        (Direction::Left, Direction::Up) => 'J',
                        (Direction::Up, Direction::Right) => 'L',
                        (Direction::Right, Direction::Up) => 'L',
                        (Direction::Down, Direction::Left) => '7',
                        (Direction::Left, Direction::Down) => '7',
                        (Direction::Down, Direction::Right) => 'F',
                        (Direction::Right, Direction::Down) => 'F',
                        (Direction::Left, Direction::Left) => '-',
                        (Direction::Right, Direction::Left) => '-',
                        (Direction::Left, Direction::Right) => '-',
                        (Direction::Right, Direction::Right) => '-',
                    };
                    row.push(char);
                    break;
                }
            }
        }
        solution_char_grid.push(row);
    }

    draw_grid(&solution_char_grid);

    let time = calc_time(solution_char_grid);

    time.to_string()
}

fn backtrack_new(
    grid: &[Vec<Node>],
    goal_count: usize,
    visited: &mut HashSet<(usize, usize)>,
    current: (usize, usize),
    solution: &mut Vec<Direction>,
    iter: &mut usize,
) -> Option<Vec<Direction>> {
    if iter.is_multiple_of(10000) {
        // println!("Visiting {:?}: path: {:?}", current, solution);
        draw_node_grid(grid, solution);
    }
    *iter += 1;
    let (x, y) = current;
    let current_node = &grid[y][x];
    let start: (usize, usize) = (0, 0);
    if visited.len() == goal_count {
        if let Some((_, direction)) = current_node.edges.iter().find(|(e, _)| *e == start) {
            solution.push(*direction);
            return Some(solution.clone());
        } else {
            println!("Completed, but not close to goal");
            draw_node_grid(grid, solution);
            return None;
        }
    }
    let mut unvisited_neighbors: Vec<_> = current_node
        .edges
        .iter()
        .filter_map(|(edge, direction)| {
            if visited.contains(edge) {
                None
            } else {
                let neighbour_edges = grid[edge.1][edge.0]
                    .edges
                    .iter()
                    .filter(|(e, _)| !visited.contains(e))
                    .count();
                Some((*edge, *direction, neighbour_edges))
            }
        })
        .collect();
    // Warnsdorff's rule
    unvisited_neighbors.sort_unstable_by_key(|(_, _, edges)| *edges);
    let forced: Vec<_> = unvisited_neighbors
        .iter()
        .filter(|&(p, _, c)| *c == 1)
        .copied()
        .collect();
    if forced.len() > 1 && current != (0, 0) {
        // multiple neighbors which need to be connected
        // println!("Invalid neighbors {},{}!: {:?}", x, y, forced);
        // draw_node_grid(grid, solution);
        return None;
    }
    let neighbors = if !forced.is_empty() {
        forced
    } else {
        unvisited_neighbors
    };
    for (neighbor, direction, _) in neighbors {
        // if visited.contains(&neighbor) {
        //     continue;
        // }
        if !can_reach_all_nodes(&grid, visited.clone(), neighbor, goal_count) {
            return None;
        }
        visited.insert(neighbor);
        solution.push(direction);

        if let Some(sol) = backtrack_new(grid, goal_count, visited, neighbor, solution, iter) {
            return Some(sol);
        }
        solution.pop();
        visited.remove(&neighbor);
    }
    None
}

fn can_reach_all_nodes(
    grid: &&[Vec<Node>],
    mut visited: HashSet<(usize, usize)>,
    current: (usize, usize),
    goal_count: usize,
) -> bool {
    let mut queue = vec![current];
    while let Some(item) = queue.pop() {
        let (x, y) = item;
        if visited.contains(&item) {
            continue;
        }
        visited.insert(item);
        if visited.len() == goal_count {
            return true;
        }
        let node = &grid[y][x];
        for (n, _) in &node.edges {
            queue.push(*n);
        }
    }
    false
}

pub fn part2_old(contents: String) -> String {
    let char_grid = parse(contents);

    let mut grid = Vec::with_capacity(char_grid.len());
    for (y, row) in char_grid.iter().enumerate() {
        let mut new_row = Vec::with_capacity(row.len());
        for (x, shape) in row.iter().enumerate() {
            let shapes = vec![
                Shape('|'),
                Shape('-'),
                Shape('F'),
                Shape('7'),
                Shape('L'),
                Shape('J'),
                Shape('#'),
            ];
            new_row.push(SelfShapeType::Multi(shapes));
        }
        grid.push(new_row);
    }

    for (y, row) in char_grid.iter().enumerate() {
        for (x, shape) in row.iter().enumerate() {
            let shape = &mut grid[y][x];
            if let SelfShapeType::Multi(shapes) = shape {
                if y == 0 {
                    let invalid = ['|', 'L', 'J'];
                    shapes.retain(|s| !invalid.contains(&s.0));
                }

                if y + 1 == char_grid.len() {
                    let invalid = ['F', '7', '|'];
                    shapes.retain(|s| !invalid.contains(&s.0));
                }

                if x == 0 {
                    let invalid = ['J', '7', '-'];
                    shapes.retain(|s| !invalid.contains(&s.0));
                }

                if x + 1 == char_grid[0].len() {
                    let invalid = ['F', 'L', '-'];
                    shapes.retain(|s| !invalid.contains(&s.0));
                }
                if shapes.len() == 1 {
                    let single_shape = shapes[0];
                    grid[y][x] = SelfShapeType::Single(single_shape);
                    if !set_shape_and_cascade(&mut grid, x, y, single_shape) {
                        panic!("Cascaded too much!");
                    }
                }
            }
        }
    }

    draw_calced_grid(&grid);

    let mut blocked = 0;

    for y in 0..char_grid.len() {
        for x in 0..char_grid[y].len() {
            let shape = &char_grid[y][x];
            if *shape == '#' {
                blocked += 1;
            } else if *shape == '.' {
                match &mut grid[y][x] {
                    SelfShapeType::Single(shape) => {}
                    SelfShapeType::Multi(shapes) => {
                        shapes.retain(|s| s.0 != '#');
                        if shapes.len() == 1 {
                            grid[y][x] = SelfShapeType::Single(shapes[0]);
                        }
                    }
                    SelfShapeType::Impossible => {}
                }
                continue;
            }
            let shape = Shape(*shape);
            grid[y][x] = SelfShapeType::Single(shape);
            println!("Inserted new shape {},{}={:?}", x, y, shape.0);
            if !set_shape_and_cascade(&mut grid, x, y, shape) {
                panic!("Cascaded too much!");
            }
        }
    }

    draw_calced_grid(&grid);

    // dbg!(&pre_calced_grid);

    // let mut iter = 0;
    // let mut cycle = vec![(0, 0)];
    // let solved_grid = backtrack_(pre_calced_grid, 0, 0, &mut iter, cycle).unwrap();

    let mut iter = 0;
    let solved_grid = backtrack_cycle(grid, &mut iter, (0, 0), None, 0, blocked).unwrap();

    draw_calced_grid(&solved_grid);

    // draw_grid(&solved_grid);

    // let time = calc_time(solved_grid);

    1.to_string()
}

fn set_shape_and_cascade(
    grid: &mut Vec<Vec<SelfShapeType>>,
    x: usize,
    y: usize,
    shape: Shape,
) -> bool {
    // println!("Cascading {},{}={}", x, y, shape.0);
    // draw_calced_grid(&grid);
    let rel_pos = [
        (0, -1, Direction::Up),
        (0, 1, Direction::Down),
        (-1, 0, Direction::Left),
        (1, 0, Direction::Right),
    ];
    for (rel_x, rel_y, direction) in rel_pos {
        let n_x = (x as i32) + rel_x;
        let n_y = (y as i32) + rel_y;
        if n_x < 0 || n_x >= grid[y].len() as i32 {
            continue;
        }
        if n_y < 0 || n_y >= grid.len() as i32 {
            continue;
        }
        let possible_shapes = shape.possible_neighbor_shapes(&direction);
        let n_x = n_x as usize;
        let n_y = n_y as usize;
        let other_shape = &mut grid[n_y][n_x];
        match other_shape {
            SelfShapeType::Single(other_shape) => {
                if possible_shapes.contains(other_shape) {
                    continue;
                } else {
                    // println!(
                    //     "{},{}: has {}, wanted {:?}",
                    //     n_x, n_y, shape.0, possible_shapes
                    // );
                    // println!("Invalid single shape found!");
                    return false;
                }
            }
            SelfShapeType::Multi(other_shapes) => {
                let orig_shapes = other_shapes.clone();
                other_shapes.retain(|s| possible_shapes.contains(s));
                if other_shapes.len() < orig_shapes.len() && n_x == 60 && n_y == 4 {
                    println!(
                        "[{},{}={:?} {}] {},{}: reduced from {:?} to {:?}. Possible: {:?}",
                        x,
                        y,
                        shape,
                        direction,
                        n_x,
                        n_y,
                        orig_shapes,
                        other_shapes,
                        possible_shapes
                    );
                }
                if other_shapes.is_empty() {
                    // println!(
                    //     "{},{}: has possible {:?}, wanted {:?}",
                    //     n_x, n_y, orig_shapes, possible_shapes
                    // );
                    // println!("Invalid multi shape found!");
                    return false;
                } else if other_shapes.len() == 1 {
                    let single_shape = other_shapes[0];
                    *other_shape = SelfShapeType::Single(single_shape);
                    if set_shape_and_cascade(grid, n_x, n_y, single_shape) {
                        continue;
                    } else {
                        return false;
                    }
                }
            }
            SelfShapeType::Impossible => {
                // println!("Impossible state");
                return false;
            }
        }
    }
    true
}

fn backtrack_cycle(
    grid: Vec<Vec<SelfShapeType>>,
    iter: &mut usize,
    mut item: (usize, usize),
    mut prev: Option<(usize, usize)>,
    mut cycle_length: usize,
    blocked: usize,
) -> Option<Vec<Vec<SelfShapeType>>> {
    loop {
        let (x, y) = item;
        // draw_calced_grid(&grid);
        if item == (0, 0) && cycle_length > 1 {
            if cycle_length + blocked == grid.len() * grid[0].len() {
                return Some(grid);
            }
            // println!("Unable to find a solution");
            // draw_grid(grid);
            // println!("Invalid loop {},{} len={}", x, y, cycle.len());
            return None;
        }
        cycle_length += 1;
        *iter += 1;
        if iter.is_multiple_of(100000) {
            draw_calced_grid(&grid);
        }

        let shape = &grid[item.1][item.0];
        // println!(
        //     "Visiting {},{}={:?}. Cycle length = {}",
        //     x,
        //     y,
        //     shape,
        //     cycle.len()
        // );
        match shape {
            SelfShapeType::Single(shape) => {
                let next = find_next(prev, shape, item).unwrap();
                prev = Some(item);
                item = next;
            }
            SelfShapeType::Multi(shapes) => {
                for shape in shapes {
                    // println!("Testing out multi {},{}={:?}", x, y, shape);
                    let mut grid = grid.clone();
                    grid[y][x] = SelfShapeType::Single(*shape);
                    if set_shape_and_cascade(&mut grid, x, y, *shape) {
                        let next = find_next(prev, shape, item).unwrap();
                        if let Some(sol) =
                            backtrack_cycle(grid, iter, next, Some(item), cycle_length, blocked)
                        {
                            return Some(sol);
                        }
                    }
                }
                // println!("Multi failed {},{} {:?}", x, y, shapes);
                return None;
            }
            SelfShapeType::Impossible => return None,
        }
    }
}

fn find_next(
    prev: Option<(usize, usize)>,
    shape: &Shape,
    item: (usize, usize),
) -> Option<(usize, usize)> {
    let neighbors = shape.possible_neighbors();
    if neighbors.len() > 2 {
        unreachable!("should never have more than two neighbors");
    }

    shape
        .possible_neighbors()
        .into_iter()
        .find_map(|(rel_x, rel_y, _)| {
            let n_x = (item.0 as isize) + rel_x;
            let n_y = (item.1 as isize) + rel_y;
            let next = (n_x as usize, n_y as usize);
            if Some(next) == prev { None } else { Some(next) }
        })
}

fn backtrack(
    grid: Vec<Vec<SelfShapeType>>,
    mut x: usize,
    mut y: usize,
    iter: &mut usize,
    mut cycle: Vec<(usize, usize)>,
) -> Option<Vec<Vec<SelfShapeType>>> {
    while y < grid.len() {
        match is_solved(&grid, &mut cycle) {
            SolvedStatus::Solved => {
                break;
            }
            SolvedStatus::IncompleteLoop => {
                return None;
            }
            Incomplete => {}
            SolvedStatus::Invalid => {
                return None;
            }
        }

        *iter += 1;
        if iter.is_multiple_of(100_000) {
            draw_calced_grid(&grid);
        }

        let mut new_x = x + 1;
        let mut new_y = y;
        if new_x >= grid[0].len() {
            new_y += 1;
            new_x = 0;
        }

        let shape = &grid[y][x];

        match shape {
            SelfShapeType::Single(shape) => {}
            SelfShapeType::Multi(shapes) => {
                for shape in shapes {
                    let mut grid = grid.clone();
                    grid[y][x] = SelfShapeType::Single(*shape);
                    let cycle = cycle.clone();
                    if set_shape_and_cascade(&mut grid, x, y, *shape) {
                        if let Some(sol) = backtrack(grid, new_x, new_y, iter, cycle) {
                            return Some(sol);
                        }
                    }
                }
                return None;
            }
            SelfShapeType::Impossible => {
                println!("Impossible state");
                return None;
            }
        }
        x = new_x;
        y = new_y;
    }
    match is_solved(&grid, &mut cycle) {
        Incomplete => {
            draw_calced_grid(&grid);
            panic!("what the fuck")
        }
        SolvedStatus::IncompleteLoop => todo!(),
        SolvedStatus::Invalid => None,
        SolvedStatus::Solved => Some(grid),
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

fn is_solved(grid: &Vec<Vec<SelfShapeType>>, cycle: &mut Vec<(usize, usize)>) -> SolvedStatus {
    let end = cycle.last().copied().unwrap();
    let mut queue = vec![end];
    let mut init = true;

    while let Some(item) = queue.pop() {
        if cycle.contains(&item) {
            if item != end {
                continue;
            }
        } else {
            cycle.push(item);
        }
        if !init && item == (0, 0) && queue.is_empty() {
            dbg!(init, item, queue);

            let blocked = grid
                .concat()
                .iter()
                .filter(|c| match c {
                    SelfShapeType::Single(shape) => shape.0 == '#',
                    SelfShapeType::Multi(shapes) => false,
                    SelfShapeType::Impossible => false,
                })
                .count();

            if cycle.len() + blocked == grid.len() * grid[0].len() {
                return SolvedStatus::Solved;
            }
            // println!("Unable to find a solution");
            // draw_grid(grid);
            dbg!(cycle.len(), grid.len() * grid[0].len() + blocked);
            return SolvedStatus::IncompleteLoop;
        }
        init = false;
        let shape = &grid[item.1][item.0];
        match shape {
            SelfShapeType::Single(shape) => {
                for (rel_x, rel_y, _) in shape.possible_neighbors() {
                    let n_x = (item.0 as isize) + rel_x;
                    let n_y = (item.1 as isize) + rel_y;
                    if n_x < 0 || n_x >= grid[0].len() as isize {
                        unreachable!()
                    }
                    if n_y < 0 || n_y >= grid.len() as isize {
                        unreachable!()
                    }
                    queue.push((n_x as usize, n_y as usize))
                }
            }
            SelfShapeType::Multi(shapes) => return SolvedStatus::Incomplete,
            SelfShapeType::Impossible => return SolvedStatus::Invalid,
        }
    }

    let blocked = grid
        .concat()
        .iter()
        .filter(|c| match c {
            SelfShapeType::Single(shape) => shape.0 == '#',
            SelfShapeType::Multi(shapes) => false,
            SelfShapeType::Impossible => false,
        })
        .count();

    if cycle.len() + blocked == grid.len() * grid[0].len() {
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
                    grid[y][x] = new_shape.0;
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
        (ShapeType::Connectable, ShapeType::Connectable, _, _) => SelfShapeType::Single(Shape('|')),
        (ShapeType::Connectable, _, ShapeType::Connectable, _) => SelfShapeType::Single(Shape('J')),
        (ShapeType::Connectable, _, _, ShapeType::Connectable) => SelfShapeType::Single(Shape('L')),

        // Connectable bottom
        (_, ShapeType::Connectable, ShapeType::Connectable, _) => SelfShapeType::Single(Shape('7')),
        (_, ShapeType::Connectable, _, ShapeType::Connectable) => SelfShapeType::Single(Shape('F')),

        // Connectable horizontal
        (_, _, ShapeType::Connectable, ShapeType::Connectable) => SelfShapeType::Single(Shape('-')),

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
            SelfShapeType::Single(Shape('L'))
        }
        (ShapeType::Open, ShapeType::Blocked, ShapeType::Blocked, ShapeType::Connectable) => {
            SelfShapeType::Single(Shape('L'))
        }
        (ShapeType::Connectable, ShapeType::Blocked, ShapeType::Open, ShapeType::Blocked) => {
            SelfShapeType::Single(Shape('J'))
        }
        (ShapeType::Open, ShapeType::Blocked, ShapeType::Connectable, ShapeType::Blocked) => {
            SelfShapeType::Single(Shape('J'))
        }
        (ShapeType::Connectable, ShapeType::Open, ShapeType::Blocked, ShapeType::Blocked) => {
            SelfShapeType::Single(Shape('|'))
        }
        (ShapeType::Open, ShapeType::Connectable, ShapeType::Blocked, ShapeType::Blocked) => {
            SelfShapeType::Single(Shape('|'))
        }
        (ShapeType::Blocked, ShapeType::Connectable, ShapeType::Blocked, ShapeType::Open) => {
            SelfShapeType::Single(Shape('F'))
        }
        (ShapeType::Blocked, ShapeType::Open, ShapeType::Blocked, ShapeType::Connectable) => {
            SelfShapeType::Single(Shape('F'))
        }
        (ShapeType::Blocked, ShapeType::Connectable, ShapeType::Open, ShapeType::Blocked) => {
            SelfShapeType::Single(Shape('7'))
        }
        (ShapeType::Blocked, ShapeType::Open, ShapeType::Connectable, ShapeType::Blocked) => {
            SelfShapeType::Single(Shape('7'))
        }
        (ShapeType::Blocked, ShapeType::Blocked, ShapeType::Connectable, ShapeType::Open) => {
            SelfShapeType::Single(Shape('-'))
        }
        (ShapeType::Blocked, ShapeType::Blocked, ShapeType::Open, ShapeType::Connectable) => {
            SelfShapeType::Single(Shape('-'))
        }

        (ShapeType::Blocked, ShapeType::Blocked, ShapeType::Open, ShapeType::Open) => {
            SelfShapeType::Single(Shape('-'))
        }
        (ShapeType::Blocked, ShapeType::Open, ShapeType::Blocked, ShapeType::Open) => {
            SelfShapeType::Single(Shape('F'))
        }
        (ShapeType::Blocked, ShapeType::Open, ShapeType::Open, ShapeType::Blocked) => {
            SelfShapeType::Single(Shape('7'))
        }
        (ShapeType::Open, ShapeType::Blocked, ShapeType::Blocked, ShapeType::Open) => {
            SelfShapeType::Single(Shape('L'))
        }
        (ShapeType::Open, ShapeType::Blocked, ShapeType::Open, ShapeType::Blocked) => {
            SelfShapeType::Single(Shape('J'))
        }
        (ShapeType::Open, ShapeType::Open, ShapeType::Blocked, ShapeType::Blocked) => {
            SelfShapeType::Single(Shape('|'))
        }

        (ShapeType::Connectable, ShapeType::Blocked, ShapeType::Open, ShapeType::Open) => {
            SelfShapeType::Multi(vec![Shape('J'), Shape('L')])
        }
        (ShapeType::Connectable, ShapeType::Open, ShapeType::Blocked, ShapeType::Open) => {
            SelfShapeType::Multi(vec![Shape('|'), Shape('L')])
        }
        (ShapeType::Connectable, ShapeType::Open, ShapeType::Open, ShapeType::Blocked) => {
            SelfShapeType::Multi(vec![Shape('|'), Shape('J')])
        }
        (ShapeType::Connectable, ShapeType::Open, ShapeType::Open, ShapeType::Open) => {
            SelfShapeType::Multi(vec![Shape('|'), Shape('J'), Shape('L')])
        }
        (ShapeType::Blocked, ShapeType::Connectable, ShapeType::Open, ShapeType::Open) => {
            SelfShapeType::Multi(vec![Shape('7'), Shape('F')])
        }
        (ShapeType::Blocked, ShapeType::Open, ShapeType::Connectable, ShapeType::Open) => {
            SelfShapeType::Multi(vec![Shape('7'), Shape('-')])
        }
        (ShapeType::Blocked, ShapeType::Open, ShapeType::Open, ShapeType::Connectable) => {
            SelfShapeType::Multi(vec![Shape('F'), Shape('-')])
        }
        (ShapeType::Open, ShapeType::Connectable, ShapeType::Blocked, ShapeType::Open) => {
            SelfShapeType::Multi(vec![Shape('|'), Shape('F')])
        }
        (ShapeType::Open, ShapeType::Connectable, ShapeType::Open, ShapeType::Blocked) => {
            SelfShapeType::Multi(vec![Shape('|'), Shape('7')])
        }
        (ShapeType::Open, ShapeType::Connectable, ShapeType::Open, ShapeType::Open) => {
            SelfShapeType::Multi(vec![Shape('|'), Shape('7'), Shape('F')])
        }
        (ShapeType::Open, ShapeType::Blocked, ShapeType::Connectable, ShapeType::Open) => {
            SelfShapeType::Multi(vec![Shape('J'), Shape('-')])
        }
        (ShapeType::Open, ShapeType::Blocked, ShapeType::Open, ShapeType::Connectable) => {
            SelfShapeType::Multi(vec![Shape('L'), Shape('-')])
        }
        (ShapeType::Open, ShapeType::Open, ShapeType::Connectable, ShapeType::Blocked) => {
            SelfShapeType::Multi(vec![Shape('J'), Shape('7')])
        }
        (ShapeType::Open, ShapeType::Open, ShapeType::Connectable, ShapeType::Open) => {
            SelfShapeType::Multi(vec![Shape('J'), Shape('7'), Shape('-')])
        }
        (ShapeType::Open, ShapeType::Open, ShapeType::Blocked, ShapeType::Connectable) => {
            SelfShapeType::Multi(vec![Shape('L'), Shape('F')])
        }
        (ShapeType::Open, ShapeType::Open, ShapeType::Open, ShapeType::Connectable) => {
            SelfShapeType::Multi(vec![Shape('L'), Shape('F'), Shape('-')])
        }
        (ShapeType::Open, ShapeType::Open, ShapeType::Open, ShapeType::Blocked) => {
            SelfShapeType::Multi(vec![Shape('|'), Shape('7'), Shape('J')])
        }
        (ShapeType::Open, ShapeType::Open, ShapeType::Blocked, ShapeType::Open) => {
            SelfShapeType::Multi(vec![Shape('|'), Shape('F'), Shape('L')])
        }
        (ShapeType::Open, ShapeType::Blocked, ShapeType::Open, ShapeType::Open) => {
            SelfShapeType::Multi(vec![Shape('-'), Shape('L'), Shape('J')])
        }
        (ShapeType::Blocked, ShapeType::Open, ShapeType::Open, ShapeType::Open) => {
            SelfShapeType::Multi(vec![Shape('-'), Shape('F'), Shape('7')])
        }
        (ShapeType::Open, ShapeType::Open, ShapeType::Open, ShapeType::Open) => {
            SelfShapeType::Multi(vec![
                Shape('|'),
                Shape('-'),
                Shape('F'),
                Shape('7'),
                Shape('L'),
                Shape('J'),
            ])
        }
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

#[allow(unused)]
fn draw_calced_grid(grid: &[Vec<SelfShapeType>]) {
    for line in grid {
        let mut s = String::new();
        for l in line {
            match l {
                SelfShapeType::Single(shape) => s.push(shape.0),
                SelfShapeType::Multi(shapes) => {
                    let c = char::from_digit(shapes.len() as u32, 10).unwrap();
                    s.push(c);
                    // s.push('.');
                }
                SelfShapeType::Impossible => todo!(),
            }
        }
        println!("{}", s);
    }
    println!();
    println!();
}

fn path_to_map(path: &[Direction]) -> HashMap<(usize, usize), Direction> {
    let mut current = (0usize, 0usize);
    let mut coords = HashMap::new();
    for p in path {
        coords.insert(current, *p);
        let (rel_x, rel_y) = p.relative_direction();
        current = (
            ((current.0 as isize) + rel_x) as usize,
            ((current.1 as isize) + rel_y) as usize,
        );
    }
    coords
}

#[allow(unused)]
fn draw_node_grid(grid: &[Vec<Node>], path: &[Direction]) {
    let path_map = path_to_map(path);
    for (y, line) in grid.iter().enumerate() {
        let mut s = String::new();
        for (x, l) in line.iter().enumerate() {
            let c = if let Some(p) = path_map.get(&(x, y)) {
                p.char()
            } else {
                l.char()
            };
            s.push(c)
        }
        println!("{}", s);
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
