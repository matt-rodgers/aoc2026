use crate::Aoc;

const INPUT: &str = include_str!("../inputs/04.in");

pub struct Day04;

impl Aoc for Day04 {
    fn run(&self) -> (String, String) {
        let (pt1, pt2) = run_on_input(INPUT);
        (pt1.to_string(), pt2.to_string())
    }
}

fn run_on_input(input: &str) -> (usize, usize) {
    let pt1 = input
        .trim()
        .lines()
        // Everything in a line should is ASCII, treating as u8 slice makes everything easier
        .map(|barcode| minimum_instructions(barcode.as_bytes()))
        .sum();

    let pt2_barcode: Vec<u8> = input
        .trim()
        .as_bytes()
        .iter()
        .filter(|c| !c.is_ascii_whitespace())
        .copied()
        .collect();

    let pt2 = minimum_instructions(&pt2_barcode);

    (pt1, pt2)
}

fn minimum_instructions(barcode: &[u8]) -> usize {
    let mut instructions = Vec::<Option<u8>>::new();
    instructions.push(required_instruction(barcode[0]));

    while instructions.len() < barcode.len() {
        // Can we make the barcode by repeating this set of instructions?
        if let Some(valid_instructions) = instruction_set_valid(&instructions, barcode) {
            return valid_instructions.len();
        }

        // Otherwise, we need to insert another instruction
        instructions.push(required_instruction(barcode[instructions.len()]));
    }

    instructions.len()
}

fn required_instruction(c: u8) -> Option<u8> {
    match c {
        b'?' => None,
        other => Some(other),
    }
}

fn instruction_set_valid(
    original_instructions: &[Option<u8>],
    barcode: &[u8],
) -> Option<Vec<Option<u8>>> {
    // Copy the instructions so that we can throw away any modifications if this length turns out
    // not to have a solution.
    let mut instructions = original_instructions.to_vec();

    for (i, c) in barcode.iter().enumerate() {
        let instruction_index = i % instructions.len();
        let instruction = instructions[instruction_index];
        match (instruction, c) {
            // Any instruction is fine in this position
            (_, b'?') => {}
            // We need to replace the wildcard instruction with a concrete one
            (None, c) => instructions[instruction_index] = Some(*c),
            // Instruction set is not yet proved invalid
            (Some(inst), c) if inst == *c => {}
            // Instruction set cannot produce the barcode
            _ => return None,
        }
    }

    Some(instructions)
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE_INPUT: &str = include_str!("../inputs/04.ex");
    const EXAMPLE_INPUT_2: &str = include_str!("../inputs/04_2.ex");

    #[test]
    fn test_example() {
        let (pt1, _) = run_on_input(EXAMPLE_INPUT);
        assert_eq!(16, pt1);
    }

    #[test]
    fn test_example_2() {
        let (_, pt2) = run_on_input(EXAMPLE_INPUT_2);
        assert_eq!(16, pt2);
    }
}
