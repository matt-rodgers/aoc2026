use std::{cmp::Reverse, collections::BTreeMap, fmt::Display, str::FromStr};

use priority_queue::PriorityQueue;

use crate::Aoc;

const INPUT: &str = include_str!("../inputs/10.in");

pub struct Day10;

impl Aoc for Day10 {
    fn run(&self) -> (String, String) {
        let (pt1, pt2) = run_on_input(INPUT);
        (pt1.to_string(), pt2.to_string())
    }
}

fn run_on_input(input: &str) -> (usize, usize) {
    let (pt1, pt2) = input
        .trim()
        .split("\n\n")
        .map(|group| {
            let grid: Grid = group.parse().unwrap();
            let (pt1, costs) = grid.solve_pt1();
            let pt2 = grid.solve_pt2(costs);
            (pt1, pt2)
        })
        .fold((1, 1), |acc, val| (acc.0 * val.0, acc.1 * val.1));

    (pt1, pt2)
}

struct Grid {
    robots: Vec<(usize, usize)>,
    shelters: Vec<(usize, usize)>,
    rows: Vec<Vec<u8>>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct PositionCtx {
    /// Cost to get here
    cost: usize,
    /// Heuristic for distance to the goal
    heuristic: usize,
}

impl PositionCtx {
    fn rank(&self) -> usize {
        self.cost + self.heuristic
    }
}

impl PartialOrd for PositionCtx {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        Some(self.cmp(other))
    }
}

impl Ord for PositionCtx {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        self.rank().cmp(&other.rank())
    }
}

/// Deliberately don't provide a useful pt1 heuristic - this forces us to visit every possible cell,
/// populating the map with which we can lookup the distance from the target during pt2.
fn heuristic(_curr: (usize, usize), _goal: (usize, usize)) -> usize {
    0
}

fn heuristic_pt2<'a>(
    items: impl Iterator<
        Item = (
            (&'a (usize, usize), &'a (usize, usize)),
            &'a BTreeMap<(usize, usize), usize>,
        ),
    >,
) -> usize {
    items
        .map(|((curr, goal), lookup)| {
            lookup
                .get(&curr)
                .copied()
                // fall back on manhattan distance if we haven't visited the cell in pt1
                .unwrap_or_else(|| curr.0.abs_diff(goal.0) + curr.1.abs_diff(goal.1))
        })
        .max()
        .expect("at least one item")
}

impl Grid {
    fn solve_pt1(&self) -> (usize, Vec<BTreeMap<(usize, usize), usize>>) {
        let mut v = Vec::new();
        let solution = self
            .robots
            .iter()
            .zip(self.shelters.iter())
            .map(|(start, end)| {
                let (solution, mut visited) = self
                    .a_star_pt1_single(*start, *end)
                    .expect("there is a pt1 solution");

                // We have a map of position -> cost (from start), but we want to reverse this to
                // get distance from the end.
                for cost in visited.values_mut() {
                    *cost = solution - *cost;
                }
                v.push(visited);

                solution
            })
            .sum();
        (solution, v)
    }

    fn a_star_pt1_single(
        &self,
        start: (usize, usize),
        end: (usize, usize),
    ) -> Option<(usize, BTreeMap<(usize, usize), usize>)> {
        // Inspiration: see
        // <https://theory.stanford.edu/~amitp/GameProgramming/ImplementationNotes.html>
        let mut open: PriorityQueue<(usize, usize), Reverse<PositionCtx>> = PriorityQueue::new();
        open.push(
            start,
            Reverse(PositionCtx {
                cost: 0,
                heuristic: heuristic(start, end),
            }),
        );

        let mut closed: BTreeMap<(usize, usize), usize> = BTreeMap::new();

        while let Some((location, Reverse(PositionCtx { cost, .. }))) = open.pop() {
            if location == end {
                return Some((cost, closed));
            }

            closed.insert(location, cost);

            for neighbor in self.valid_moves(location) {
                let new_cost = cost + 1;

                if let Some(Reverse(PositionCtx { cost, .. })) = open.get_priority(&neighbor)
                    && new_cost < *cost
                {
                    // New path to this location is better, and will be added to open later
                    open.remove(&neighbor);
                }

                if let Some(cost) = closed.get(&neighbor)
                    && new_cost < *cost
                {
                    // New path to this location is better, and will be added to closed later
                    closed.remove(&neighbor);
                }

                if !open.contains(&neighbor) && !closed.contains_key(&neighbor) {
                    open.push(
                        neighbor,
                        Reverse(PositionCtx {
                            cost: new_cost,
                            heuristic: heuristic(neighbor, end),
                        }),
                    );
                }
            }
        }

        // If we reached the goal, we would have returned by now
        None
    }

    // the moves that are valid from the current position for a single robot
    fn valid_moves(&self, pos: (usize, usize)) -> heapless::Vec<(usize, usize), 4> {
        let mut moves = heapless::Vec::from(adjacent(pos));
        moves.retain(|(x, y)| self.rows[*y][*x] != b'#');
        moves
    }

    fn solve_pt2(&self, visited: Vec<BTreeMap<(usize, usize), usize>>) -> usize {
        // A* again, but this time the position is the set of all robot positions, and the heuristic
        // is the distance of the furthest robot from the goal
        let start = self.robots.clone();
        let end = &self.shelters;

        let mut open: PriorityQueue<Vec<(usize, usize)>, Reverse<PositionCtx>> =
            PriorityQueue::new();
        let h = heuristic_pt2(start.iter().zip(end.iter()).zip(visited.iter()));
        open.push(
            start,
            Reverse(PositionCtx {
                cost: 0,
                heuristic: h,
            }),
        );

        let mut closed: BTreeMap<Vec<(usize, usize)>, usize> = BTreeMap::new();

        while let Some((location, Reverse(PositionCtx { cost, .. }))) = open.pop() {
            if &location == end {
                return cost;
            }

            closed.insert(location.clone(), cost);

            for neighbor in self.valid_moves_pt2(location) {
                let new_cost = cost + 1;

                if let Some(Reverse(PositionCtx { cost, .. })) = open.get_priority(&neighbor)
                    && new_cost < *cost
                {
                    open.remove(&neighbor);
                }

                if let Some(cost) = closed.get(&neighbor)
                    && new_cost < *cost
                {
                    closed.remove(&neighbor);
                }

                if !open.contains(&neighbor) && !closed.contains_key(&neighbor) {
                    let h = heuristic_pt2(neighbor.iter().zip(end.iter()).zip(visited.iter()));
                    open.push(
                        neighbor,
                        Reverse(PositionCtx {
                            cost: new_cost,
                            heuristic: h,
                        }),
                    );
                }
            }
        }

        panic!("no pt2 solution")
    }

    // the moves that are valid in pt2, where we give one instruction to all robots and the current
    // position is the set of all robot positions
    fn valid_moves_pt2(&self, pos: Vec<(usize, usize)>) -> Vec<Vec<(usize, usize)>> {
        let mut moves = Vec::new();

        use Dir::*;
        for dir in [Up, Right, Down, Left] {
            let new_pos = pos
                .iter()
                .map(|p| {
                    let (nx, ny) = dir.move_one(*p);
                    if self.rows[ny][nx] == b'#' {
                        // No move if we hit an obstacle
                        *p
                    } else {
                        (nx, ny)
                    }
                })
                .collect();

            // If no robot moved, skip this one
            if new_pos != pos {
                moves.push(new_pos);
            }
        }

        moves
    }
}

#[derive(Debug, Clone, Copy)]
enum Dir {
    Up,
    Right,
    Down,
    Left,
}

impl Dir {
    fn move_one(self, (x, y): (usize, usize)) -> (usize, usize) {
        use Dir::*;
        match self {
            Up => (x, y - 1),
            Right => (x + 1, y),
            Down => (x, y + 1),
            Left => (x - 1, y),
        }
    }
}

// The cells that are adjacent to this one
fn adjacent(pos: (usize, usize)) -> [(usize, usize); 4] {
    use Dir::*;
    [
        Up.move_one(pos),
        Right.move_one(pos),
        Down.move_one(pos),
        Left.move_one(pos),
    ]
}

impl FromStr for Grid {
    type Err = ();

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let mut rows = Vec::new();
        let mut robots = Vec::new();
        let mut shelters = Vec::new();
        for (y, line) in s.trim().lines().enumerate() {
            for (x, c) in line.as_bytes().iter().enumerate() {
                match *c {
                    b'@' => robots.push((x, y)),
                    b'S' => shelters.push((x, y)),
                    _ => {}
                }
            }
            rows.push(line.as_bytes().into());
        }

        assert_eq!(
            robots.len(),
            shelters.len(),
            "must be same number of robots as shelters"
        );

        // Sorting by x-coordinate ensures that the first robot has to go to the first shelter, and
        // so on.
        robots.sort_unstable_by_key(|(x, _y)| *x);
        shelters.sort_unstable_by_key(|(x, _y)| *x);

        Ok(Grid {
            robots,
            shelters,
            rows,
        })
    }
}

impl Display for Grid {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        for row in self.rows.iter() {
            for c in row.iter() {
                let c = char::from(*c);
                write!(f, "{c}")?;
            }
            write!(f, "\n")?;
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE_INPUT: &str = include_str!("../inputs/10.ex");

    #[test]
    fn test_example() {
        let (pt1, pt2) = run_on_input(EXAMPLE_INPUT);
        assert_eq!(48384, pt1);
        assert_eq!(11424, pt2);
    }
}
