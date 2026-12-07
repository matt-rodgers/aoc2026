use std::collections::BTreeMap;

use crate::Aoc;

const INPUT: &str = include_str!("../inputs/07.in");

pub struct Day07;

impl Aoc for Day07 {
    fn run(&self) -> (String, String) {
        let (pt1, pt2) = run_on_input(INPUT, Some("X"));
        (
            format!("{},{}", pt1.0, pt1.1),
            format!("{},{}", pt2.0, pt2.1),
        )
    }
}

type Instructions<'a> = BTreeMap<&'a str, Vec<Operation<'a>>>;

fn run_on_input(input: &str, _pt2_target: Option<&str>) -> ((i64, i64), (i64, i64)) {
    let mut instructions = Instructions::new();
    for line in input.trim().lines() {
        let Instruction {
            destination,
            operation,
        } = Instruction::from_str_borrowed(line);

        // note we can have duplicate instructions for any given node
        instructions
            .entry(destination)
            .or_default()
            .push(operation);
    }

    let pt1 = get_coords_recurse(&instructions, "SHOVEL").expect("there is a pt1 solution");

    // TODO: pt2 needs a big matrix and gaussian elimination

    (pt1, (0, 0))
}

fn get_coords_recurse<'a>(instructions: &Instructions<'a>, point: &'a str) -> Option<(i64, i64)> {
    let ops = instructions.get(point)?;

    for op in ops {
        if let Some(coords) = apply_op_recurse(instructions, op) {
            return Some(coords);
        }
    }

    None
}

fn apply_op_recurse<'a>(instructions: &Instructions<'a>, op: &Operation) -> Option<(i64, i64)> {
    match op {
        Operation::AbsoluteLocation(coords) => Some(*coords),
        Operation::RelativeLocation {
            delta: (dx, dy),
            from,
        } => {
            let (xf, yf) = get_coords_recurse(instructions, from)?;
            Some((xf + dx, yf + dy))
        }
        Operation::EquidistantBetween { a, b } => {
            let (xa, ya) = get_coords_recurse(instructions, a)?;
            let (xb, yb) = get_coords_recurse(instructions, b)?;
            Some(((xa + xb) / 2, (ya + yb) / 2))
        }
    }
}

#[derive(Debug)]
struct Instruction<'a> {
    destination: &'a str,
    operation: Operation<'a>,
}

impl<'a> Instruction<'a> {
    fn from_str_borrowed(s: &'a str) -> Self {
        let (destination, operation) = s.split_once(" is ").unwrap();
        Self {
            destination,
            operation: Operation::from_str_borrowed(operation),
        }
    }
}

#[derive(Debug, Clone)]
enum Operation<'a> {
    AbsoluteLocation((i64, i64)),
    RelativeLocation { delta: (i64, i64), from: &'a str },
    EquidistantBetween { a: &'a str, b: &'a str },
}

impl<'a> Operation<'a> {
    fn from_str_borrowed(s: &'a str) -> Self {
        if s.starts_with("at ") {
            let (x, y) = s.trim_start_matches("at ").split_once(',').unwrap();
            let x = x.parse().unwrap();
            let y = y.parse().unwrap();
            Self::AbsoluteLocation((x, y))
        } else if s.starts_with("between ") {
            let (a, b) = s
                .trim_start_matches("between ")
                .split_once(" and ")
                .unwrap();
            Self::EquidistantBetween { a, b }
        } else {
            let (delta, from) = s.split_once(" from ").unwrap();
            let (dx, dy) = delta.split_once(',').unwrap();
            let dx = dx.parse().unwrap();
            let dy = dy.parse().unwrap();
            Self::RelativeLocation {
                delta: (dx, dy),
                from,
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE_INPUT: &str = include_str!("../inputs/07.ex");

    #[test]
    fn test_example() {
        let (pt1, _pt2) = run_on_input(EXAMPLE_INPUT, None);
        assert_eq!((10185, 13797), pt1);
    }
}
