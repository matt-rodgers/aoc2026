use std::{collections::BTreeSet, fmt::Display, str::FromStr};

use crate::Aoc;

const INPUT: &str = include_str!("../inputs/10.ex");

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
            (grid.shortest_path_pt1(), grid.shortest_path_pt2())
        })
        .fold((1, 1), |acc, val| (acc.0 * val.0, acc.1 * val.1));

    (pt1, pt2)
}

struct Grid {
    robots: Vec<(usize, usize)>,
    rows: Vec<Vec<u8>>,
}

impl Grid {
    fn shortest_path_pt1(&self) -> usize {
        // By inspecting the input, it's apparent that there is only one shelter reachable by each
        // robot, and it's not possible for any robot to reach another robot. So let's ignore this
        // possibility to keep things simple for now.
        self.robots
            .iter()
            .map(|pos| {
                self.shortest_path_single(*pos)
                    .expect("there is a solution")
            })
            .sum()
    }

    fn shortest_path_single(&self, start: (usize, usize)) -> Option<usize> {
        let mut visited = BTreeSet::from([start]);
        self.shortest_path_single_recurse(start, &mut visited)
    }

    fn shortest_path_single_recurse(
        &self,
        pos: (usize, usize),
        visited: &mut BTreeSet<(usize, usize)>,
    ) -> Option<usize> {
        // recursion end condition: we hit a 'S' cell
        let (x, y) = pos;
        if self.rows[y][x] == b'S' {
            return Some(visited.len());
        }

        visited.insert(pos);

        let mut lowest_cost = None;
        let moves = self.valid_moves(pos, visited);
        if moves.len() == 1 {
            // No need to make a copy of visited if there is only one move
            return self.shortest_path_single_recurse(moves[0], visited);
        }

        // Otherwise we (potentially) have choices to make
        for m in moves {
            let mut v = visited.clone();
            if let Some(cost) = self.shortest_path_single_recurse(m, &mut v) {
                match lowest_cost {
                    Some(c) if c < cost => {}
                    _ => lowest_cost = Some(cost),
                }
            }
        }

        // If there were no valid moves, this is still None
        lowest_cost
    }

    // the moves that are valid from the current position
    fn valid_moves(
        &self,
        pos: (usize, usize),
        visited: &BTreeSet<(usize, usize)>,
    ) -> heapless::Vec<(usize, usize), 4> {
        let mut moves = heapless::Vec::from(adjacent(pos));
        moves.retain(|(x, y)| self.rows[*y][*x] != b'#' && !visited.contains(&(*x, *y)));
        moves
    }

    fn shortest_path_pt2(&self) -> usize {
        // For part 2, we must move all robots at once. This needs a couple of changes:
        // - A move is valid if *any* robot moves somewhere, even if others are blocked
        // - A visited position includes positions of *all* robots - ie. a solution may include
        //   moves where all robots are in locations they have previously visited, provided that
        //   the layout of all robots together is unique and has not been seen before
        // - The end condition is *all* robots are on a 'S' cell at once.
        let mut visited: BTreeSet<BTreeSet<(usize, usize)>> = BTreeSet::new();
        let current_positions = self.robots.iter().cloned().collect();
        self.shortest_path_pt2_recurse(current_positions, &mut visited)
            .expect("there is a pt2 solution")
    }

    fn shortest_path_pt2_recurse(
        &self,
        current_positions: BTreeSet<(usize, usize)>,
        visited: &mut BTreeSet<BTreeSet<(usize, usize)>>,
    ) -> Option<usize> {
        // recursion end condition: all robots are on 'S' cell
        if current_positions
            .iter()
            .all(|(x, y)| self.rows[*y][*x] == b'S')
        {
            return Some(visited.len());
        }

        visited.insert(current_positions.clone());

        let mut lowest_cost = None;
        use Dir::*;
        for dir in [Up, Right, Down, Left] {
            let next = self.move_all_robots(current_positions.clone(), dir);
            println!("next positions: {next:?}");
            if !visited.contains(&next) {
                // This is a valid move
                let mut v = visited.clone();
                if let Some(cost) = self.shortest_path_pt2_recurse(next, &mut v) {
                    match lowest_cost {
                        Some(c) if c < cost => {}
                        _ => lowest_cost = Some(cost),
                    }
                }
            }
        }

        lowest_cost
    }

    fn move_all_robots(
        &self,
        current_positions: BTreeSet<(usize, usize)>,
        dir: Dir,
    ) -> BTreeSet<(usize, usize)> {
        current_positions
            .into_iter()
            .map(|(x, y)| {
                use Dir::*;
                let (xn, yn) = match dir {
                    Up => (x, y - 1),
                    Right => (x + 1, y),
                    Down => (x, y + 1),
                    Left => (x - 1, y),
                };
                if self.rows[yn][xn] == b'#' {
                    (x, y)
                } else {
                    (xn, yn)
                }
            })
            .collect()
    }
}

#[derive(Debug, Clone, Copy)]
enum Dir {
    Up,
    Right,
    Down,
    Left,
}

// The cells that are adjacent to this one
fn adjacent((x, y): (usize, usize)) -> [(usize, usize); 4] {
    [(x + 1, y), (x, y - 1), (x - 1, y), (x, y + 1)]
}

impl FromStr for Grid {
    type Err = ();

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let mut rows = Vec::new();
        let mut robots = Vec::new();
        for (y, line) in s.trim().lines().enumerate() {
            robots.extend(
                line.as_bytes()
                    .iter()
                    .enumerate()
                    .filter_map(|(x, c)| if *c == b'@' { Some((x, y)) } else { None }),
            );
            rows.push(line.as_bytes().into());
        }
        Ok(Grid { robots, rows })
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
