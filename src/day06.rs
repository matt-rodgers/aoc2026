use std::{
    cmp::Ordering,
    collections::{BTreeMap, BTreeSet},
};

use crate::Aoc;

const INPUT: &str = include_str!("../inputs/06.in");

pub struct Day06;

impl Aoc for Day06 {
    fn run(&self) -> (String, String) {
        let fixed_coordinates = BTreeMap::from([(1, (47, 30)), (2, (29, 59)), (3, (56, 35))]);
        let (pt1, (x, y)) = run_on_input(INPUT, fixed_coordinates, 2026);
        (pt1.to_string(), format!("{x},{y}"))
    }
}

type Connections = BTreeMap<i32, BTreeSet<i32>>;

struct Layer {
    corners: Connections,
    edges: Connections,
}

type Grid = BTreeMap<i32, (i32, i32)>;

fn run_on_input(
    input: &str,
    fixed_coordinates: BTreeMap<i32, (i32, i32)>,
    pt2_target: i32,
) -> (i32, (i32, i32)) {
    let mut connections: Connections = input
        .trim()
        .lines()
        .map(|line| {
            let (n, rest) = line.split_once('-').unwrap();
            let n: i32 = n.parse().unwrap();
            let connected_to = rest.split(',').map(|m| m.parse::<i32>().unwrap()).collect();
            (n, connected_to)
        })
        .collect();

    // The list of connections given as input does not exhaustively list all connections against
    // each node - e.g. we might have '6-9,8' and '1-4,6' which means for 6 we need to consider
    // connections in *both* directions. If we just took the connections from 6's own line, we would
    // miss the 1-6 connection from 1's line. I am assuming that all connections are listed in the
    // input *somewhere* - if not, then the approach below is broken and won't work...
    for (n1, connected_to) in connections.clone().into_iter() {
        for n2 in connected_to.into_iter() {
            connections.entry(n2).or_default().insert(n1);
        }
    }

    let mut layers: Vec<Layer> = Vec::new();

    while connections.len() > 1 {
        let (mut inner, edge) = split_outer_edge(connections);
        remove_connections(&mut inner, edge.keys().copied());
        connections = inner;

        // Save the layer for later
        let (corners, edges) = edge
            .into_iter()
            .partition::<Connections, _>(|(_, connected_to)| connected_to.len() < 3);
        assert_eq!(4, corners.len());

        layers.push(Layer { corners, edges });
    }

    // There should be one point remaining, which is the centre point
    assert!(connections.len() == 1);
    let pt1 = connections.into_keys().next().unwrap();

    // Now that we've found the centre, we can work back outwards reconstructing the grid using each
    // layer that we previously removed. To start with, we can pick an arbitrary centre co-ordinate
    // of (0, 0), distance between each point, and orientation. Once we've constructed the whole
    // grid, resize and rotate to match the constraints.
    let mut grid: Grid = BTreeMap::from([(pt1, (0, 0))]);

    // First layer is a special case, as we can arbitrarily pick the orientation. After that, the
    // orientation is fixed by whichever corners of the next layer adjoin the corners of the first
    // layer.
    let Layer {
        mut corners,
        mut edges,
    } = layers.pop().unwrap();
    assert_eq!(4, corners.len());
    assert_eq!(4, edges.len());

    let mut previous_edges = edges.clone();
    let mut previous_corners = corners.clone();

    // Pick the first corner arbitrarily
    let first_corner = take_one(&mut corners).unwrap();
    grid.insert(first_corner, (1, 1));

    // Find the two edge points connected to the first corner
    let first_edge = take_first_containing_connection(&mut edges, &first_corner).unwrap();
    grid.insert(first_edge, (1, 0));

    let second_edge = take_first_containing_connection(&mut edges, &first_corner).unwrap();
    grid.insert(second_edge, (0, 1));

    // Now find the corners connected to each of the first and second edges
    let second_corner = take_first_containing_connection(&mut corners, &first_edge).unwrap();
    grid.insert(second_corner, (1, -1));

    let third_corner = take_first_containing_connection(&mut corners, &second_edge).unwrap();
    grid.insert(third_corner, (-1, 1));

    // Next, edges connected to those corners
    let third_edge = take_first_containing_connection(&mut edges, &second_corner).unwrap();
    grid.insert(third_edge, (0, -1));

    let fourth_edge = take_first_containing_connection(&mut edges, &third_corner).unwrap();
    grid.insert(fourth_edge, (-1, 0));

    // There is just one corner left
    let fourth_corner = take_one(&mut corners).unwrap();
    grid.insert(fourth_corner, (-1, -1));

    let mut layers_applied = 1;

    while let Some(Layer { corners, edges }) = layers.pop() {
        // For all subsequent layers:
        // - each edge connects to exactly one edge from previous layer, so has one possible place
        // - each corner's position is fixed by the two edge pieces it connects to
        let mut no_adjacent_edge = Connections::new();

        for (p, conns) in edges.iter() {
            let adjacent_previous_edge =
                match previous_edges.keys().find(|edge| conns.contains(edge)) {
                    Some(n) => n,
                    None => {
                        no_adjacent_edge.insert(*p, conns.clone());
                        continue;
                    }
                };
            let (xa, ya) = grid.get(adjacent_previous_edge).unwrap();
            if xa.abs() > ya.abs() {
                grid.insert(*p, (if *xa > 0 { xa + 1 } else { xa - 1 }, *ya));
            } else {
                grid.insert(*p, (*xa, if *ya > 0 { ya + 1 } else { ya - 1 }));
            }
        }

        // The points remaining must be the ones that are adjacent to the previous layer's corners,
        // not its edges. There should be two points adjacent to each previous corner. Each of these
        // points should be adjacent to only one of the existing edges in this layer, which is how
        // we figure out where to place it.
        assert_eq!(8, no_adjacent_edge.len());
        for (p, conns) in no_adjacent_edge {
            let adjacent_current_edge = edges.keys().find(|edge| conns.contains(edge)).unwrap();
            let (xa, ya) = grid.get(adjacent_current_edge).unwrap();
            let (x, y) = if xa.abs() > ya.abs() {
                let x = *xa;
                let y = match ya.cmp(&0) {
                    Ordering::Less => ya - 1,
                    Ordering::Equal => {
                        // Check which previous corner is adjacent to determine where to place it
                        let adjacent_previous_corner = previous_corners
                            .keys()
                            .find(|corner| conns.contains(*corner))
                            .unwrap();
                        let (_, yc) = grid.get(adjacent_previous_corner).unwrap();
                        *yc
                    }
                    Ordering::Greater => ya + 1,
                };
                (x, y)
            } else {
                let x = match xa.cmp(&0) {
                    Ordering::Less => xa - 1,
                    Ordering::Equal => {
                        // Check which previous corner is adjacent to determine where to place it
                        let adjacent_previous_corner = previous_corners
                            .keys()
                            .find(|corner| conns.contains(*corner))
                            .unwrap();
                        let (xc, _) = grid.get(adjacent_previous_corner).unwrap();
                        *xc
                    }
                    Ordering::Greater => xa + 1,
                };
                let y = *ya;
                (x, y)
            };
            grid.insert(p, (x, y));
        }

        for (p, conns) in corners.iter() {
            let mut ci = conns.iter();
            let a = ci.next().unwrap();
            let b = ci.next().unwrap();
            assert!(ci.next().is_none());

            let (xa, ya) = grid.get(a).unwrap();
            let (xb, yb) = grid.get(b).unwrap();
            let x = if xa.abs() > xb.abs() { xa } else { xb };
            let y = if ya.abs() > yb.abs() { ya } else { yb };
            grid.insert(*p, (*x, *y));
        }

        layers_applied += 1;

        // Sanity check that we have constructed a valid square
        for x in -layers_applied..=layers_applied {
            for y in -layers_applied..=layers_applied {
                grid.iter()
                    .find(|(_, coords)| **coords == (x, y))
                    .expect("must be somewhere in grid");
            }
        }

        previous_edges = edges;
        previous_corners = corners;
    }

    shift_grid(&mut grid, &fixed_coordinates);
    let (grid, solved) = rotate_grid(
        grid,
        &fixed_coordinates,
        *fixed_coordinates.values().next().unwrap(),
    );

    let grid = if solved {
        grid
    } else {
        let grid = flip_grid(grid, *fixed_coordinates.values().next().unwrap());
        let (grid, solved) = rotate_grid(
            grid,
            &fixed_coordinates,
            *fixed_coordinates.values().next().unwrap(),
        );
        assert!(solved, "no solution after checking all orientations");
        grid
    };

    let pt2 = grid.get(&pt2_target).unwrap();

    (pt1, *pt2)
}

/// Split off all points that lie on the outer edges of the square grid, returning a tuple of
/// (remaining_grid, edge_points).
fn split_outer_edge(connections: Connections) -> (Connections, Connections) {
    // Corners have only two connections. Edges have three connections. Points within the grid have
    // four connections.
    connections
        .into_iter()
        .partition(|(_, connected_to)| connected_to.len() > 3)
}

/// Remove all connections to the given points in the grid.
fn remove_connections(connections: &mut Connections, to_remove: impl Iterator<Item = i32>) {
    for item in to_remove {
        for connected_to in connections.values_mut() {
            connected_to.remove(&item);
        }
    }
}

fn take_first_containing_connection(
    connections: &mut Connections,
    connected_to: &i32,
) -> Option<i32> {
    let n = {
        let (n, _) = connections
            .iter()
            .find(|(_, conns)| conns.contains(connected_to))?;
        *n
    };
    connections.remove(&n);
    Some(n)
}

fn take_one(connections: &mut Connections) -> Option<i32> {
    let n = {
        let (n, _) = connections.iter().next()?;
        *n
    };
    connections.remove(&n);
    Some(n)
}

/// Move the grid such that the first reference point position is correct
fn shift_grid(grid: &mut Grid, fixed_coordinates: &BTreeMap<i32, (i32, i32)>) {
    let (p, (x0, y0)) = fixed_coordinates.iter().next().unwrap();
    let (x1, y1) = grid.get(p).unwrap();

    let dx = x0 - x1;
    let dy = y0 - y1;

    for coords in grid.values_mut() {
        coords.0 += dx;
        coords.1 += dy;
    }
}

/// Rotate the grid such that all reference point positions are correct
fn rotate_grid(
    mut grid: Grid,
    fixed_coordinates: &BTreeMap<i32, (i32, i32)>,
    (xref, yref): (i32, i32),
) -> (Grid, bool) {
    // See if we're already in the correct orientation
    if check_fixed_coordinates(&grid, fixed_coordinates) {
        return (grid, true);
    }

    for _ in 0..3 {
        grid = grid
            .into_iter()
            .map(|(p, (x, y))| {
                // rotate clockwise, e.g. if we're rotating about 0:
                //   (1, 0) -> (0, -1)
                //   (0, -1) -> (-1, 0)
                //   (-1, 0) -> (0, 1)
                //   (0, 1) -> (1, 0)
                // but we're actually rotating about (xref, yref), so calculate our coordinates
                // relative to that zero position, do the rotation, then shift back again.
                let xrel = x - xref;
                let yrel = y - yref;
                let new_xrel = yrel;
                let new_yrel = -xrel;
                let new_x = new_xrel + xref;
                let new_y = new_yrel + yref;
                (p, (new_x, new_y))
            })
            .collect();

        if check_fixed_coordinates(&grid, fixed_coordinates) {
            return (grid, true);
        }
    }

    (grid, false)
}

fn flip_grid(grid: Grid, (_xref, yref): (i32, i32)) -> Grid {
    grid.into_iter()
        .map(|(p, (x, y))| {
            // Keep the x-coordinate the same and flip in the y-direction
            let yrel = y - yref;
            let new_yrel = -yrel;
            let new_y = new_yrel + yref;
            (p, (x, new_y))
        })
        .collect()
}

/// Returns true if all of the fixed coordinates are in the correct position in the grid
fn check_fixed_coordinates(grid: &Grid, fixed_coordinates: &BTreeMap<i32, (i32, i32)>) -> bool {
    for (p, coords) in fixed_coordinates.iter() {
        let grid_coords = grid.get(p).unwrap();
        if grid_coords != coords {
            return false;
        }
    }

    true
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE_INPUT: &str = include_str!("../inputs/06.ex");

    #[test]
    fn test_example() {
        let fixed_coordinates = BTreeMap::from([(1, (11, 20)), (2, (10, 22)), (3, (12, 20))]);
        let (pt1, pt2) = run_on_input(EXAMPLE_INPUT, fixed_coordinates, 7);
        assert_eq!(6, pt1);
        assert_eq!((12, 22), pt2);
    }
}
