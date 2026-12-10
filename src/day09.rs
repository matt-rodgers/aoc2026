use std::{
    collections::{BTreeMap, BTreeSet},
    fmt::Display,
    str::FromStr,
};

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
    let mut grid: Grid = input.parse().unwrap();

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
    let damaged = fill_cells_pt1(&mut grid, damaged).expect("pt1 has a solution");
    println!("{} damaged cells remaining after pt1", damaged.len());
    let pt1 = grid.print_time();
    println!("{grid}");

    // Part 2: all points need to be linked in a single giant loop
    // TODO: after pt1, label each point with the connected group it belongs to. If we have more
    // than one group remaining, and placing a trace in some position would force a join with a
    // member of the same group, this is not allowed (can detect loops without traversing the whole
    // thing)
    let damaged = fill_cells_pt2(&mut grid, damaged).expect("pt2 has a solution");
    println!("{} damaged cells remaining after pt2", damaged.len());
    assert!(damaged.is_empty(), "not all cells linked after pt2");
    let pt2 = grid.print_time();

    (pt1, pt2)
}

fn fill_cells_pt1(
    grid: &mut Grid,
    mut damaged_cells: Vec<(isize, isize)>,
) -> Result<Vec<(isize, isize)>, NoSolution> {
    loop {
        let mut any_cell_filled = false;
        let mut new_damaged_cells = Vec::new();

        for (x, y) in damaged_cells {
            if try_place_one_pt1(grid, (x, y))? {
                any_cell_filled = true;
            } else {
                new_damaged_cells.push((x, y));
            }
        }

        damaged_cells = new_damaged_cells;

        if !any_cell_filled {
            return Ok(damaged_cells);
        }
    }
}

#[derive(Debug)]
struct NoSolution;

fn try_place_one_pt1(grid: &mut Grid, (x, y): (isize, isize)) -> Result<bool, NoSolution> {
    let p = grid.possible_values(x, y);

    // There are no solutions, we can't fill in this cell
    if p.is_empty() {
        return Err(NoSolution);
    }

    if p.len() == 1 {
        *grid.get_mut(x, y).unwrap() = p[0];
        Ok(true)
    } else {
        Ok(false)
    }
}

fn fill_cells_pt2(
    grid: &mut Grid,
    mut damaged_cells: Vec<(isize, isize)>,
) -> Result<Vec<(isize, isize)>, NoSolution> {
    // This is very similar to part 1, except the constraint of one big loop allows us to infer a
    // move is not allowed if:
    // - There are two possibilities for the next move
    // - one of those moves forces a subsequent move which would connect us to the same loop, AND
    //   we still have more cells to fill after this
    // - Then we can't make the move that would force us down that path.
    //
    // To visualise this, the following placement (2) is not allowed, as it would force us to do
    // (3), which creates a loop that doesn't contain all cells.
    //
    // 1. #####  2. #####  3. #####
    //    F-...     F-7..     F-7..
    //    L-.#.     L-.#.     L-J#.
    //
    // Instead, we must make the following move at step (2) instead, allowing a step (3) which
    // doesn't violate the single loop constraint.
    //
    // 1. #####  2. #####  3. #####
    //    F-...     F--..     F---.
    //    L-.#.     L-.#.     L-.#.
    //
    // To check this condition, we assign each cell a numbered group along with all other cells it
    // shares a loop with. Whenever we place a new cell, we update the groups accordingly. Then we
    // can check if a placement would create a loop without having to traverse the entire loop every
    // time.

    // First, create initial groupings of cells
    let mut groups = grid.collect_groups();

    loop {
        let mut any_cell_filled = false;
        let mut damaged_remaining = damaged_cells.len();
        let mut new_damaged_cells = Vec::new();

        for (x, y) in damaged_cells {
            if try_place_one_pt2(grid, &mut groups, (x, y), damaged_remaining)? {
                any_cell_filled = true;
                damaged_remaining -= 1;
            } else {
                new_damaged_cells.push((x, y));
            }
        }

        damaged_cells = new_damaged_cells;

        if !any_cell_filled {
            return Ok(damaged_cells);
        }
    }
}

fn try_place_one_pt2(
    grid: &mut Grid,
    groups: &mut BTreeMap<usize, BTreeSet<(isize, isize)>>,
    (x, y): (isize, isize),
    damaged_remaining: usize,
) -> Result<bool, NoSolution> {
    let mut p = grid.possible_values(x, y);

    println!("possibilities in cell ({x},{y}): {p:?}");

    if p.len() > 1 && damaged_remaining > 2 {
        // See if we can disallow any moves by peeking ahead as described in earlier comments
        p.retain(|trace| {
            println!("checking if we can disallow {trace:?}");
            // If there is more than one possibility in this cell, then there *must* be at
            // most one group connecting to this cell (otherwise there would only be one
            // possibility). So if we find an adjoining group, we can just proceed with that
            for dir in trace.possible_connections() {
                let pos = dir.move_one(x, y);
                println!("if we move one in direction {dir:?}, we reach {pos:?}");
                if let Some(group) = find_group(&groups, pos) {
                    println!("this cell is in group {group}");
                    let dir = dir.opposite();
                    println!("opposite direction is {dir:?}");
                    let next_dir = trace.outgoing_direction(dir).unwrap();
                    println!("then the next direction is {next_dir:?}");
                    return peek_next_is_allowed(grid, &groups, (x, y), *trace, group, next_dir);
                }
            }
            true
        });
    }

    // There are no solutions, we can't fill in this cell
    if p.is_empty() {
        return Err(NoSolution);
    }

    if p.len() == 1 {
        *grid.get_mut(x, y).unwrap() = p[0];
        // TODO join the groups here
        Ok(true)
    } else {
        Ok(false)
    }
}

fn join_groups_connected_by(
    groups: &mut BTreeMap<usize, BTreeSet<(isize, isize)>>,
    trace: Trace,
    (x, y): (isize, isize),
) {
    let [dir_a, dir_b] = trace.possible_connections() else {
        panic!("can't connect groups with this trace")
    };

    let pos_a = dir_a.move_one(x, y);
    let pos_b = dir_b.move_one(x, y);

    let group_a = find_group(groups, pos_a);
    let group_b = find_group(groups, pos_b);

    match (group_a, group_b) {
        (None, None) => {
            panic!("we shouldn't have been able to place a cell with nothing next to it")
        }
        (Some(g), None) | (None, Some(g)) => {
            groups.entry(g).or_default().insert((x, y));
        }
        (Some(a), Some(b)) => {
            let entry = groups.entry(a).or_default();
        }
    }
}

// Try the next move and see if the one after that is allowed
fn peek_next_is_allowed(
    grid: &mut Grid,
    groups: &BTreeMap<usize, BTreeSet<(isize, isize)>>,
    (x, y): (isize, isize),
    trace: Trace,
    adjoining_group: usize,
    next_direction: Direction,
) -> bool {
    // This is a bit of a hack, we modify the grid so that we can evaluate the next possible values,
    // and need to be sure to modify it back again afterwards.
    *grid.get_mut(x, y).unwrap() = trace;
    println!("placed {trace:?} at pos ({x},{y}) as a trial");
    let next_pos = next_direction.move_one(x, y);
    println!("next pos is ({x},{y})");
    let ret = peek_next_is_allowed_inner(grid, groups, next_pos, adjoining_group, next_direction);
    *grid.get_mut(x, y).unwrap() = Trace::Damaged;
    ret
}

fn peek_next_is_allowed_inner(
    grid: &Grid,
    groups: &BTreeMap<usize, BTreeSet<(isize, isize)>>,
    (x, y): (isize, isize),
    adjoining_group: usize,
    incoming_direction: Direction,
) -> bool {
    let p = grid.possible_values(x, y);
    println!("now in pos ({x},{y}), the possibilities are {p:?}");

    // If there are no possibilities, the previous move is disallowed
    if p.is_empty() {
        println!("no possibilities found when peeking ahead");
        return false;
    }

    // If there is more than one possibility, then by definition they can't both link us into the
    // same loop
    if p.len() > 1 {
        return true;
    }

    let outgoing_direction = p[0].outgoing_direction(incoming_direction).unwrap();
    let (xn, yn) = outgoing_direction.move_one(x, y);
    if let Some(group) = find_group(groups, (xn, yn)) {
        if group == adjoining_group {
            println!("premature loop closing found when peeking ahead");
            return false;
        }
    }

    true
}

fn find_group(
    groups: &BTreeMap<usize, BTreeSet<(isize, isize)>>,
    pos: (isize, isize),
) -> Option<usize> {
    for (g, items) in groups.iter() {
        if items.contains(&pos) {
            return Some(*g);
        }
    }
    None
}

fn position_multiplier(x: usize, y: usize) -> usize {
    1 + y + 1000 * x
}

#[derive(Debug, Clone)]
struct Grid {
    width: isize,
    height: isize,
    rows: Vec<Vec<Trace>>,
}

impl FromStr for Grid {
    type Err = ();

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let mut rows = Vec::new();
        let mut width = None;
        let mut obstruction_count = 0;

        for line in s.trim().lines() {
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

        Ok(Grid {
            width: width.unwrap() as isize,
            height: rows.len() as isize,
            rows,
        })
    }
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

    fn collect_groups(&self) -> BTreeMap<usize, BTreeSet<(isize, isize)>> {
        let mut current_group_label = 1usize;
        let mut visited = BTreeSet::<(isize, isize)>::new();
        let mut groups = BTreeMap::<usize, BTreeSet<(isize, isize)>>::new();

        for (y, row) in self.rows.iter().enumerate() {
            for (x, trace) in row.iter().enumerate() {
                let x = x as isize;
                let y = y as isize;
                if !visited.insert((x, y)) {
                    // already visited
                    continue;
                }

                // damaged and obstruction cells have no group
                if matches!(trace, Trace::Obstruction | Trace::Damaged) {
                    continue;
                }

                // otherwise make a group for this cell and follow paths to all other reachable cells
                let mut group = BTreeSet::new();
                self.collect_group_recurse((x, y), &mut group);
                visited.extend(group.iter().copied());
                groups.insert(current_group_label, group);
                current_group_label += 1;
            }
        }

        groups
    }

    fn collect_group_recurse(
        self: &Grid,
        (x, y): (isize, isize),
        group: &mut BTreeSet<(isize, isize)>,
    ) {
        if !group.insert((x, y)) {
            // Already visited
            return;
        }

        // which cells can we move to from this one?
        let trace = self.get(x, y);

        for dir in trace.possible_connections() {
            let (xn, yn) = dir.move_one(x, y);

            // If the next trace is damaged or obstruction, it cannot be added to the group
            let next_trace = self.get(xn, yn);
            if matches!(next_trace, Trace::Obstruction | Trace::Damaged) {
                continue;
            }

            // assume that this trace connects to us (otherwise grid is already in an invalid state)
            self.collect_group_recurse((xn, yn), group);
        }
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
    use std::assert_matches;

    use super::*;

    const EXAMPLE_INPUT: &str = include_str!("../inputs/09.ex");

    #[test]
    fn test_example() {
        let (pt1, pt2) = run_on_input(EXAMPLE_INPUT);
        assert_eq!(290521, pt1);
        assert_eq!(662985, pt2);
    }

    #[test]
    fn test_pt2_extra_rule() {
        const GRID: &str = r#"
F-7#F7
L.....
F..JF.
L..7..
F.....
L-J#LJ
"#;
        // In this example, looking at the bottom left, if we placed a 7 in position (5, 4) then on
        // the next move we would be forced to place a F in position (4, 4), which would close the
        // loop in the bottom corner, which is not allowed.
        let mut grid: Grid = GRID.parse().unwrap();

        // First, double-check that the part 1 algorithm can't make any progress
        assert_matches!(try_place_one_pt1(&mut grid, (5, 4)), Ok(false));

        let mut groups = grid.collect_groups();

        // The part 2 algorithm should be able to make progress on this cell
        assert_matches!(
            try_place_one_pt2(&mut grid, &mut groups, (5, 4), 17),
            Ok(true)
        );

        // and (5, 4) should end up in the same group as (5, 5)
        let group_5_5 = find_group(&groups, (5, 5)).expect("(5, 5) is in a group");
        let group_5_4 = find_group(&groups, (5, 4)).expect("(5, 4) is in a group");
        assert_eq!(group_5_4, group_5_5);
    }
}
