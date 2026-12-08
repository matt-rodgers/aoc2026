use std::collections::{BTreeMap, BTreeSet};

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
    let mut instructions_count = 0;
    let mut unique_variables = BTreeSet::<&str>::new();
    for line in input.trim().lines() {
        let Instruction {
            destination,
            operation,
        } = Instruction::from_str_borrowed(line);

        unique_variables.insert(destination);
        match operation {
            Operation::AbsoluteLocation(_) => {}
            Operation::RelativeLocation { delta: _, from } => {
                unique_variables.insert(from);
            }
            Operation::EquidistantBetween { a, b } => {
                unique_variables.insert(a);
                unique_variables.insert(b);
            }
        }

        // note we can have duplicate instructions for any given node
        instructions.entry(destination).or_default().push(operation);
        instructions_count += 1;
    }

    let pt1 = get_coords_recurse(&instructions, "SHOVEL").expect("there is a pt1 solution");

    println!(
        "there are {instructions_count} instructions, and {} unique variables",
        unique_variables.len()
    );

    // TODO: pt2 needs a big matrix and gaussian elimination
    //
    // see https://mathworld.wolfram.com/GaussianElimination.html
    //
    // From example, taking just A - F and expressing as linear equations:
    //   A is at 10606,13707
    //     -> A = (10606,13707)
    //   B is +17,-161 from A
    //     -> -A + B = (17,-161)
    //   C is -91,+60 from D
    //     -> -D + C = (-91,60)
    //   D is between E and B
    //     -> -B/2 + D -E/2 = (0,0)
    //   E is at 10379,13888
    //     -> E = (10379,13888)
    //
    // We can represent in matrix form like this (I've deliberately re-arranged two rows to show the
    // logic when we need to re-arrange them back again later):
    // [    1    0    0    0    0][A]   [(10606,13707)]
    // [    0    0    1   -1    0][C] = [(  -91,   60)]
    // [   -1    1    0    0    0][B]   [(   17, -161)]
    // [    0 -0.5    0    1 -0.5][D]   [(    0,    0)]
    // [    0    0    0    0    1][E]   [(10379,13888)]
    //
    // Convert to 'augmented matrix'
    // [    1    0    0    0    0 | (10606,13707)][A]
    // [    0    0    1   -1    0 | (  -91,   60)][C]
    // [   -1    1    0    0    0 | (   17, -161)][B]
    // [    0 -0.5    0    1 -0.5 | (    0,    0)][D]
    // [    0    0    0    0    1 | (10379,13888)][E]
    //
    // We want to convert to row-echelon form. For each row in turn (starting at the top), we want:
    // - the leading element to be 1
    // - all rows below it have a 0 in the column containing the leading 1
    //
    // Allowed operations are:
    // - swap any two rows
    // - multiply a row by any nonzero value
    // - add a multiple of one row to another
    //
    // Row 0:
    // Row itself is OK.
    // Eliminate any nonzero below it by adding row 0 to row 2
    // [    1    0    0    0    0 | (10606,13707)][A]
    // [    0    0    1   -1    0 | (  -91,   60)][C]
    // [    0    1    0    0    0 | (10623,13546)][B]
    // [    0 -0.5    0    1 -0.5 | (    0,    0)][D]
    // [    0    0    0    0    1 | (10379,13888)][E]
    //
    // Row 1:
    // There are rows below this that have an earlier leading nonzero value. So swap rows 1 and 2
    // (we could have swapped 1 and 3, but just picked the earlier one for convenience)
    // [    1    0    0    0    0 | (10606,13707)][A]
    // [    0    1    0    0    0 | (10623,13546)][B]
    // [    0    0    1   -1    0 | (  -91,   60)][C]
    // [    0 -0.5    0    1 -0.5 | (    0,    0)][D]
    // [    0    0    0    0    1 | (10379,13888)][E]
    // 
    // Now row itself is OK
    // Eliminate any nonzero below by adding 1/2 row 1 to row 3
    // [    1    0    0    0    0 | ( 10606,13707)][A]
    // [    0    1    0    0    0 | ( 10623,13546)][B]
    // [    0    0    1   -1    0 | (   -91,   60)][C]
    // [    0    0    0    1 -0.5 | (5311.5, 6773)][D]
    // [    0    0    0    0    1 | ( 10379,13888)][E]
    // 
    // We are now in row echelon form, can re-arrange back to the original form and back-substitute
    // from the bottom to find each value:
    // [    1    0    0    0    0][A] = [( 10606,13707)]
    // [    0    1    0    0    0][B] = [( 10623,13546)]
    // [    0    0    1   -1    0][C] = [(   -91,   60)]
    // [    0    0    0    1 -0.5][D] = [(5311.5, 6773)]
    // [    0    0    0    0    1][E] = [( 10379,13888)]
    // 
    // E = (10379,13888)
    // D - 0.5E = (5311.5,6773) -> D = (10501,13717)
    // C - D = (-91,60) -> C = (10592,13777)
    // B = (10623,13546)
    // A = (10606,13707)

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
