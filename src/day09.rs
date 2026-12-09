use std::{collections::BTreeSet, fmt::Display};

use crate::Aoc;

const INPUT: &str = include_str!("../inputs/09.in");

pub struct Day09;

impl Aoc for Day09 {
    fn run(&self) -> (String, String) {
        let (pt1, pt2) = run_on_input(INPUT);
        (pt1.to_string(), pt2.to_string())
    }
}

fn run_on_input(input: &str) -> (usize, usize) {
    let mut rows = Vec::new();
    let mut width = None;
    let mut obstruction_count = 0;

    for line in input.trim().lines() {
        match width {
            None => width = Some(line.len()),
            Some(l) => assert_eq!(l, line.len()),
        }

        let row: Vec<_> = line
            .chars()
            .map(|c| {
                let t = Trace::try_from(c).unwrap();
                if matches!(t, Trace::Obstruction) {
                    obstruction_count += 1;
                }
                t
            })
            .collect();
        rows.push(row);
    }

    let mut grid = Grid {
        width: width.unwrap() as isize,
        height: rows.len() as isize,
        obstruction_count,
        rows,
    };

    // Initial list of damaged cells, so we don't have to scan the whole grid every time
    let damaged: Vec<_> = grid
        .rows
        .iter()
        .enumerate()
        .flat_map(|(y, row)| {
            row.iter().enumerate().filter_map(move |(x, t)| {
                if matches!(t, Trace::Damaged) {
                    let (x, y) = (x as isize, y as isize);
                    Some((x, y))
                } else {
                    None
                }
            })
        })
        .collect();

    // Part 1: loop until there are no more 'certain' traces we can place
    fill_cells(&mut grid, damaged).expect("pt1 has a solution");

    let pt1 = grid.print_time();

    // Part 2: all points need to be linked in a single giant loop
    let mut visited = BTreeSet::new();
    let (x, y) = grid
        .rows
        .iter()
        .enumerate()
        .flat_map(|(y, row)| {
            row.iter()
                .enumerate()
                .filter_map(move |(x, trace)| match trace {
                    Trace::Obstruction | Trace::Damaged => None,
                    _ => Some((x, y)),
                })
        })
        .next()
        .unwrap();
    let x = x as isize;
    let y = y as isize;
    let initial_direction = grid
        .get(x, y)
        .possible_connections()
        .first()
        .expect("there is a direction we can go")
        .opposite();
    find_path(&mut grid, &mut visited, (x, y), initial_direction).expect("pt2 has a solution");

    // TODO: after pt1, label each point with the connected group it belongs to. If we have more
    // than one group remaining, and placing a trace in some position would force a join with a
    // member of the same group, this is not allowed (can detect loops without traversing the whole
    // thing)

    let pt2 = grid.print_time();

    (pt1, pt2)
}

struct Complete;

fn find_path(
    grid: &mut Grid,
    visited: &mut BTreeSet<(isize, isize)>,
    start_from: (isize, isize),
    incoming_direction: Direction,
) -> Option<Complete> {
    let (x, y) = start_from;

    // If we reach a point we've already visited, there are two possibilities:
    // 1. We visited all points, and we're done
    // 2. We haven't visited all points, this path doesn't work
    if !visited.insert((x, y)) {
        return if visited.len() == grid.target_visit_count() {
            Some(Complete)
        } else {
            None
        };
    }

    let trace = grid.get(x, y);
    if matches!(trace, Trace::Damaged) {
        // We need to place something here before continuing
        for possibility in grid.possible_values(x, y) {
            *grid.get_mut(x, y).unwrap() = possibility;

            let dir = possibility
                .outgoing_direction(incoming_direction)
                .expect("invalid move from previous step");

            match find_path(grid, visited, dir.move_one(x, y), dir) {
                Some(Complete) => return Some(Complete),
                None => {
                    // backtrack
                    *grid.get_mut(x, y).unwrap() = Trace::Damaged;
                }
            }
        }

        // If none of the possibilities above got us anywhere useful, backtrack one more
        visited.remove(&(x, y));
        return None;
    }

    // No decision to make here, just follow the path
    let dir = trace
        .outgoing_direction(incoming_direction)
        .expect("invalid move from previous step");

    match find_path(grid, visited, dir.move_one(x, y), dir) {
        Some(Complete) => return Some(Complete),
        None => {
            // backtrack
            visited.remove(&(x, y));
        }
    }

    None
}

fn fill_cells(
    grid: &mut Grid,
    mut damaged_cells: Vec<(isize, isize)>,
) -> Option<Vec<(isize, isize)>> {
    loop {
        let mut any_cell_filled = false;
        let mut new_damaged_cells = Vec::new();

        for (x, y) in damaged_cells {
            let p = grid.possible_values(x, y);

            // There are no solutions, we can't fill in this cell
            if p.is_empty() {
                return None;
            }

            if p.len() == 1 {
                *grid.get_mut(x, y).unwrap() = p[0];
                any_cell_filled = true;
            } else {
                new_damaged_cells.push((x, y));
            }
        }

        damaged_cells = new_damaged_cells;

        if !any_cell_filled {
            return Some(damaged_cells);
        }
    }
}

fn position_multiplier(x: usize, y: usize) -> usize {
    1 + y + 1000 * x
}

#[derive(Clone)]
struct Grid {
    width: isize,
    height: isize,
    obstruction_count: usize,
    rows: Vec<Vec<Trace>>,
}

impl Grid {
    // Get the item at some position, treating anything out of bounds as an Obstruction
    fn get(&self, x: isize, y: isize) -> Trace {
        if !(0..self.width).contains(&x) || !(0..self.height).contains(&y) {
            return Trace::Obstruction;
        }

        self.rows[y as usize][x as usize]
    }

    // Get a mutable reference to the item at some position (if it exists)
    fn get_mut(&mut self, x: isize, y: isize) -> Option<&mut Trace> {
        if !(0..self.width).contains(&x) || !(0..self.height).contains(&y) {
            return None;
        }

        Some(&mut self.rows[y as usize][x as usize])
    }

    fn possible_values(&self, x: isize, y: isize) -> heapless::Vec<Trace, 7> {
        let mut possible_values = Trace::all_undamaged();
        possible_values.retain(|v| {
            use Direction::*;
            // right
            let r = self.get(x + 1, y);
            if !v.valid_neighbor(r, Right) {
                return false;
            }
            // down
            let d = self.get(x, y + 1);
            if !v.valid_neighbor(d, Down) {
                return false;
            }
            // left
            let l = self.get(x - 1, y);
            if !v.valid_neighbor(l, Left) {
                return false;
            }
            // up
            let u = self.get(x, y - 1);
            if !v.valid_neighbor(u, Up) {
                return false;
            }
            true
        });
        possible_values
    }

    fn print_time(&self) -> usize {
        self.rows
            .iter()
            .enumerate()
            .flat_map(|(y, row)| {
                row.iter()
                    .enumerate()
                    .map(move |(x, trace)| position_multiplier(x, y) * trace.base_print_time())
            })
            .sum()
    }

    fn target_visit_count(&self) -> usize {
        self.width as usize * self.height as usize - self.obstruction_count
    }
}

impl Display for Grid {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        for row in self.rows.iter() {
            for item in row {
                write!(f, "{item}")?;
            }
            write!(f, "\n")?;
        }

        Ok(())
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Trace {
    Obstruction,
    Damaged,
    Vertical,
    Horizontal,
    TopLeft,
    TopRight,
    BottomLeft,
    BottomRight,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Direction {
    Up,
    Right,
    Down,
    Left,
}

impl Direction {
    fn opposite(self) -> Self {
        use Direction::*;
        match self {
            Up => Down,
            Right => Left,
            Down => Up,
            Left => Right,
        }
    }

    fn move_one(self, x: isize, y: isize) -> (isize, isize) {
        match self {
            Direction::Up => (x, y - 1),
            Direction::Right => (x + 1, y),
            Direction::Down => (x, y + 1),
            Direction::Left => (x - 1, y),
        }
    }
}

impl Trace {
    fn all_undamaged() -> heapless::Vec<Trace, 7> {
        heapless::Vec::from_array([
            Self::Vertical,
            Self::Horizontal,
            Self::TopLeft,
            Self::TopRight,
            Self::BottomLeft,
            Self::BottomRight,
        ])
    }

    fn possible_connections(self) -> &'static [Direction] {
        use Direction::*;
        match self {
            Trace::Obstruction => &[],
            Trace::Damaged => &[Up, Right, Down, Left],
            Trace::Vertical => &[Up, Down],
            Trace::Horizontal => &[Right, Left],
            Trace::TopLeft => &[Right, Down],
            Trace::TopRight => &[Down, Left],
            Trace::BottomLeft => &[Up, Right],
            Trace::BottomRight => &[Up, Left],
        }
    }

    /// Is it valid for `other` to sit to the `direction` of `self`?
    fn valid_neighbor(self, other: Self, direction: Direction) -> bool {
        if matches!((self, other), (Self::Damaged, _) | (_, Self::Damaged)) {
            // Anything is valid next to a damaged trace
            return true;
        }

        let connection_needed = self.possible_connections().contains(&direction);
        let other_has_connection = other.possible_connections().contains(&direction.opposite());

        connection_needed == other_has_connection
    }

    fn base_print_time(self) -> usize {
        match self {
            Trace::Obstruction => 0,
            Trace::Damaged => 0,
            Trace::Vertical => 2,
            Trace::Horizontal => 3,
            Trace::TopLeft => 5,
            Trace::TopRight => 7,
            Trace::BottomLeft => 11,
            Trace::BottomRight => 13,
        }
    }

    fn outgoing_direction(self, incoming_direction: Direction) -> Option<Direction> {
        match (self, incoming_direction) {
            (Trace::Vertical, d) => Some(d),
            (Trace::Horizontal, d) => Some(d),
            (Trace::TopLeft, Direction::Up) => Some(Direction::Right),
            (Trace::TopLeft, Direction::Left) => Some(Direction::Down),
            (Trace::TopRight, Direction::Up) => Some(Direction::Left),
            (Trace::TopRight, Direction::Right) => Some(Direction::Down),
            (Trace::BottomLeft, Direction::Down) => Some(Direction::Right),
            (Trace::BottomLeft, Direction::Left) => Some(Direction::Up),
            (Trace::BottomRight, Direction::Right) => Some(Direction::Up),
            (Trace::BottomRight, Direction::Down) => Some(Direction::Left),
            _ => None,
        }
    }
}

impl TryFrom<char> for Trace {
    type Error = char;

    fn try_from(value: char) -> Result<Self, Self::Error> {
        match value {
            '#' => Ok(Self::Obstruction),
            '.' => Ok(Self::Damaged),
            '|' => Ok(Self::Vertical),
            '-' => Ok(Self::Horizontal),
            'F' => Ok(Self::TopLeft),
            '7' => Ok(Self::TopRight),
            'L' => Ok(Self::BottomLeft),
            'J' => Ok(Self::BottomRight),
            c => Err(c),
        }
    }
}

impl Display for Trace {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Trace::Obstruction => write!(f, "#"),
            Trace::Damaged => write!(f, "."),
            Trace::Vertical => write!(f, "|"),
            Trace::Horizontal => write!(f, "-"),
            Trace::TopLeft => write!(f, "F"),
            Trace::TopRight => write!(f, "7"),
            Trace::BottomLeft => write!(f, "L"),
            Trace::BottomRight => write!(f, "J"),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE_INPUT: &str = include_str!("../inputs/09.ex");

    #[test]
    fn test_example() {
        let (pt1, pt2) = run_on_input(EXAMPLE_INPUT);
        assert_eq!(290521, pt1);
        assert_eq!(662985, pt2);
    }
}
