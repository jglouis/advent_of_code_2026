use std::{collections::HashMap, fs};

fn main() {
    let input = fs::read_to_string("data/day_12.txt").expect("Cannot load data file");
    let rooms = parse(&input);
    let mut workshop = Workshop::new(&rooms);
    workshop.expand(&rooms, 8);
    println!("{}", workshop.solve());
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

    fn get_recursive(&self, room_id: u8) -> Option<&[u8]> {
        Some(self.plans.get(&room_id)?.recursive.as_slice())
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

struct Workshop {
    width: usize,
    content: Vec<u8>,
}

impl Workshop {
    /// Starts with recursive definition of room `T`.
    fn new(rooms: &RoomLibrary) -> Self {
        Self {
            width: rooms.width,
            content: rooms
                .get_recursive(b'T')
                .expect("Could not find room 'T'")
                .to_vec(),
        }
    }
    /// Expand the workshop recusively a given number of `times`.
    fn expand(&mut self, plans: &RoomLibrary, times: u8) {
        // TODO
    }

    /// BFS search to find the shortest path from left to right edge of the workshop.
    fn solve(&self) -> usize {
        // TODO
        0
    }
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
    fn example() {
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
        let mut workshop = Workshop::new(&rooms);
        assert_eq!(rooms.plans.len(), 4);
        assert!(rooms.plans.contains_key(&b'T'));
        assert!(rooms.plans.contains_key(&b't'));
        assert!(rooms.plans.contains_key(&b'2'));
        assert!(rooms.plans.contains_key(&b'9'));
        workshop.expand(&rooms, 1);
        assert_eq!(workshop.solve(), 40);
    }
}
