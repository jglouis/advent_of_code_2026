use std::collections::VecDeque;
use std::fs;

fn main() {
    let input = fs::read_to_string("data/day_06.txt").expect("Could not open data file");
    let center = center_light(&input);
    println!("{center}");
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

fn center_light(input: &str) -> usize {
    let mut lights: [Light; 5000] = [Light::default(); 5000];
    for line in input.lines() {
        if let Some((left, right)) = line.trim().split_once('-') {
            let left: usize = left.parse().unwrap();
            for r in right.split(',') {
                let r: usize = r.parse().unwrap();
                // Each connection is listed once, so record it both ways.
                lights[left].add_neighbour(r);
                lights[r].add_neighbour(left);
            }
        }
    }

    // Corners are the only lights with exactly two neighbours.
    let distances: Vec<Vec<usize>> = (0..lights.len())
        .filter(|&id| lights[id].neighbours().count() == 2)
        .map(|corner| distances_from(&lights, corner))
        .collect();

    // The center is the only light at the same distance from every corner.
    (0..lights.len())
        .find(|&id| {
            distances[0][id] != usize::MAX && distances.iter().all(|d| d[id] == distances[0][id])
        })
        .expect("No center light found")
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

    #[test]
    fn example() {
        let input = "\
            7-8
            6-9,8
            1-4,6
            5-7,6,2
            9-2,4
            3-1
            8-3
        ";
        let center = center_light(&input);
        assert_eq!(center, 6);
    }
}
