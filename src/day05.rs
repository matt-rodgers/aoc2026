use itertools::{Itertools, repeat_n};
use std::{collections::BTreeSet, str::FromStr};

use crate::Aoc;

const INPUT: &str = include_str!("../inputs/05.in");

pub struct Day05;

impl Aoc for Day05 {
    fn run(&self) -> (String, String) {
        let (pt1, pt2) = run_on_input(INPUT);
        (pt1.to_string(), pt2.to_string())
    }
}

fn run_on_input(input: &str) -> (u64, u64) {
    let buttons: Vec<Operation> = input
        .split('[')
        .skip(1)
        .map(|s| {
            let (op, _) = s.split_once(']').unwrap();
            op.parse().unwrap()
        })
        .collect();

    let mut possible_numbers = BTreeSet::from([0u64]);

    // 1 operation
    for op in &buttons {
        possible_numbers.insert(op.apply(0));
    }

    // 2 operations
    // itertools recommends repeat_n(iter, k).multi_cartesian_product() as a awy to get permutations
    // with replacement.
    for ops in repeat_n(buttons.iter(), 2).multi_cartesian_product() {
        let n = ops.iter().fold(0, |acc, op| op.apply(acc));
        possible_numbers.insert(n);
    }

    // 3 operations
    for ops in repeat_n(buttons.iter(), 3).multi_cartesian_product() {
        let n = ops.iter().fold(0, |acc, op| op.apply(acc));
        possible_numbers.insert(n);
    }

    let pt1 = possible_numbers.iter().sum();

    // Part 2: recursively press all the buttons, with a cache so that we don't repeat the same path twice
    let mut possible_numbers_pt2 = BTreeSet::<u64>::new();
    pt2_recurse(&mut possible_numbers_pt2, &buttons, 0);
    let pt2 = possible_numbers_pt2.iter().sum();

    (pt1, pt2)
}

fn pt2_recurse(cache: &mut BTreeSet<u64>, ops: &[Operation], n: u64) {
    cache.insert(n);
    for op in ops {
        let m = op.safely_apply(n);
        if m != n && !cache.contains(&m) {
            pt2_recurse(cache, ops, m);
        }
    }
}

#[derive(Debug, Clone)]
enum Operation {
    Append(u64),
    Multiply(u64),
    Divide(u64),
    Replace(u8, u8), // ascii characters not numbers
    Octal,
    Backspace,
}

impl Operation {
    fn apply(&self, n: u64) -> u64 {
        match self {
            Operation::Append(m) => n * 10 + m,
            Operation::Multiply(m) => n * m,
            Operation::Divide(m) => n / m,
            Operation::Replace(to_replace, replace_with) => {
                let str_bytes = format!("{n}").into_bytes();
                let mut n: u64 = 0;
                for b in str_bytes {
                    n *= 10;
                    if b == *to_replace {
                        n += (*replace_with - b'0') as u64;
                    } else {
                        n += (b - b'0') as u64;
                    }
                }
                n
            }
            Operation::Octal => {
                let s = format!("{n:o}");
                s.parse().unwrap()
            }
            Operation::Backspace => n / 10,
        }
    }

    // Apply an operation, returning the same number if the operation would have caused it to exceed
    // 4 base 10 digits.
    fn safely_apply(&self, n: u64) -> u64 {
        let m = self.apply(n);
        if m > 9999 { n } else { m }
    }
}

impl FromStr for Operation {
    type Err = ();

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        // we don't expect non-ascii characters, and converting up front makes everything simpler
        assert!(s.is_ascii());
        assert!(!s.is_empty());
        let s = s.as_bytes();

        if s == b"oct" {
            return Ok(Self::Octal);
        }

        if s == b"bksp" {
            return Ok(Self::Backspace);
        }

        // Looking at input, all numbers are 1 digit
        if s[0] == b'*' {
            assert!(s.len() == 2);
            assert!(s[1] >= b'0' && s[1] <= b'9');
            return Ok(Self::Multiply((s[1] - b'0') as u64));
        }

        if s[0] == b'/' {
            assert!(s.len() == 2);
            assert!(s[1] >= b'1' && s[1] <= b'9');
            return Ok(Self::Divide((s[1] - b'0') as u64));
        }

        if s.len() == 1 {
            assert!(s[0] >= b'0' && s[0] <= b'9');
            return Ok(Self::Append((s[0] - b'0') as u64));
        }

        // only one option left now
        assert!(s.len() == 4);
        assert!(&s[1..3] == b"->");
        assert!(s[0] >= b'0' && s[1] <= b'9');
        assert!(s[3] >= b'0' && s[1] <= b'9');
        Ok(Self::Replace(s[0], s[3]))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE_INPUT: &str = include_str!("../inputs/05.ex");

    #[test]
    fn test_example() {
        let (pt1, pt2) = run_on_input(EXAMPLE_INPUT);
        assert_eq!(4268, pt1);
        assert_eq!(35332647, pt2);
    }

    #[test]
    fn test_operations() {
        assert_eq!(3, Operation::Append(3).apply(0));
        assert_eq!(33, Operation::Append(3).apply(3));

        assert_eq!(0, Operation::Multiply(2).apply(0));
        assert_eq!(6, Operation::Multiply(2).apply(3));

        assert_eq!(1, Operation::Divide(5).apply(8));

        assert_eq!(808, Operation::Replace(b'1', b'8').apply(101));

        assert_eq!(173, Operation::Octal.apply(123));
        assert_eq!(255, Operation::Octal.apply(173));

        assert_eq!(0, Operation::Backspace.apply(0));
        assert_eq!(12, Operation::Backspace.apply(123));
    }
}
