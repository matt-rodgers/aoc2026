use std::str::FromStr;

use crate::Aoc;

const INPUT: &str = include_str!("../inputs/03.in");

pub struct Day03;

impl Aoc for Day03 {
    fn run(&self) -> (String, String) {
        let (pt1, pt2) = run_on_input(INPUT);
        (pt1.to_string(), pt2.to_string())
    }
}

fn run_on_input(input: &str) -> (usize, usize) {
    let grid: Grid = input.parse().unwrap();

    let mut pt1 = 0;
    let mut pt2 = 0;

    for (y, row) in grid.rows.iter().enumerate() {
        for (x, is_tree) in row.iter().enumerate() {
            if !is_tree {
                continue;
            }

            // Taking current position as the top left corner of a square, try all possible squares
            // that fit within the grid and see if they have a tree in each of the other three
            // corners.
            let remaining_x = grid.width - x;
            let remaining_y = grid.height - y;
            let max_square_side = remaining_y.min(remaining_x);
            if max_square_side < 2 {
                continue;
            }

            for i in 1.. {
                let mut any_coordinates_in_grid = false;

                match square_exists(&grid, (x, y), i) {
                    Some(true) => {
                        // counts for both parts
                        pt1 += 1;
                        pt2 += 1;
                        any_coordinates_in_grid = true;
                    }
                    Some(false) => any_coordinates_in_grid = true,
                    None => {}
                }

                // For part 2, also try all of the possible rotations, up to but not including the
                // point where the 'top right' corner becomes vertically below the 'top left'. For
                // rotations, we treat the side length of the square as manhattan distance.
                for n in (1..i).rev() {
                    let (dx, dy) = (i - n, n);
                    match rotated_square_exists(&grid, (x, y), (dx, dy)) {
                        Some(true) => {
                            pt2 += 1;
                            any_coordinates_in_grid = true;
                        }
                        Some(false) => any_coordinates_in_grid = true,
                        None => {}
                    }
                }

                if !any_coordinates_in_grid {
                    break;
                }
            }
        }
    }

    (pt1, pt2)
}

/// Ok(true) if square exists
/// Ok(false) if grid squares exist but at least one is not a tree
/// None if any checked grid square did not exist
fn square_exists(grid: &Grid, top_left: (usize, usize), size: usize) -> Option<bool> {
    let (x, y) = top_left;
    let positions = [(x + size, y), (x, y + size), (x + size, y + size)];
    for (xn, yn) in positions {
        if !*grid.rows.get(yn)?.get(xn)? {
            return Some(false);
        }
    }

    Some(true)
}

/// Ok(true) if rotated square exists
/// Ok(false) if grid squares exist but at least one is not a tree
/// None if any checked grid square did not exist
fn rotated_square_exists(
    grid: &Grid,
    top_left: (usize, usize),
    rotation: (usize, usize),
) -> Option<bool> {
    let (x, y) = top_left;
    let (dx, dy) = rotation;

    let top_right = (x + dx, y + dy);
    let bottom_right = (top_right.0.checked_sub(dy)?, top_right.1 + dx);
    let bottom_left = (
        bottom_right.0.checked_sub(dx)?,
        bottom_right.1.checked_sub(dy)?,
    );

    let positions = [top_right, bottom_right, bottom_left];

    for (xn, yn) in positions {
        if !*grid.rows.get(yn)?.get(xn)? {
            return Some(false);
        }
    }

    Some(true)
}

#[derive(Debug)]
struct Grid {
    width: usize,
    height: usize,
    rows: Vec<Vec<bool>>,
}

impl FromStr for Grid {
    type Err = ();

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let s = s.trim();

        let mut width = None;
        let mut height = 0;
        let mut rows = Vec::new();

        for row in s.lines() {
            match width {
                None => width = Some(row.len()),
                Some(existing) => assert_eq!(existing, row.len()),
            }

            rows.push(
                row.chars()
                    .map(|c| match c {
                        '.' => false,
                        '#' => true,
                        _ => panic!("unknown grid item"),
                    })
                    .collect(),
            );

            height += 1;
        }

        Ok(Grid {
            width: width.unwrap(),
            height,
            rows,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE_INPUT: &str = include_str!("../inputs/03.ex");
    const EXAMPLE_INPUT_2: &str = include_str!("../inputs/03_2.ex");

    #[test]
    fn test_example() {
        let (pt1, pt2) = run_on_input(EXAMPLE_INPUT);
        assert_eq!(5, pt1);

        // not explicitly in the example, but by inspection contains a large diagonal square for
        // part 2
        assert_eq!(6, pt2);
    }

    #[test]
    fn test_example_2() {
        let (_, pt2) = run_on_input(EXAMPLE_INPUT_2);
        assert_eq!(6, pt2);
    }
}
