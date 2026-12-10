use std::collections::VecDeque;
use std::fmt::{self, Write};
use std::fs;

fn main() {
    let input = fs::read_to_string("data/day_10.txt").expect("Cannot load data file");
    let labyrinths = Labyrinth::parse(&input);
    // for l in labyrinths.clone() {
    //     println!("{l:?}");
    // }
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
    robots_pos: Vec<usize>,
    content: Vec<Tile>,
    width: usize,
}

impl Labyrinth {
    /// Parses labyrinths separated by blank lines.
    fn parse(input: &str) -> Vec<Self> {
        let lines: Vec<&str> = input.lines().map(str::trim).collect();
        lines
            .split(|line| line.is_empty())
            .filter(|rows| !rows.is_empty())
            .map(Self::parse_one)
            .collect()
    }

    fn parse_one(rows: &[&str]) -> Self {
        let width = rows[0].len();
        assert!(
            rows.iter().all(|row| row.len() == width),
            "rows have different lengths"
        );
        let content: Vec<Tile> = rows
            .iter()
            .flat_map(|row| row.bytes())
            .map(|c| Tile::parse(c).expect("invalid character"))
            .collect();
        let robots_pos = content
            .iter()
            .enumerate()
            .filter(|(_, tile)| **tile == Tile::Robot)
            .map(|(pos, _)| pos)
            .collect();
        Self {
            robots_pos,
            content,
            width,
        }
    }

    /// Returns the total number of steps for every robot to come back to its shelter
    fn solve(&self) -> usize {
        self.robots_pos
            .iter()
            .map(|&robot| {
                self.steps_to_shelter(robot)
                    .expect("robot cannot reach any shelter")
            })
            .sum()
    }

    /// Breadth-first search for the length of the shortest path from `start` to a shelter.
    fn steps_to_shelter(&self, start: usize) -> Option<usize> {
        let mut visited = vec![false; self.content.len()];
        visited[start] = true;
        let mut queue = VecDeque::from([(start, 0)]);
        while let Some((pos, steps)) = queue.pop_front() {
            if self.content[pos] == Tile::Shelter {
                return Some(steps);
            }
            for next in self.neighbors(pos) {
                if !visited[next] && self.content[next] != Tile::Crystal {
                    visited[next] = true;
                    queue.push_back((next, steps + 1));
                }
            }
        }
        None
    }

    /// Positions directly above, below, left and right of `pos` that are inside the grid.
    fn neighbors(&self, pos: usize) -> impl Iterator<Item = usize> {
        let col = pos % self.width;
        let up = pos.checked_sub(self.width);
        let down = Some(pos + self.width).filter(|&p| p < self.content.len());
        let left = (col > 0).then(|| pos - 1);
        let right = (col + 1 < self.width).then(|| pos + 1);
        [up, down, left, right].into_iter().flatten()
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
