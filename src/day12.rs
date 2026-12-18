use std::{cmp::Reverse, collections::BTreeMap, str::FromStr};

use priority_queue::PriorityQueue;

use crate::Aoc;

const INPUT: &str = include_str!("../inputs/12.in");

pub struct Day12;

impl Aoc for Day12 {
    fn run(&self) -> (String, String) {
        let (pt1, pt2) = run_on_input(INPUT);
        (pt1.to_string(), pt2.to_string())
    }
}

fn run_on_input(input: &str) -> (usize, usize) {
    let rooms = rooms(input);
    let mundane_costs = all_mundane_costs(&rooms);

    // First recirsive -> mundane level
    let mut rc = all_recursive_costs(&rooms, &mundane_costs);

    // The other eight levels
    for _ in 0..8 {
        let new_rc = all_recursive_costs(&rooms, &rc);
        rc = new_rc;
    }

    let pt1 = rc
        .get(&b'T')
        .expect("room 'T' exists")
        .get(&Path {
            entry: Side::Left,
            exit: Side::Right,
        })
        .expect("there is a path from L -> R")
        // Subtract one as we start on entry cell and finish on exit cell, no need to account for
        // the extra step on entering/exiting grid
        - 1;

    (pt1, 0)
}

fn rooms(input: &str) -> BTreeMap<u8, Room> {
    input
        .trim()
        .split("\n\n\n")
        .map(|section| {
            let room: Room = section.parse().unwrap();
            (room.name, room)
        })
        .collect()
}

fn all_mundane_costs(rooms: &BTreeMap<u8, Room>) -> BTreeMap<u8, BTreeMap<Path, usize>> {
    rooms
        .iter()
        .map(|(name, room)| (*name, room.mundane.mundane_costs()))
        .collect()
}

fn all_recursive_costs(
    rooms: &BTreeMap<u8, Room>,
    previous_level: &BTreeMap<u8, BTreeMap<Path, usize>>,
) -> BTreeMap<u8, BTreeMap<Path, usize>> {
    rooms
        .iter()
        .map(|(name, room)| (*name, room.recursive.recursive_costs(previous_level)))
        .collect()
}

struct Room {
    name: u8,
    recursive: Grid,
    mundane: Grid,
}

impl FromStr for Room {
    type Err = ();

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let parts: Vec<&str> = s.split("\n\n").collect();
        let [name, recursive, mundane] = parts.as_slice() else {
            panic!("wrong parts to make a room");
        };

        let name = name
            .strip_prefix(r#"Room ""#)
            .unwrap()
            .strip_suffix(r#"":"#)
            .unwrap()
            .as_bytes();
        assert_eq!(name.len(), 1);
        let name = name[0];

        let recursive: Grid = recursive.parse().unwrap();
        let mundane: Grid = mundane.parse().unwrap();

        Ok(Room {
            name,
            recursive,
            mundane,
        })
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
enum Side {
    Top,
    Right,
    Bottom,
    Left,
}

impl Side {
    fn opposite(self) -> Self {
        use Side::*;
        match self {
            Top => Bottom,
            Right => Left,
            Bottom => Top,
            Left => Right,
        }
    }
}

struct Grid {
    width: usize,
    height: usize,
    cells: Vec<u8>,
}

impl Grid {
    fn get(&self, x: usize, y: usize) -> Option<u8> {
        self.cells.get(y * self.width + x).copied()
    }

    fn coords(&self, side: Side) -> (usize, usize) {
        match side {
            Side::Top => (self.width / 2, 0),
            Side::Right => (self.width - 1, self.height / 2),
            Side::Bottom => (self.width / 2, self.height - 1),
            Side::Left => (0, self.height / 2),
        }
    }

    fn min_steps_mundane(&self, from: (usize, usize), to: (usize, usize)) -> Option<usize> {
        let mut unvisited: PriorityQueue<(usize, usize), Reverse<usize>> = PriorityQueue::new();
        unvisited.push(from, Reverse(0));
        let mut visited = BTreeMap::new();

        while let Some((node, Reverse(cost))) = unvisited.pop() {
            // finish early rather than visiting all nodes if we reached the goal
            if node == to {
                // +1 since we need to account for either the cost to move into the grid or out of
                // it, not just cost moving within the grid.
                return Some(cost + 1);
            }

            visited.insert(node, cost);

            let (x, y) = node;
            for (xn, yn) in neigbours(x, y) {
                // Is this a valid move?
                if self.get(xn, yn) == Some(b'.') && !visited.contains_key(&(xn, yn)) {
                    unvisited.push((xn, yn), Reverse(cost + 1));
                }
            }
        }

        None
    }

    /// Costs of moving from any side to any other side in the mundane grid. Relies on there only
    /// being one entry/exit on each side, located in the centre of that side.
    fn mundane_costs(&self) -> BTreeMap<Path, usize> {
        use Side::*;
        [
            (Left, Top),
            (Left, Right),
            (Left, Bottom),
            (Bottom, Right),
            (Top, Right),
            (Top, Bottom),
        ]
        .into_iter()
        .flat_map(|(a, b)| {
            let ca = self.coords(a);
            let cb = self.coords(b);
            let cost = self.min_steps_mundane(ca, cb);
            [
                (Path { entry: a, exit: b }, cost),
                (Path { entry: b, exit: a }, cost),
            ]
            .into_iter()
        })
        .filter_map(|(path, maybe_cost)| maybe_cost.map(|cost| (path, cost)))
        .collect()
    }

    fn min_steps_recursive(
        &self,
        previous_level: &BTreeMap<u8, BTreeMap<Path, usize>>,
        from: (Side, (usize, usize)),
        to: ((usize, usize), Side),
    ) -> Option<usize> {
        let (to, exit) = to;
        // map key is (entry, (x, y)), as passing through a node has a different cost depending on
        // what side we entered it from
        let mut unvisited: PriorityQueue<(Side, (usize, usize)), Reverse<usize>> =
            PriorityQueue::new();
        unvisited.push(from, Reverse(0));
        let mut visited = BTreeMap::new();

        while let Some(((entry, node), Reverse(cost))) = unvisited.pop() {
            visited.insert((entry, node), cost);

            let (x, y) = node;
            let current_cell = self.get(x, y).expect("current cell must exist");

            for ((xn, yn), exit) in neigbors_with_exit(x, y) {
                let next_entry = exit.opposite();
                if let Some(_next_cell) = self.get(xn, yn)
                    && !visited.contains_key(&(next_entry, (xn, yn)))
                {
                    if let Some(marginal_cost) = previous_level
                        .get(&current_cell)
                        .unwrap()
                        .get(&Path { entry, exit })
                    {
                        unvisited.push((next_entry, (xn, yn)), Reverse(cost + marginal_cost));
                    }
                }
            }
        }

        // we can't return early the first time we hit the `to` node, as there may be a better
        // path by entering it from a different direction. So wait until we have visited all nodes,
        // then lookup the end node with each of the three possible entry directions, and pick the
        // lowest.
        let mut cost = None;
        for entry in [Side::Top, Side::Right, Side::Bottom, Side::Left] {
            if entry != exit {
                if let Some(c) = visited.get(&(entry, to)) {
                    // At this point we only have the cost to *reach* the recursive cell at which
                    // our exit is located. But to actually get to the exit, we must traverse that
                    // cell from entry -> exit and add that path segment to the cost.
                    let (x, y) = to;
                    let current_cell = self.get(x, y).expect("'to' cell must exist");
                    let Some(marginal_cost) = previous_level
                        .get(&current_cell)
                        .unwrap()
                        .get(&Path { entry, exit })
                    else {
                        continue;
                    };

                    let total_cost = *c + marginal_cost;

                    match cost {
                        None => cost = Some(total_cost),
                        Some(existing) if existing > total_cost => cost = Some(total_cost),
                        _ => {}
                    }
                }
            }
        }

        cost
    }

    /// Costs of moving from any side to any other side in the recursive grid, given the costs
    /// of moving through each path in every room in the level below. Relies on there being one
    /// entry/exit on each side, located in the centre of that side.
    fn recursive_costs(
        &self,
        previous_level: &BTreeMap<u8, BTreeMap<Path, usize>>,
    ) -> BTreeMap<Path, usize> {
        use Side::*;
        [
            (Left, Top),
            (Left, Right),
            (Left, Bottom),
            (Bottom, Right),
            (Top, Right),
            (Top, Bottom),
        ]
        .into_iter()
        .flat_map(|(a, b)| {
            let ca = self.coords(a);
            let cb = self.coords(b);
            let cost = self.min_steps_recursive(previous_level, (a, ca), (cb, b));
            [
                (Path { entry: a, exit: b }, cost),
                (Path { entry: b, exit: a }, cost),
            ]
            .into_iter()
        })
        .filter_map(|(path, maybe_cost)| maybe_cost.map(|cost| (path, cost)))
        .collect()
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
struct Path {
    entry: Side,
    exit: Side,
}

fn neigbours(x: usize, y: usize) -> heapless::Vec<(usize, usize), 4> {
    let mut v = heapless::Vec::new();
    v.push((x + 1, y)).unwrap();
    v.push((x, y + 1)).unwrap();
    if x > 0 {
        v.push((x - 1, y)).unwrap();
    }
    if y > 0 {
        v.push((x, y - 1)).unwrap();
    }
    v
}

fn neigbors_with_exit(x: usize, y: usize) -> heapless::Vec<((usize, usize), Side), 4> {
    use Side::*;
    let mut v = heapless::Vec::new();
    v.push(((x + 1, y), Right)).unwrap();
    v.push(((x, y + 1), Bottom)).unwrap();
    if x > 0 {
        v.push(((x - 1, y), Left)).unwrap();
    }
    if y > 0 {
        v.push(((x, y - 1), Top)).unwrap();
    }
    v
}

impl FromStr for Grid {
    type Err = ();

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let mut width = 0;
        let mut height = 0;
        let cells: Vec<u8> = s
            .lines()
            .flat_map(|line| {
                width = line.len();
                height += 1;
                line.as_bytes().into_iter().copied()
            })
            .collect();
        assert_eq!(width * height, cells.len());
        Ok(Grid {
            width,
            height,
            cells,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE_INPUT: &str = include_str!("../inputs/12.ex");

    #[test]
    fn test_example() {
        let (pt1, pt2) = run_on_input(EXAMPLE_INPUT);
        assert_eq!(19472200, pt1);
        assert_eq!(0, pt2);
    }

    const EXAMPLE_MUNDANE: &str = r#"
##.##
##..#
..#..
#..##
##.##"#;

    #[test]
    fn mundane_cost() {
        let g: Grid = EXAMPLE_MUNDANE.trim().parse().unwrap();

        assert_eq!(g.min_steps_mundane((2, 0), (4, 2)), Some(5));
        assert_eq!(g.min_steps_mundane((2, 0), (2, 4)), None);
        assert_eq!(g.min_steps_mundane((2, 0), (0, 2)), None);
        assert_eq!(g.min_steps_mundane((0, 2), (2, 4)), Some(5));
    }

    #[test]
    fn mundane_costs() {
        let g: Grid = EXAMPLE_MUNDANE.trim().parse().unwrap();
        let costs = g.mundane_costs();

        use Side::*;

        // There are 4 valid paths: Top -> Right, Left -> Bottom, and both reversed.
        assert_eq!(costs.len(), 4);
        assert_eq!(
            costs.get(&Path {
                entry: Top,
                exit: Right
            }),
            Some(5).as_ref()
        );
        assert_eq!(
            costs.get(&Path {
                entry: Right,
                exit: Top
            }),
            Some(5).as_ref()
        );
        assert_eq!(
            costs.get(&Path {
                entry: Left,
                exit: Bottom
            }),
            Some(5).as_ref()
        );
        assert_eq!(
            costs.get(&Path {
                entry: Bottom,
                exit: Left
            }),
            Some(5).as_ref()
        );
    }

    #[test]
    fn recursive_costs_one_level() {
        let rooms = rooms(EXAMPLE_INPUT);
        let mundane_costs = all_mundane_costs(&rooms);
        let room_to_test = rooms.get(&b'T').unwrap();
        let rc = room_to_test.recursive.recursive_costs(&mundane_costs);

        use Side::*;
        assert_eq!(rc.len(), 2);

        // NOTE: a cost of 40 is given for this example. But that is only valid if this were to
        // be the top level, as at the top level we start on the entry cell and finish on the exit
        // cell. But at previous levels we need to account for 1 additional step to get in/out of
        // the grid. We account for this additional step in the map, and will just subtract it at
        // the top level.
        assert_eq!(
            rc.get(&Path {
                entry: Left,
                exit: Right
            }),
            Some(&41)
        );
        assert_eq!(
            rc.get(&Path {
                entry: Right,
                exit: Left
            }),
            Some(&41)
        );
    }
}
