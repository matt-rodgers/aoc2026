use num::Rational64;
use std::{
    collections::{BTreeMap, BTreeSet},
    fmt::Display,
};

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

fn run_on_input(input: &str, pt2_target: Option<&str>) -> ((i64, i64), (Rational64, Rational64)) {
    let mut instructions = Instructions::new();
    for line in input.trim().lines() {
        let Instruction {
            destination,
            operation,
        } = Instruction::from_str_borrowed(line);

        // note we can have duplicate instructions for any given node
        instructions.entry(destination).or_default().push(operation);
    }

    let pt1 = get_coords_recurse(&instructions, "SHOVEL").expect("there is a pt1 solution");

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
    let mut linear_equations = into_linear_equations(instructions);

    linear_equations.make_row_echelon_form();
    linear_equations.eliminate_above_diagonal();
    let pt2 = match pt2_target {
        Some(target) => linear_equations
            .get_label(target)
            .expect("pt2 has a solution"),
        None => (Rational64::ZERO, Rational64::ZERO),
    };

    (pt1, pt2)
}

struct LinearEquations<'a> {
    column_labels: Vec<&'a str>,
    rows: Vec<Row>,
}

impl<'a> LinearEquations<'a> {
    /// Make the matrix into row-echelon form
    fn make_row_echelon_form(&mut self) {
        let mut row_idx = 0;
        let mut col_idx = 0;

        while row_idx < self.rows.len() {
            col_idx = self.swap_next_row(row_idx, col_idx);
            if col_idx == self.rows[0].cells.len() {
                // We have no more nonzero rows
                break;
            }

            self.make_leading_one(row_idx, col_idx);
            self.eliminate_nonzero_below(row_idx, col_idx);
            row_idx += 1;
        }
    }

    /// Once the matrix is in row-echelon form, eliminate any nonzero values above the diagonal
    fn eliminate_above_diagonal(&mut self) {
        let mut row_idx = self.rows.len() - 1;
        while row_idx > 0 {
            self.eliminate_above_row(row_idx);
            row_idx -= 1;
        }
    }

    /// Once the matrix has been converted to row-echelon AND any nonzero values above the diagonal
    /// eliminated, this method may be called to get the value of a label. Can return None in case
    /// the equations have no solution or many solutions for this label.
    fn get_label(&self, label: &'a str) -> Option<(Rational64, Rational64)> {
        let col_idx = self.column_labels.binary_search(&label).ok()?;

        // Scan the column until we find a row containing a one in this position
        for row in self.rows.iter() {
            if row.cells[col_idx] == Rational64::ONE {
                // There is only a unique solution if all other values in this row are zeros
                if row.cells[..col_idx]
                    .iter()
                    .chain(row.cells[col_idx + 1..].iter())
                    .all(|v| *v == Rational64::ZERO)
                {
                    return Some(row.coords);
                }
            }
        }

        None
    }

    /// Eliminate any nonzero values above this row, in the column containing this row's leading one
    /// (if any)
    fn eliminate_above_row(&mut self, row_idx: usize) {
        if let Some(col_idx) = self.rows[row_idx]
            .cells
            .iter()
            .position(|cell| *cell == Rational64::ONE)
        {
            let (rows_above, ref_row) = self.rows[..row_idx + 1].split_at_mut(row_idx);
            let ref_row = &ref_row[0];

            for row in rows_above.iter_mut() {
                let col_val = row.cells[col_idx];
                if col_val != Rational64::ZERO {
                    *row -= &(ref_row.clone() * col_val);
                }
            }
        }
    }

    /// swap a row as needed so that row_idx contains a nonzero value in col_idx (or the first
    /// column after col_idx that contains a nonzero value at or below row_idx if needed). Returns
    /// the col_idx at which the nonzero value is.
    fn swap_next_row(&mut self, row_idx: usize, mut col_idx: usize) -> usize {
        while col_idx < self.rows[0].cells.len() {
            if let Some(ri) = self.rows[row_idx..]
                .iter()
                .map(|row| row.cells[col_idx])
                .position(|n| n != Rational64::ZERO)
                .map(|p| p + row_idx)
            {
                self.rows.swap(row_idx, ri);
                break;
            }

            col_idx += 1;
        }

        col_idx
    }

    /// Make the leading element of this row equal to 1
    fn make_leading_one(&mut self, row_idx: usize, col_idx: usize) {
        let row = &mut self.rows[row_idx];
        let multiplier = Rational64::ONE / row.cells[col_idx];
        if multiplier != Rational64::ONE {
            *row *= multiplier;
        }
    }

    /// Eliminate any nonzero values in col_idx below row_idx
    fn eliminate_nonzero_below(&mut self, row_idx: usize, col_idx: usize) {
        if row_idx >= self.rows.len() {
            return;
        }

        let (ref_row, rows_below) = self.rows[row_idx..].split_at_mut(1);
        let ref_row = &ref_row[0];

        for row in rows_below.iter_mut() {
            if row.cells[col_idx] != Rational64::ZERO {
                *row -= &(ref_row.clone() * row.cells[col_idx]);
            }
        }
    }
}

impl<'a> Display for LinearEquations<'a> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        for row in self.rows.iter() {
            writeln!(f, "{row}")?;
        }
        Ok(())
    }
}

#[derive(Clone)]
struct Row {
    cells: Vec<Rational64>,
    coords: (Rational64, Rational64),
}

impl Display for Row {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        for cell in self.cells.iter() {
            write!(f, "{cell:>5},")?;
        }
        write!(f, " | ({:>5},{:>5})", self.coords.0, self.coords.1)
    }
}

impl std::ops::Add<&Row> for Row {
    type Output = Self;

    fn add(self, rhs: &Row) -> Self::Output {
        Row {
            cells: self
                .cells
                .into_iter()
                .zip(rhs.cells.iter())
                .map(|(cell, other)| cell + other)
                .collect(),
            coords: (self.coords.0 + rhs.coords.0, self.coords.1 + rhs.coords.1),
        }
    }
}

impl std::ops::Add for Row {
    type Output = Self;

    fn add(self, rhs: Self) -> Self::Output {
        self + &rhs
    }
}

impl std::ops::AddAssign<&Row> for Row {
    fn add_assign(&mut self, rhs: &Row) {
        for (cell, other) in self.cells.iter_mut().zip(rhs.cells.iter()) {
            *cell += *other;
        }
        self.coords.0 += rhs.coords.0;
        self.coords.1 += rhs.coords.1;
    }
}

impl std::ops::Sub<&Row> for Row {
    type Output = Self;

    fn sub(self, rhs: &Row) -> Self::Output {
        Row {
            cells: self
                .cells
                .into_iter()
                .zip(rhs.cells.iter())
                .map(|(cell, other)| cell - other)
                .collect(),
            coords: (self.coords.0 - rhs.coords.0, self.coords.1 - rhs.coords.1),
        }
    }
}

impl std::ops::Sub for Row {
    type Output = Self;

    fn sub(self, rhs: Self) -> Self::Output {
        self - &rhs
    }
}

impl std::ops::SubAssign<&Row> for Row {
    fn sub_assign(&mut self, rhs: &Row) {
        for (cell, other) in self.cells.iter_mut().zip(rhs.cells.iter()) {
            *cell -= *other;
        }
        self.coords.0 -= rhs.coords.0;
        self.coords.1 -= rhs.coords.1;
    }
}

impl std::ops::AddAssign for Row {
    fn add_assign(&mut self, rhs: Self) {
        *self += &rhs;
    }
}

impl std::ops::Mul<Rational64> for Row {
    type Output = Self;

    fn mul(self, rhs: Rational64) -> Self::Output {
        Row {
            cells: self.cells.into_iter().map(|c| c * rhs).collect(),
            coords: (self.coords.0 * rhs, self.coords.1 * rhs),
        }
    }
}

impl std::ops::MulAssign<Rational64> for Row {
    fn mul_assign(&mut self, rhs: Rational64) {
        for cell in self.cells.iter_mut() {
            *cell *= rhs;
        }
        self.coords.0 *= rhs;
        self.coords.1 *= rhs;
    }
}

fn into_row<'a>(column_labels: &[&'a str], inst: Instruction) -> Row {
    let Instruction {
        destination,
        operation,
    } = inst;

    let mut cells = vec![Rational64::ZERO; column_labels.len()];
    let col_dest = column_index(column_labels, destination).unwrap();

    let coords = match operation {
        Operation::AbsoluteLocation((x, y)) => {
            // e.g. "A is at 3,4" -> A = (3,4)
            cells[col_dest] = Rational64::ONE;
            (Rational64::new(x, 1), Rational64::new(y, 1))
        }
        Operation::RelativeLocation {
            delta: (xd, yd),
            from,
        } => {
            // e.g. "B is +2,-3 from A" -> -A + B = (2,-3)
            let col_from = column_index(column_labels, from).unwrap();
            cells[col_dest] = Rational64::new(-1, 1);
            cells[col_from] = Rational64::ONE;
            (Rational64::new(xd, 1), Rational64::new(yd, 1))
        }
        Operation::EquidistantBetween { a, b } => {
            // e.g. "C is between A and B" -> -A/2 + -B/2 + C = (0,0)
            let col_a = column_index(column_labels, a).unwrap();
            let col_b = column_index(column_labels, b).unwrap();
            cells[col_a] = Rational64::new(-1, 2);
            cells[col_b] = Rational64::new(-1, 2);
            cells[col_dest] = Rational64::ONE;
            (Rational64::ZERO, Rational64::ZERO)
        }
    };

    Row { cells, coords }
}

fn column_index<'a>(column_labels: &[&'a str], label: &'a str) -> Option<usize> {
    column_labels.binary_search(&label).ok()
}

fn into_linear_equations<'a>(instructions: Instructions<'a>) -> LinearEquations<'a> {
    let column_labels: Vec<&'a str> = instructions
        .iter()
        .flat_map(|(label, ops)| {
            let mut labels = Vec::from([*label]);

            for op in ops {
                match op {
                    Operation::AbsoluteLocation(_) => {}
                    Operation::RelativeLocation { from, .. } => labels.push(*from),
                    Operation::EquidistantBetween { a, b } => {
                        labels.push(*a);
                        labels.push(*b);
                    }
                }
            }

            labels
        })
        // intermediate collection for de-duplication
        .collect::<BTreeSet<_>>()
        .into_iter()
        .collect();

    let rows = instructions
        .into_iter()
        .flat_map(|(destination, ops)| {
            ops.into_iter().map(|operation| {
                into_row(
                    &column_labels,
                    Instruction {
                        destination,
                        operation,
                    },
                )
            })
        })
        .collect();

    LinearEquations {
        column_labels,
        rows,
    }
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
