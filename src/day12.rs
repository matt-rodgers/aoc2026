use std::{collections::HashMap, str::FromStr};

use crate::Aoc;

const INPUT: &str = include_str!("../inputs/12.in");

pub struct Day12;

impl Aoc for Day12 {
    fn run(&self) -> (String, String) {
        let (pt1, pt2) = run_on_input(INPUT);
        (pt1.to_string(), pt2.to_string())
    }
}

fn run_on_input(input: &str) -> (usize, usize) {
    let rooms: HashMap<u8, Room> = input
        .trim()
        .split("\n\n\n")
        .map(|section| {
            let room: Room = section.parse().unwrap();
            (room.name, room)
        })
        .collect();

    for (name, _room) in rooms.iter() {
        println!("got room with name {}", name);
    }

    (0, 0)
}

struct Room {
    name: u8,
    recursive: Grid,
    mundane: Grid,
}

impl FromStr for Room {
    type Err = ();

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let parts: Vec<&str> = s.split("\n\n").collect();
        let [name, recursive, mundane] = parts.as_slice() else {
            panic!("wrong parts to make a room");
        };

        let name = name
            .strip_prefix(r#"Room ""#)
            .unwrap()
            .strip_suffix(r#"":"#)
            .unwrap()
            .as_bytes();
        assert_eq!(name.len(), 1);
        let name = name[0];

        let recursive: Grid = recursive.parse().unwrap();
        let mundane: Grid = mundane.parse().unwrap();

        Ok(Room {
            name,
            recursive,
            mundane,
        })
    }
}

#[derive(Debug, Clone, Copy)]
enum Side {
    Top,
    Right,
    Bottom,
    Left,
}

struct Grid {
    width: usize,
    height: usize,
    cells: Vec<u8>,
}

impl Grid {
    fn get(&self, x: usize, y: usize) -> Option<u8> {
        self.cells.get(y * self.width + x).copied()
    }
}

impl FromStr for Grid {
    type Err = ();

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let mut width = 0;
        let mut height = 0;
        let cells: Vec<u8> = s
            .lines()
            .flat_map(|line| {
                width = line.len();
                height += 1;
                line.as_bytes().into_iter().copied()
            })
            .collect();
        assert_eq!(width * height, cells.len());
        Ok(Grid {
            width,
            height,
            cells,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE_INPUT: &str = include_str!("../inputs/12.ex");

    #[test]
    fn test_example() {
        let (pt1, pt2) = run_on_input(EXAMPLE_INPUT);
        assert_eq!(19472200, pt1);
        assert_eq!(0, pt2);
    }
}
