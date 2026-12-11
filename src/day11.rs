use std::str::FromStr;

use crate::Aoc;

const INPUT: &str = include_str!("../inputs/11.in");

pub struct Day11;

impl Aoc for Day11 {
    fn run(&self) -> (String, String) {
        let (pt1, pt2) = run_on_input(INPUT);
        (pt1.to_string(), pt2.to_string())
    }
}

fn run_on_input(input: &str) -> (i64, i64) {
    let pt1 =
        input
            .trim()
            .lines()
            .map(|line| line.parse().unwrap())
            .fold(2026, |acc: i64, inst| {
                let Instruction {
                    operation,
                    precondition,
                } = inst;

                if let Some(cond) = precondition
                    && !cond.is_met(acc)
                {
                    acc
                } else {
                    operation.apply_to(acc)
                }
            });
    (pt1, 0)
}

#[derive(Debug, Clone)]
struct Instruction {
    operation: Operation,
    precondition: Option<PreCondition>,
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
        assert_eq!(0, pt2);
    }
}
