use std::cmp::Reverse;
use std::collections::{BinaryHeap, HashMap, VecDeque};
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
    let solution: usize = labyrinths.iter().map(|l| l.solve_broadcast()).product();
    println!("{solution}");
}

#[derive(Clone, Copy)]
enum Dir {
    North,
    East,
    South,
    West,
}

impl Dir {
    const ALL: [Dir; 4] = [Dir::North, Dir::East, Dir::South, Dir::West];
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
        let mut robots_pos = Vec::new();
        let content: Vec<Tile> = rows
            .iter()
            .flat_map(|row| row.bytes())
            .enumerate()
            .map(|(pos, c)| {
                let tile = Tile::parse(c).expect("invalid character");
                if tile == Tile::Robot {
                    robots_pos.push(pos);
                }
                tile
            })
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
                if !visited[next] {
                    visited[next] = true;
                    queue.push_back((next, steps + 1));
                }
            }
        }
        None
    }

    /// Returns the fewest broadcast instructions needed to have every robot in a shelter at
    /// the same time. A broadcast instruction moves every robot that is able to move.
    ///
    /// This is an A* search over the positions of all robots at once. Its estimate of the
    /// remaining instructions is the distance to a shelter of the robot that is furthest
    /// from one, which can never be more than what is really needed.
    ///
    /// Robots are assumed to be alone in their compartment, so they never block each other.
    fn solve_broadcast(&self) -> usize {
        let distances = self.shelter_distances();
        let estimate = |robots: &[usize]| {
            robots
                .iter()
                .map(|&pos| distances[pos].expect("robot cannot reach any shelter"))
                .max()
                .unwrap_or(0)
        };

        let start = self.robots_pos.clone();
        // Fewest instructions found so far to bring the robots to each set of positions.
        let mut fewest = HashMap::from([(start.clone(), 0)]);
        // Ordered by instructions sent plus the estimate of those still needed.
        let mut queue = BinaryHeap::from([Reverse((estimate(&start), 0, start))]);
        while let Some(Reverse((_, total_instr, robots))) = queue.pop() {
            if robots.iter().all(|&pos| self.content[pos] == Tile::Shelter) {
                return total_instr;
            }
            if fewest[&robots] < total_instr {
                // These positions have since been reached with fewer instructions.
                continue;
            }
            for dir in Dir::ALL {
                let moved: Vec<usize> = robots
                    .iter()
                    .map(|&pos| self.step(pos, dir).unwrap_or(pos))
                    .collect();
                let total_instr = total_instr + 1;
                if fewest.get(&moved).is_none_or(|&known| total_instr < known) {
                    fewest.insert(moved.clone(), total_instr);
                    queue.push(Reverse((total_instr + estimate(&moved), total_instr, moved)));
                }
            }
        }
        panic!("robots cannot all be in a shelter at the same time");
    }

    /// Breadth-first search from every shelter at once: the number of steps from each tile
    /// to its nearest shelter, or `None` if no shelter can be reached from it.
    fn shelter_distances(&self) -> Vec<Option<usize>> {
        let mut distances = vec![None; self.content.len()];
        let mut queue = VecDeque::new();
        for (pos, tile) in self.content.iter().enumerate() {
            if *tile == Tile::Shelter {
                distances[pos] = Some(0);
                queue.push_back((pos, 0));
            }
        }
        while let Some((pos, steps)) = queue.pop_front() {
            for next in self.neighbors(pos) {
                if distances[next].is_none() {
                    distances[next] = Some(steps + 1);
                    queue.push_back((next, steps + 1));
                }
            }
        }
        distances
    }

    /// Tiles a robot can move to from `pos` in a single step.
    fn neighbors(&self, pos: usize) -> impl Iterator<Item = usize> {
        Dir::ALL
            .into_iter()
            .filter_map(move |dir| self.step(pos, dir))
    }

    /// The tile reached by moving from `pos` in direction `dir`, or `None` if that tile is
    /// a crystal or outside the grid.
    fn step(&self, pos: usize, dir: Dir) -> Option<usize> {
        let col = pos % self.width;
        let next = match dir {
            Dir::North => pos.checked_sub(self.width)?,
            Dir::South => pos + self.width,
            Dir::West if col > 0 => pos - 1,
            Dir::East if col + 1 < self.width => pos + 1,
            Dir::West | Dir::East => return None,
        };
        (self.content.get(next)? != &Tile::Crystal).then_some(next)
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

    const EXAMPLE: &str = "\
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

    #[test]
    fn parse_robot_positions() {
        let labyrinths = Labyrinth::parse("@..@\n.@S@");
        assert_eq!(labyrinths[0].robots_pos, [0, 3, 5, 7]);
        assert_eq!(format!("{:?}", labyrinths[0]), "Labyrinth 4x2\n@..@\n.@S@");
    }

    #[test]
    fn example() {
        let input = EXAMPLE;
        Labyrinth::parse(input);
        let labyrinths = Labyrinth::parse(input);
        let mut labyrinths = labyrinths.iter();
        assert_eq!(labyrinths.next().unwrap().solve(), 28);
        assert_eq!(labyrinths.next().unwrap().solve(), 36);
        assert_eq!(labyrinths.next().unwrap().solve(), 48);
    }

    #[test]
    fn example_broadcast() {
        let labyrinths = Labyrinth::parse(EXAMPLE);
        let instructions: Vec<usize> = labyrinths.iter().map(|l| l.solve_broadcast()).collect();
        assert_eq!(instructions, [21, 16, 34]);
    }
}
