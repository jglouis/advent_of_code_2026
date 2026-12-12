use std::{
    cmp::Reverse,
    collections::{BinaryHeap, HashMap},
    fs,
};

fn main() {
    let input = fs::read_to_string("data/day_12.txt").expect("Cannot load data file");
    let rooms = parse(&input);
    println!("{}", shortest_crossing(&rooms, 9));
}

struct RoomLibrary {
    width: usize, // All the rooms should have the exact sime size.
    plans: HashMap<u8, Room>,
}

impl RoomLibrary {
    fn new() -> Self {
        Self {
            width: 0,
            plans: HashMap::new(),
        }
    }
}

struct Room {
    recursive: Vec<u8>,
    mundane: Vec<u8>,
}

impl Room {
    fn new(recursive: Vec<u8>, mundane: Vec<u8>) -> Self {
        Self { recursive, mundane }
    }
}

/// The four sides of a room. Each side has a single door, in its middle.
const UP: usize = 0;
const RIGHT: usize = 1;
const DOWN: usize = 2;
const LEFT: usize = 3;

/// `doors[from][to]` is the number of steps to go from the door `from` to the door `to` without
/// leaving the room, or `None` when there is no such path. `doors[side][side]` tells if the door
/// of that `side` is open at all.
type Doors = [[Option<usize>; 4]; 4];

/// Shortest path from the left door to the right door of room `T` expanded a number of `times`,
/// computed without ever building the expanded map.
///
/// A room only communicates with the outside through its four doors, so all we need to know
/// about it are its door to door distances. We compute them bottom-up: first for single tiles,
/// then for the mundane plans (grids of tiles), then for each level of recursive plans (grids of
/// rooms of the level below).
fn shortest_crossing(rooms: &RoomLibrary, times: u8) -> usize {
    // A single tile is the smallest "room": free to cross when open, impossible when a wall.
    let tiles = HashMap::from([(b'.', [[Some(0); 4]; 4]), (b'#', [[None; 4]; 4])]);

    let mut level: HashMap<u8, Doors> = rooms
        .plans
        .iter()
        .map(|(id, room)| (*id, door_distances(&room.mundane, rooms.width, &tiles)))
        .collect();
    for _ in 0..times {
        level = rooms
            .plans
            .iter()
            .map(|(id, room)| (*id, door_distances(&room.recursive, rooms.width, &level)))
            .collect();
    }

    level.get(&b'T').expect("Could not find room 'T'")[LEFT][RIGHT]
        .expect("No path from the left edge to the right edge")
}

/// Computes the door to door distances of a room, given its `plan` and the door to door
/// distances of the cells (`inner`) this plan is made of.
///
/// This is a Dijkstra search where a node is a door of a cell (`cell * 4 + side`).
fn door_distances(plan: &[u8], width: usize, inner: &HashMap<u8, Doors>) -> Doors {
    let middle = width / 2;
    // Because the width is odd, the door of the room is also the door of the cell in the middle
    // of that side.
    let door_node = |side: usize| -> usize {
        let (x, y) = match side {
            UP => (middle, 0),
            RIGHT => (width - 1, middle),
            DOWN => (middle, width - 1),
            _ => (0, middle),
        };
        (y * width + x) * 4 + side
    };
    let doors_of = |cell: usize| -> &Doors {
        inner
            .get(&plan[cell])
            .unwrap_or_else(|| panic!("Could not find room '{}'", plan[cell] as char))
    };

    let mut result: Doors = [[None; 4]; 4];
    for from in [UP, RIGHT, DOWN, LEFT] {
        let start = door_node(from);
        if doors_of(start / 4)[from][from].is_none() {
            continue; // This door is walled.
        }

        let mut distances: Vec<Option<usize>> = vec![None; plan.len() * 4];
        // `BinaryHeap` is a max-heap, `Reverse` turns it into the min-heap Dijkstra needs.
        let mut heap = BinaryHeap::new();
        distances[start] = Some(0);
        heap.push(Reverse((0, start)));

        while let Some(Reverse((distance, node))) = heap.pop() {
            if distances[node] != Some(distance) {
                continue; // Outdated entry: a shorter path to this node was found since.
            }
            let (cell, side) = (node / 4, node % 4);
            let (x, y) = (cell % width, cell / width);

            let mut reach = |next: usize, next_distance: usize| {
                if distances[next].is_none_or(|known| next_distance < known) {
                    distances[next] = Some(next_distance);
                    heap.push(Reverse((next_distance, next)));
                }
            };

            // Cross the cell, to any of its other doors.
            for to in [UP, RIGHT, DOWN, LEFT] {
                if let Some(cost) = doors_of(cell)[side][to] {
                    reach(cell * 4 + to, distance + cost);
                }
            }

            // Step through the door, to the facing door of the neighbour cell.
            let neighbour = match side {
                UP => (y > 0).then(|| cell - width),
                RIGHT => (x + 1 < width).then(|| cell + 1),
                DOWN => (y + 1 < width).then(|| cell + width),
                _ => (x > 0).then(|| cell - 1),
            };
            if let Some(neighbour) = neighbour {
                let facing = (side + 2) % 4;
                if doors_of(neighbour)[facing][facing].is_some() {
                    reach(neighbour * 4 + facing, distance + 1);
                }
            }
        }

        for to in [UP, RIGHT, DOWN, LEFT] {
            result[from][to] = distances[door_node(to)];
        }
    }
    result
}

fn parse(input: &str) -> RoomLibrary {
    let mut rooms = RoomLibrary::new();
    for chunk in input.split("Room \"").skip(1) {
        let id = chunk.as_bytes()[0];
        let rows: Vec<&str> = chunk
            .lines()
            .skip(1) // rest if the header line `T":`
            .map(str::trim)
            .filter(|line| !line.is_empty())
            .collect();
        let width = rows[0].len();
        assert!(
            rooms.width == 0 || rooms.width == width,
            "Room '{}' has a different width",
            id as char
        );
        rooms.width = width;

        // Becayse recursive and mundane maps have the same size, we can split at half rows.
        let (recursive, mundane) = rows.split_at(rows.len() / 2);
        let flatten =
            |half: &[&str]| -> Vec<u8> { half.iter().flat_map(|line| line.bytes()).collect() };
        rooms
            .plans
            .insert(id, Room::new(flatten(recursive), flatten(mundane)));
    }
    rooms
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn example1() {
        let input = r#####"\
            Room "T":

            92tt9
            2929t
            TTt2T
            ttt29
            99t9t

            ##.##
            ##..#
            ..#..
            #...#
            ##.##


            Room "t":

            t9tt9
            9t2tt
            t9t9t
            tt22t
            9tt29

            ##.##
            ##..#
            ..#..
            #..##
            ##.##


            Room "9":

            92229
            ttt9t
            t2ttt
            t9t29
            9tt9t

            ##.##
            ###.#
            ..#..
            #.###
            ##.##


            Room "2":

            92299
            222t2
            222t2
            9t222
            29229

            ##.##
            #..##
            ..#..
            ##..#
            ##.##
        "#####;
        let rooms = parse(input);
        assert_eq!(rooms.plans.len(), 4);
        assert!(rooms.plans.contains_key(&b'T'));
        assert!(rooms.plans.contains_key(&b't'));
        assert!(rooms.plans.contains_key(&b'2'));
        assert!(rooms.plans.contains_key(&b'9'));
        assert_eq!(shortest_crossing(&rooms, 1), 40);
        assert_eq!(shortest_crossing(&rooms, 9), 19472200);
    }
}
