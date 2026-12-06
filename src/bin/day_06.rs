use std::collections::VecDeque;
use std::fs;

/// Where the lights with IDs 1, 2 and 3 must end up (part two).
const ANCHORS: [(usize, (i64, i64)); 3] = [(1, (47, 30)), (2, (29, 59)), (3, (56, 35))];
const TARGET: usize = 2026;

fn main() {
    let input = fs::read_to_string("data/day_06.txt").expect("Could not open data file");
    let lights = parse(&input);
    println!("{}", center_light(&lights));
    let (x, y) = light_position(&lights, &ANCHORS, TARGET);
    println!("{x},{y}");
}

#[derive(Default, Copy, Clone)]
struct Light {
    neighbours: [usize; 4],
}

impl Light {
    fn add_neighbour(&mut self, neighbour_id: usize) {
        if !self.neighbours.contains(&neighbour_id) {
            if let Some(slot) = self.neighbours.iter_mut().find(|n| **n == 0) {
                *slot = neighbour_id;
            }
        }
    }

    fn neighbours(&self) -> impl Iterator<Item = usize> + '_ {
        self.neighbours.iter().copied().filter(|&n| n != 0)
    }
}

/// Builds the lights, indexed by ID. IDs that do not appear have no neighbours.
fn parse(input: &str) -> Vec<Light> {
    let mut lights: Vec<Light> = Vec::new();
    for line in input.lines() {
        if let Some((left, right)) = line.trim().split_once('-') {
            let left: usize = left.parse().unwrap();
            for r in right.split(',') {
                let r: usize = r.parse().unwrap();
                if lights.len() <= left.max(r) {
                    lights.resize(left.max(r) + 1, Light::default());
                }
                // Each connection is listed once, so record it both ways.
                lights[left].add_neighbour(r);
                lights[r].add_neighbour(left);
            }
        }
    }
    lights
}

/// Corners are the only lights with exactly two neighbours.
fn corners(lights: &[Light]) -> Vec<usize> {
    (0..lights.len())
        .filter(|&id| lights[id].neighbours().count() == 2)
        .collect()
}

fn center_light(lights: &[Light]) -> usize {
    let distances: Vec<Vec<usize>> = corners(lights)
        .into_iter()
        .map(|corner| distances_from(lights, corner))
        .collect();

    // The center is the only light at the same distance from every corner.
    (0..lights.len())
        .find(|&id| {
            distances[0][id] != usize::MAX && distances.iter().all(|d| d[id] == distances[0][id])
        })
        .expect("No center light found")
}

/// Coordinates of `target` once the grid is oriented so that every anchor
/// light sits at its required coordinates.
fn light_position(
    lights: &[Light],
    anchors: &[(usize, (i64, i64))],
    target: usize,
) -> (i64, i64) {
    // Two corners on the same side of the grid: any corner, and the nearest other one.
    let corners = corners(lights);
    let a = corners[0];
    let from_a = distances_from(lights, a);
    let b = corners[1..]
        .iter()
        .copied()
        .min_by_key(|&corner| from_a[corner])
        .expect("Not enough corners");
    let from_b = distances_from(lights, b);
    let side = from_a[b] as i64;

    // Our own frame: `a` at (0, 0), `b` at (0, side).
    // A light at (row, col) is `row + col` away from `a` and `row + side - col` from `b`.
    let local = |id: usize| {
        let (da, db) = (from_a[id] as i64, from_b[id] as i64);
        let col = (da - db + side) / 2;
        (da - col, col)
    };

    // Try the 8 orientations: swap the axes or not, mirror each axis or not.
    let (first_id, first_position) = anchors[0];
    for swap in [false, true] {
        for sign_x in [1, -1] {
            for sign_y in [1, -1] {
                let orient = |id: usize| {
                    let (row, col) = local(id);
                    let (x, y) = if swap { (col, row) } else { (row, col) };
                    (sign_x * x, sign_y * y)
                };
                // Slide the grid so the first anchor lands where it should.
                let (x0, y0) = orient(first_id);
                let (dx, dy) = (first_position.0 - x0, first_position.1 - y0);
                let place = |id: usize| {
                    let (x, y) = orient(id);
                    (x + dx, y + dy)
                };
                if anchors.iter().all(|&(id, position)| place(id) == position) {
                    return place(target);
                }
            }
        }
    }
    panic!("No orientation matches the anchors");
}

/// BFS from `start`; unreachable (or unused) ids keep `usize::MAX`.
fn distances_from(lights: &[Light], start: usize) -> Vec<usize> {
    let mut distances = vec![usize::MAX; lights.len()];
    let mut queue = VecDeque::from([start]);
    distances[start] = 0;
    while let Some(id) = queue.pop_front() {
        for n in lights[id].neighbours() {
            if distances[n] == usize::MAX {
                distances[n] = distances[id] + 1;
                queue.push_back(n);
            }
        }
    }
    distances
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = "\
        7-8
        6-9,8
        1-4,6
        5-7,6,2
        9-2,4
        3-1
        8-3
    ";

    #[test]
    fn example() {
        assert_eq!(center_light(&parse(EXAMPLE)), 6);
    }

    #[test]
    fn example_part_two() {
        let anchors = [(1, (11, 20)), (2, (10, 22)), (3, (12, 20))];
        assert_eq!(light_position(&parse(EXAMPLE), &anchors, 7), (12, 22));
    }
}
