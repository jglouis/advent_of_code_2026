use std::fmt::{self, Write};
use std::fs;

fn main() {
    let input = fs::read_to_string("data/day_10.txt").expect("Cannot load data file");
    let labyrinths = Labyrinth::parse(&input);
    for l in labyrinths.clone() {
        println!("{l:?}");
    }
    let solution: usize = labyrinths.iter().map(|l| l.solve()).product();
    println!("{solution}");
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Tile {
    Crystal,
    Empty,
    Shelter,
    Robot,
}

impl Tile {
    fn parse(c: u8) -> Option<Self> {
        match c {
            b'.' => Some(Self::Empty),
            b'S' => Some(Self::Shelter),
            b'@' => Some(Self::Robot),
            b'#' => Some(Self::Crystal),
            _ => None,
        }
    }

    fn symbol(self) -> char {
        match self {
            Self::Empty => '.',
            Self::Shelter => 'S',
            Self::Robot => '@',
            Self::Crystal => '#',
        }
    }
}

#[derive(Clone)]
struct Labyrinth {
    content: Vec<Tile>,
    width: usize,
}

impl Labyrinth {
    fn new() -> Self {
        Self {
            content: vec![],
            width: 0,
        }
    }

    fn parse(input: &str) -> Vec<Self> {
        let mut labyrinths = vec![Labyrinth::new()];
        for line in input.lines() {
            let line = line.trim();
            if line.is_empty() {
                // TODO Handle the case where we have reached the end of the file
                labyrinths.push(Labyrinth::new());
            } else {
                let mut data: Vec<Tile> = line
                    .as_bytes()
                    .iter()
                    .map(|c| Tile::parse(*c).expect("invalid character"))
                    .collect();
                let labyrinth = labyrinths.last_mut().unwrap();
                // TODO check that we don't have a length mismatch
                labyrinth.width = data.len();
                labyrinth.content.append(&mut data);
            }
        }
        labyrinths
    }

    /// Returns the number of steps for each robot to come back to its shelter
    fn solve(&self) -> usize {
        // TODO
        0
    }
}

impl fmt::Debug for Labyrinth {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let height = self.content.len().checked_div(self.width).unwrap_or(0);
        write!(f, "Labyrinth {}x{}", self.width, height)?;
        // `chunks` panics on a chunk size of zero, which an empty labyrinth has.
        for row in self.content.chunks(self.width.max(1)) {
            f.write_char('\n')?;
            for tile in row {
                f.write_char(tile.symbol())?;
            }
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn example() {
        let input = "\
            ###################
            #@#...#@....#@....#
            #.#.#.#.###.#.#####
            #...#.#.#.#.#.#...#
            #.#####.#.#.#.#.#.#
            #....S#...#S#...#S#
            ###################

            #########################
            #@..#.#@....#@..#.#@....#
            #.###.#.#####.#.#.#####.#
            #.....#.#...#.#.#.#.#...#
            #####.#.#.###.###.#.#.###
            #....S#....S#....S#....S#
            #########################

            #########################
            #@..#...#@....#.#@......#
            #.#.#.#.#.#####.#.#.#####
            #.#...#.#.#.....#.#.....#
            #.#######.#.###.#.#####.#
            #...#...#.#...#.#.#...#.#
            #.#.#.###.###.#.#.###.#.#
            #.#....S#.....#S#...#..S#
            #########################
        ";
        Labyrinth::parse(input);
        let labyrinths = Labyrinth::parse(&input);
        let mut labyrinths = labyrinths.iter();
        assert_eq!(labyrinths.next().unwrap().solve(), 28);
        assert_eq!(labyrinths.next().unwrap().solve(), 36);
        assert_eq!(labyrinths.next().unwrap().solve(), 48);
    }
}
