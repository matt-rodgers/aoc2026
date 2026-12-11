use std::{ops::RangeInclusive, str::FromStr};

use crate::Aoc;

const INPUT: &str = include_str!("../inputs/11.in");

pub struct Day11;

impl Aoc for Day11 {
    fn run(&self) -> (String, String) {
        let (pt1, pt2) = run_on_input(INPUT);
        (pt1.to_string(), pt2.to_string())
    }
}

fn run_on_input(input: &str) -> (i64, usize) {
    let pt1 = input
        .trim()
        .lines()
        .map(|line| line.parse::<Instruction>().unwrap())
        .fold(2026, |acc, inst| inst.apply_to(acc));

    let pt2 = input
        .trim()
        .lines()
        .rev()
        .map(|line| line.parse::<Instruction>().unwrap())
        .fold(vec![2026..=2026], |acc, inst| {
            merge_ranges(
                acc.into_iter()
                    .flat_map(|range| inst.reverse(range).into_iter())
                    .collect(),
            )
        })
        // We now have all of the ranges, count the included items
        .into_iter()
        .map(|range| range.count())
        .sum();

    (pt1, pt2)
}

#[derive(Debug, Clone)]
struct Instruction {
    operation: Operation,
    precondition: Option<PreCondition>,
}

impl Instruction {
    fn apply_to(&self, acc: i64) -> i64 {
        let Instruction {
            operation,
            precondition,
        } = self;

        if let Some(cond) = precondition
            && !cond.is_met(acc)
        {
            acc
        } else {
            operation.apply_to(acc)
        }
    }

    fn reverse(&self, range: RangeInclusive<i64>) -> Vec<RangeInclusive<i64>> {
        let Instruction {
            operation,
            precondition,
        } = self;

        // apply the reverse operation to each end of the range
        let a = operation.apply_reverse(*range.start());
        let b = operation.apply_reverse(*range.end());
        let r_op_undone = a.min(b)..=a.max(b);

        // Easy option: no precondition, just return the computed range
        let Some(cond) = precondition else {
            return vec![r_op_undone];
        };

        let mut ranges = Vec::new();

        // Any portion of the given range that does *not* meet the precondition could have been a
        // valid input, as it would be passed through unchanged.
        match cond {
            PreCondition::GreaterThan(boundary) => {
                if range.end() <= boundary {
                    // e.g. condition '> 5', range 1..=5 -> no part of range meets condition
                    ranges.push(range.clone());
                } else if range.contains(&(boundary + 1)) {
                    // e.g. condition '> 5', range 1..=7 -> 6..=7 meets condition, 1..=5 does not
                    ranges.push(*range.start()..=*boundary);
                } else {
                    // e.g. condition '> 5', range 6..=12 -> all meets condition
                }
            }
            PreCondition::LessThan(boundary) => {
                if range.start() >= boundary {
                    // e.g. condition '< 5', range 5..=8 -> no part of range meets condition
                    ranges.push(range.clone());
                } else if range.contains(boundary) {
                    // e.g. condition '< 5', range 1..=8 -> 1..=4 meets condition, 5..=8 does not
                    ranges.push(*boundary..=*range.end());
                } else {
                    // e.g. condition '< 5', range 1..=4 -> all meets condition
                }
            }
        }

        // Now looking at the range with the reversed operation applied, the output could have been
        // produced by any portion of the range the *did* meet the precondition.
        match cond {
            PreCondition::GreaterThan(boundary) => {
                if r_op_undone.end() <= boundary {
                    // e.g. condition '> 5', range 1..=5 -> no part of range meets condition
                } else if r_op_undone.contains(&(boundary + 1)) {
                    // e.g. condition '> 5', range 1..=7 -> 6..=7 meets condition, 1..=5 does not
                    ranges.push((boundary + 1)..=*r_op_undone.end());
                } else {
                    // e.g. condition '> 5', range 6..=12 -> all meets condition
                    ranges.push(r_op_undone);
                }
            }
            PreCondition::LessThan(boundary) => {
                if r_op_undone.start() >= boundary {
                    // e.g. condition '< 5', range 5..=8 -> no part of range meets condition
                } else if r_op_undone.contains(boundary) {
                    // e.g. condition '< 5', range 1..=8 -> 1..=4 meets condition, 5..=8 does not
                    ranges.push(*r_op_undone.start()..=(boundary - 1));
                } else {
                    // e.g. condition '< 5', range 1..=4 -> all meets condition
                    ranges.push(r_op_undone);
                }
            }
        }

        ranges
    }
}

fn merge_ranges(mut ranges: Vec<RangeInclusive<i64>>) -> Vec<RangeInclusive<i64>> {
    ranges.sort_unstable_by_key(|r| *r.start());
    let mut out = Vec::new();
    let mut iter = ranges.into_iter();
    let mut curr = iter.next().expect("if no ranges, then no solution");

    while let Some(r) = iter.next() {
        if *r.start() <= curr.end() + 1 {
            curr = *curr.start()..=*r.end().max(curr.end());
        } else {
            out.push(curr);
            curr = r;
        }
    }

    out.push(curr);
    out
}

#[derive(Debug, Clone, Copy)]
enum Operation {
    Add(i64),
    Subtract(i64),
}

impl Operation {
    fn apply_to(self, acc: i64) -> i64 {
        match self {
            Operation::Add(n) => acc + n,
            Operation::Subtract(n) => n - acc,
        }
    }

    fn apply_reverse(self, acc: i64) -> i64 {
        match self {
            Operation::Add(n) => acc - n,
            Operation::Subtract(n) => n - acc,
        }
    }
}

#[derive(Debug, Clone, Copy)]
enum PreCondition {
    GreaterThan(i64),
    LessThan(i64),
}

impl PreCondition {
    fn is_met(self, acc: i64) -> bool {
        match self {
            PreCondition::GreaterThan(n) => acc > n,
            PreCondition::LessThan(n) => acc < n,
        }
    }
}

impl FromStr for Instruction {
    type Err = ();

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let s = s.trim().strip_prefix("acc = ").unwrap();
        let parts: Vec<_> = s.split_whitespace().collect();

        let (operation, rest) = match parts.as_slice() {
            ["acc", "+", n, rest @ ..] => (Operation::Add(n.parse().unwrap()), rest),
            [n, "-", "acc", rest @ ..] => (Operation::Subtract(n.parse().unwrap()), rest),
            other => panic!("{other:?} is not a valid instruction"),
        };

        let precondition = match rest {
            [] => None,
            ["if", "acc", ">", n] => Some(PreCondition::GreaterThan(n.parse().unwrap())),
            ["if", "acc", "<", n] => Some(PreCondition::LessThan(n.parse().unwrap())),
            other => panic!("{other:?} is not a valid precondition"),
        };

        Ok(Instruction {
            operation,
            precondition,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE_INPUT: &str = include_str!("../inputs/11.ex");

    #[test]
    fn test_example() {
        let (pt1, pt2) = run_on_input(EXAMPLE_INPUT);
        assert_eq!(3545, pt1);
        assert_eq!(40, pt2);
    }

    #[test]
    fn reverse_instruction_add_no_condition() {
        let ranges = "acc = acc + 513"
            .parse::<Instruction>()
            .unwrap()
            .reverse(513..=523);
        assert_eq!(ranges.len(), 1);
        assert_eq!(ranges[0], 0..=10);
    }

    #[test]
    fn reverse_instruction_sub_no_condition() {
        let ranges = "acc = 1538 - acc"
            .parse::<Instruction>()
            .unwrap()
            .reverse(1528..=1538);
        assert_eq!(ranges.len(), 1);
        assert_eq!(ranges[0], 0..=10);
    }

    #[test]
    fn reverse_instruction_add_with_condition() {
        let instruction = "acc = acc + 48 if acc < 460"
            .parse::<Instruction>()
            .unwrap();

        // Only one possible way to make this
        let ranges = instruction.reverse(508..=518);
        assert_eq!(ranges.len(), 1);
        assert_eq!(ranges[0], 508..=518);

        // This could have been made by passing through 500..=507 unchanged (as it does not meet the
        // condition), or passing in 452..=459 which does meet the condition
        let ranges = instruction.reverse(500..=507);
        assert_eq!(ranges.len(), 2);
        assert!(ranges.contains(&(500..=507)));
        assert!(ranges.contains(&(452..=459)));

        // There's two ways to make this, but it requires ranges to be split rather than passed
        // straight through
        let ranges = instruction.reverse(500..=518);
        assert_eq!(ranges.len(), 2);
        assert!(ranges.contains(&(452..=459)));
        assert!(ranges.contains(&(500..=518)));
    }

    #[test]
    fn reverse_instruction_sub_with_condition() {
        let instruction = "acc = 10 - acc if acc > 100"
            .parse::<Instruction>()
            .unwrap();

        // Only one possible way to make this
        let ranges = instruction.reverse(1..=10);
        assert_eq!(ranges.len(), 1);
        assert_eq!(ranges[0], 1..=10);

        // It's not possible to make this: input < 100 is unchanged, input > 100 gives a large
        // negative output
        let ranges = instruction.reverse(1000..=1010);
        assert_eq!(ranges.len(), 0);

        // Two ways to make this
        let ranges = instruction.reverse(-120..=-110);
        assert_eq!(ranges.len(), 2);
        assert!(ranges.contains(&(-120..=-110)));
        assert!(ranges.contains(&(120..=130)));
    }

    #[test]
    fn merge_ranges_unchanged() {
        let merged = merge_ranges(vec![0..=10, 20..=30, 40..=50]);
        assert_eq!(merged, vec![0..=10, 20..=30, 40..=50]);
    }

    #[test]
    fn merge_ranges_adjacent() {
        let merged = merge_ranges(vec![1..=1, 2..=2, 3..=3]);
        assert_eq!(merged, vec![1..=3]);
    }

    #[test]
    fn merge_ranges_overlapping() {
        let merged = merge_ranges(vec![1..=10, 3..=17, 12..=100]);
        assert_eq!(merged, vec![1..=100]);
    }

    #[test]
    fn merge_ranges_contained() {
        let merged = merge_ranges(vec![0..=100, 3..=5]);
        assert_eq!(merged, vec![0..=100]);
    }

    #[test]
    fn merge_ranges_unsorted() {
        let merged = merge_ranges(vec![5..=7, 3..=5, 100..=120, -67..=-23, 99..=1000, 1..=1]);
        assert_eq!(merged, vec![-67..=-23, 1..=1, 3..=7, 99..=1000]);
    }

    #[test]
    fn test_roundtrip() {
        // Solution against example didn't originally come up with 504 as an input that could have
        // produced 2026 at the output. So feed this value forward through each step of the example,
        // and at each step also do the reverse operation to see at what point there input doesn't
        // come back out of the reverse instruction.
        let mut val_in = 504;
        for line in EXAMPLE_INPUT.trim().lines() {
            let inst: Instruction = line.parse().unwrap();
            let val_out = inst.apply_to(val_in);
            let range_in = inst.reverse(val_out..=val_out);
            if range_in.iter().all(|r| !r.contains(&val_in)) {
                panic!(
                    "'{line}' applied forwards gives {val_in} -> {val_out}, but in reverse gives {range_in:?}"
                );
            }
            val_in = val_out;
        }
    }
}
