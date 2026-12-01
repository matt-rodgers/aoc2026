use std::collections::BTreeMap;

use crate::Aoc;

const INPUT: &str = include_str!("../inputs/01.in");

pub struct Day01;

impl Aoc for Day01 {
    fn run(&self) -> (String, String) {
        let (pt1, pt2) = run_on_input(INPUT);
        (pt1.to_string(), pt2.to_string())
    }
}

fn run_on_input(input: &str) -> (u64, u64) {
    let mut ids = BTreeMap::<u64, u64>::new();
    for line in input.trim_end().lines() {
        let id = line.parse().unwrap();
        *ids.entry(id).or_insert(0) += 1;
    }

    // Part 1 is the product of the three IDs with the largest count
    let mut v: Vec<_> = ids.iter().collect();
    v.sort_unstable_by_key(|(_id, n)| *n);
    let pt1 = v.iter().rev().take(3).map(|(id, _n)| *id).product();

    // Part 2 is the product of the three IDs with the smallest count
    let pt2 = v.iter().take(3).map(|(id, _n)| *id).product();

    (pt1, pt2)
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE_INPUT: &str = include_str!("../inputs/01.ex");

    #[test]
    fn test_example() {
        let (pt1, pt2) = run_on_input(EXAMPLE_INPUT);
        assert_eq!(186276, pt1);
        assert_eq!(193050, pt2);
    }
}
