use std::{cmp::Reverse, collections::BTreeMap, str::FromStr};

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
            let subgrids: SubGrids = group.parse().unwrap();
            let mut heuristics = Vec::new();
            let pt1: usize = subgrids
                .0
                .iter()
                .map(|subgrid| {
                    let visited = subgrid.costs_from_shelter();
                    let pt1 = *visited.get(&subgrid.robot).unwrap();
                    heuristics.push(visited);
                    pt1
                })
                .sum();
            let pt2 = subgrids.solve_pt2(heuristics);
            (pt1, pt2)
        })
        .fold((1, 1), |acc, val| (acc.0 * val.0, acc.1 * val.1));

    (pt1, pt2)
}

struct SubGrids(Vec<SubGrid>);

impl SubGrids {
    fn solve_pt2(&self, heuristics: Vec<BTreeMap<(usize, usize), usize>>) -> usize {
        let (start, end) = self
            .0
            .iter()
            .map(|sg| (sg.robot, sg.shelter))
            .unzip::<_, _, Vec<_>, Vec<_>>();

        let mut open: PriorityQueue<Vec<(usize, usize)>, Reverse<PositionCtx>> =
            PriorityQueue::new();
        let h = heuristic_pt2(&heuristics, &start);
        open.push(
            start,
            Reverse(PositionCtx {
                cost: 0,
                heuristic: h,
            }),
        );

        let mut closed: BTreeMap<Vec<(usize, usize)>, usize> = BTreeMap::new();

        while let Some((location, Reverse(PositionCtx { cost, .. }))) = open.pop() {
            if location == end {
                return cost;
            }

            closed.insert(location.clone(), cost);

            for neighbor in self.valid_moves_pt2(&location) {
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
                    let h = heuristic_pt2(&heuristics, &location);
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
    fn valid_moves_pt2(&self, pos: &[(usize, usize)]) -> Vec<Vec<(usize, usize)>> {
        let mut moves = Vec::new();

        use Dir::*;
        for dir in [Up, Right, Down, Left] {
            let new_pos: Vec<_> = self
                .0
                .iter()
                .zip(pos.iter())
                .map(|(sg, p)| sg.move_one(*p, dir))
                .collect();

            if new_pos != pos {
                moves.push(new_pos);
            }
        }

        moves
    }
}

fn heuristic_pt2(
    heuristics: &[BTreeMap<(usize, usize), usize>],
    pos: &[(usize, usize)],
) -> Vec<usize> {
    let mut v: Vec<usize> = heuristics
        .iter()
        .zip(pos.iter())
        .map(|(h, p)| h.get(p).expect("position is in map"))
        .copied()
        .collect();
    v.sort_unstable();
    v
}

struct SubGrid {
    robot: (usize, usize),
    shelter: (usize, usize),
    width: usize,
    cells: Vec<u8>,
}

impl SubGrid {
    // Dijkstra backwards from the shelter to all other positions solves pt1 + gives us the
    // heuristic for pt2 for all cells.
    fn costs_from_shelter(&self) -> BTreeMap<(usize, usize), usize> {
        let mut unvisited: PriorityQueue<(usize, usize), Reverse<usize>> = PriorityQueue::new();
        unvisited.push(self.shelter, Reverse(0));
        let mut visited = BTreeMap::new();

        while let Some((node, Reverse(cost))) = unvisited.pop() {
            visited.insert(node, cost);

            for neighbor in self.valid_moves(node) {
                if !visited.contains_key(&neighbor) {
                    unvisited.push(neighbor, Reverse(cost + 1));
                }
            }
        }

        visited
    }

    // the valid moves from a location that don't result in landing on an obstacle
    fn valid_moves(&self, pos: (usize, usize)) -> heapless::Vec<(usize, usize), 4> {
        let mut moves = heapless::Vec::from(adjacent(pos));
        moves.retain(|(x, y)| self.get((*x, *y)).unwrap() != b'#');
        moves
    }

    // get the value of a cell
    fn get(&self, (x, y): (usize, usize)) -> Option<u8> {
        self.cells.get(x + y * self.width).copied()
    }

    // Move one cell in the given direction if not obstructed
    fn move_one(&self, pos: (usize, usize), dir: Dir) -> (usize, usize) {
        let next = dir.move_one(pos);
        if let Some(cell) = self.get(next)
            && cell != b'#'
        {
            next
        } else {
            pos
        }
    }
}

impl FromStr for SubGrids {
    type Err = ();

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        // First pass to find the columns which split the grid into subgrids
        let mut boundaries = Vec::new();
        let width = s.lines().next().map(|l| l.as_bytes()).unwrap().len();
        for col in 0..width {
            if s.trim()
                .lines()
                .map(|l| l.as_bytes()[col])
                .all(|cell| cell == b'#')
            {
                boundaries.push(col);
            }
        }

        // Check that we have at least one subgrid, and the entire grid is bounded by obstacles
        assert!(boundaries.len() >= 2);
        assert!(boundaries.contains(&0));
        assert!(boundaries.contains(&(width - 1)));

        // Second pass to construct the subgrids
        let subgrids = boundaries
            .array_windows()
            .map(|[start, end]| {
                let width = end + 1 - start;
                let mut robot = None;
                let mut shelter = None;
                let cells = s
                    .trim()
                    .lines()
                    .enumerate()
                    .flat_map(|(y, l)| {
                        let row = &l.as_bytes()[*start..=*end];
                        for (x, b) in row.iter().enumerate() {
                            match b {
                                b'@' => {
                                    assert!(robot.is_none(), "more than one robot in a subgrid");
                                    robot = Some((x, y));
                                }
                                b'S' => {
                                    assert!(
                                        shelter.is_none(),
                                        "more than one shelter in a subgrid"
                                    );
                                    shelter = Some((x, y));
                                }
                                _ => {}
                            }
                        }
                        row.into_iter().copied()
                    })
                    .collect();
                SubGrid {
                    robot: robot.expect("there is a robot in the subgrid"),
                    shelter: shelter.expect("there is a shelter in the subgrid"),
                    width,
                    cells,
                }
            })
            .collect();

        Ok(SubGrids(subgrids))
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct PositionCtx {
    /// Cost to get here
    cost: usize,
    /// Heuristic for distance to the goal
    heuristic: Vec<usize>,
}

impl PartialOrd for PositionCtx {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        Some(self.cmp(other))
    }
}

impl Ord for PositionCtx {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        let mut distances_from_goal_by_furthest = self
            .heuristic
            .iter()
            .copied()
            .zip(other.heuristic.iter().copied())
            .rev();

        let (hs, ho) = distances_from_goal_by_furthest
            .next()
            .expect("always at least one distance");

        // compare by cost + distance of furthest robot from goal first
        match (self.cost + hs).cmp(&(other.cost + ho)) {
            std::cmp::Ordering::Equal => {}
            ord => return ord,
        }

        // In a tiebreak, keep comparing by next furthest distance until we run out of distances
        while let Some((hs, ho)) = distances_from_goal_by_furthest.next() {
            match hs.cmp(&ho) {
                std::cmp::Ordering::Equal => {}
                ord => return ord,
            }
        }

        std::cmp::Ordering::Equal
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
