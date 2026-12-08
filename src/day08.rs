use crate::Aoc;

const INPUT: &str = include_str!("../inputs/08.in");

pub struct Day08;

impl Aoc for Day08 {
    fn run(&self) -> (String, String) {
        let (pt1, pt2) = run_on_input(INPUT);
        (pt1.to_string(), pt2.to_string())
    }
}

fn run_on_input(input: &str) -> (String, String) {
    let parts: Vec<&str> = input.split_whitespace().collect();
    let [
        "Seed:",
        seed,
        "Password",
        "start:",
        start,
        "Password",
        "length:",
        len,
    ] = parts.as_slice()
    else {
        panic!("bad input");
    };

    let seed = seed.as_bytes();
    let start: usize = start.parse().unwrap();
    // Convert to 0-based indexing
    let start = start - 1;
    let len: usize = len.parse().unwrap();

    const PT2_START_OFFSET: usize = 100000000000000;
    let pt2_password_start = PT2_START_OFFSET + start;
    let pt2_password_end = pt2_password_start + len;

    // The length Ln of a string with initial length Ls at any given step N is:
    //
    //   Ln = Ls + sum(1..=N)
    //
    // The sum of the first N natural numbers is (N * (N + 1)) / 2, so:
    //
    //   Ln = Ls + (N * (N + 1)) / 2
    //
    // If we know the length of the string at each step, we can work backwards for each character of
    // the password, and figure out which position it came from at the previous step, until we get
    // all the way back to the initial seed.
    let initial_length = seed.len();
    let mut lengths_by_step = Vec::<usize>::from([initial_length]);
    for n in 1usize.. {
        let l = initial_length + (n * (n + 1)) / 2;
        lengths_by_step.push(l);
        if l > pt2_password_end {
            break;
        }
    }

    let pt1 = find_index_range(seed, &lengths_by_step, start..start + len);
    let pt2 = find_index_range(seed, &lengths_by_step, pt2_password_start..pt2_password_end);

    (pt1, pt2)
}

fn find_index_range(
    seed: &[u8],
    lengths_by_step: &[usize],
    range: std::ops::Range<usize>,
) -> String {
    let v: Vec<_> = range
        .into_iter()
        .map(|i| {
            let initial_index = follow_index_back(lengths_by_step, i);
            seed[initial_index]
        })
        .collect();

    String::from_utf8(v).unwrap()
}

/// For a given index in the final string, recursively work back to find what initial index it came
/// from
fn follow_index_back(lengths_by_step: &[usize], index: usize) -> usize {
    // Find the first step at which the string is long enough to contain our index
    let n = match lengths_by_step.binary_search(&(index + 1)) {
        Ok(n) => n,
        Err(n) => n,
    };

    // Recursion end condition: if the initial string is long enough to contain our index
    if n == 0 {
        return index;
    }

    // How far from the end of the string is our element
    let to_end = lengths_by_step[n] - index - 1;

    // The location in the previous string that this element came from
    let prev_index = n + to_end - 1;

    follow_index_back(&lengths_by_step[..n], prev_index)
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE_INPUT: &str = include_str!("../inputs/08.ex");

    #[test]
    fn test_example() {
        let (pt1, pt2) = run_on_input(EXAMPLE_INPUT);
        assert_eq!("dceacbed", pt1);
        assert_eq!("edebcaac", pt2);
    }
}
