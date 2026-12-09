use std::fmt::Display;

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

    for line in input.trim().lines() {
        match width {
            None => width = Some(line.len()),
            Some(l) => assert_eq!(l, line.len()),
        }

        let row: Vec<_> = line.chars().map(|c| Trace::try_from(c).unwrap()).collect();
        rows.push(row);
    }

    let mut grid = Grid {
        width: width.unwrap() as isize,
        height: rows.len() as isize,
        rows,
    };

    // Initial list of damaged cells, so we don't have to scan the whole grid every time
    let mut damaged: Vec<_> = grid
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
    damaged = fill_cells(&mut grid, damaged, false).expect("pt1 has a solution");
    let _ = damaged;

    let pt1 = grid
        .rows
        .iter()
        .enumerate()
        .flat_map(|(y, row)| {
            row.iter()
                .enumerate()
                .map(move |(x, trace)| position_multiplier(x, y) * trace.base_print_time())
        })
        .sum();

    // Part 2: if there are no positions left with only one possibility, find the position with the
    // fewest possibilities, guess, and keep trying until we find a solution that works.

    (pt1, 0)
}

fn fill_cells(
    grid: &mut Grid,
    mut damaged_cells: Vec<(isize, isize)>,
    recurse: bool,
) -> Option<Vec<(isize, isize)>> {
    loop {
        let count_to_fill = damaged_cells.len();
        let mut new_damaged_cells = Vec::new();

        for (x, y) in damaged_cells {
            let p = grid.possible_values(x, y);

            // There are no solutions, we can't fill in this cell
            if p.is_empty() {
                return None;
            }

            if p.len() == 1 {
                *grid.get_mut(x, y).unwrap() = p[0];
            } else {
                new_damaged_cells.push((x, y));
            }
        }

        let new_count_to_fill = new_damaged_cells.len();
        damaged_cells = new_damaged_cells;

        if count_to_fill == new_count_to_fill {
            // We didn't fill any cell in this round
            break;
        }
    }

    Some(damaged_cells)
}

fn position_multiplier(x: usize, y: usize) -> usize {
    1 + y + 1000 * x
}

struct Grid {
    width: isize,
    height: isize,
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
