use std::collections::BTreeMap;

use crate::Aoc;

const INPUT: &str = include_str!("../inputs/02.in");

pub struct Day02;

impl Aoc for Day02 {
    fn run(&self) -> (String, String) {
        let (pt1, pt2) = run_on_input(INPUT);
        (pt1.to_string(), pt2.to_string())
    }
}

fn run_on_input(input: &str) -> (usize, usize) {
    let input = input.trim();
    let colour_order = "roygbv";

    // Create a lookup table of (current_colour, next_colour) -> distance
    let distance_by_curr_next: BTreeMap<_, _> = colour_order
        .chars()
        .enumerate()
        .flat_map(|(ci, c)| {
            colour_order.chars().enumerate().map(move |(ni, n)| {
                let key = (c, n);
                let distance = if ci < ni {
                    ni - ci
                } else {
                    ni + colour_order.len() - ci
                };
                (key, distance)
            })
        })
        .collect();

    let mut current_colour = 'r';
    let pt1 = input
        .chars()
        .map(|next_colour| {
            let distance = distance_by_curr_next
                .get(&(current_colour, next_colour))
                .unwrap();
            current_colour = next_colour;
            distance
        })
        .sum();

    let mut input_counts_by_colour = BTreeMap::<char, usize>::new();
    for c in input.chars() {
        let entry = input_counts_by_colour.entry(c).or_insert(0);
        *entry += 1;
    }

    let mut current_colour = 'r';
    let mut pt2 = 0;
    'outer: loop {
        let ordered_moves = best_moves(current_colour);
        for next_colour in ordered_moves.iter() {
            if let Some(n) = input_counts_by_colour.get_mut(next_colour)
                && *n > 0
            {
                pt2 += distance_by_curr_next
                    .get(&(current_colour, *next_colour))
                    .unwrap();
                *n -= 1;
                current_colour = *next_colour;
                continue 'outer;
            }
        }
        break;
    }

    (pt1, pt2)
}

fn best_moves(c: char) -> &'static [char] {
    match c {
        'r' => &['r', 'v', 'b', 'g', 'y', 'o'],
        'o' => &['o', 'r', 'v', 'b', 'g', 'y'],
        'y' => &['y', 'o', 'r', 'v', 'b', 'g'],
        'g' => &['g', 'y', 'o', 'r', 'v', 'b'],
        'b' => &['b', 'g', 'y', 'o', 'r', 'v'],
        'v' => &['v', 'b', 'g', 'y', 'o', 'r'],
        _ => unreachable!(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE_INPUT: &str = include_str!("../inputs/02.ex");
    const EXAMPLE_INPUT_2: &str = include_str!("../inputs/02_2.ex");

    #[test]
    fn test_example() {
        let (pt1, _) = run_on_input(EXAMPLE_INPUT);
        assert_eq!(16, pt1);
    }

    #[test]
    fn test_example_2() {
        let (_, pt2) = run_on_input(EXAMPLE_INPUT_2);
        assert_eq!(32, pt2);
    }
}
