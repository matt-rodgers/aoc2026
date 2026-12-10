use std::{collections::BTreeSet, fmt::Display, str::FromStr};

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
    let pt1 = input
        .trim()
        .split("\n\n")
        .map(|group| {
            let grid: Grid = group.parse().unwrap();
            grid.shortest_path()
        })
        .product();

    (pt1, 0)
}

struct Grid {
    robots: Vec<(usize, usize)>,
    rows: Vec<Vec<u8>>,
}

impl Grid {
    fn shortest_path(&self) -> usize {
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
        assert_eq!(0, pt2);
    }
}
