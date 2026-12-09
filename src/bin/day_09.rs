use std::{fmt, fs};

fn main() {
    let input = fs::read_to_string("data/day_09.txt").expect("Cannot open data file");
    let mut board = Board::parse(&input);
    board.partial_repair();
    println!("{}", board.print_time());
    board.repair();
    println!("{}", board.print_time());
}

#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
enum Dir {
    North,
    East,
    South,
    West,
}
use Dir::{East, North, South, West};

impl Dir {
    const ALL: [Dir; 4] = [North, East, South, West];

    /// How (row, column) change when moving one cell in this direction.
    fn step(self) -> (isize, isize) {
        match self {
            North => (-1, 0),
            East => (0, 1),
            South => (1, 0),
            West => (0, -1),
        }
    }

    fn opposite(self) -> Dir {
        match self {
            North => South,
            East => West,
            South => North,
            West => East,
        }
    }
}

/// The two directions a pipe opens toward, or None for '.', '#', etc.
fn openings(c: u8) -> Option<[Dir; 2]> {
    match c {
        b'|' => Some([North, South]),
        b'-' => Some([East, West]),
        b'F' => Some([East, South]),
        b'7' => Some([South, West]),
        b'L' => Some([North, East]),
        b'J' => Some([North, West]),
        _ => None,
    }
}

fn pipe_for(a: Dir, b: Dir) -> u8 {
    match (a.min(b), a.max(b)) {
        (North, South) => b'|',
        (East, West) => b'-',
        (East, South) => b'F',
        (South, West) => b'7',
        (North, East) => b'L',
        (North, West) => b'J',
        _ => unreachable!(),
    }
}

#[derive(Clone, Copy, PartialEq)]
enum Link {
    Impossible,
    Mandatory,
    Unknown,
}

/// Remembers which cells are already connected to each other by traces, so
/// that we can tell when a new link would close a loop.
///
/// This is a "union-find". Every cell has a parent: another cell of the same
/// path, or itself. Following the parents from any cell ends at the one cell
/// of the path that is its own parent, the path's root. Two cells are
/// connected exactly when they lead to the same root.
struct Paths {
    parent: Vec<usize>,
}

impl Paths {
    /// At first nothing is connected: every cell is alone and is its own root.
    fn new(cell_count: usize) -> Self {
        Paths { parent: (0..cell_count).collect() }
    }

    /// The root of the path `cell` is part of.
    fn root(&mut self, mut cell: usize) -> usize {
        while self.parent[cell] != cell {
            // Only a shortcut for next time: skip one step by pointing this
            // cell to its grandparent.
            self.parent[cell] = self.parent[self.parent[cell]];
            cell = self.parent[cell];
        }
        cell
    }

    /// A trace now links `a` and `b`: their two paths become a single one.
    fn join(&mut self, a: usize, b: usize) {
        let (root_a, root_b) = (self.root(a), self.root(b));
        self.parent[root_a] = root_b;
    }

    /// Whether traces already lead from `a` to `b`.
    fn connected(&mut self, a: usize, b: usize) -> bool {
        self.root(a) == self.root(b)
    }
}

/// The mainboard, stored row by row in one flat vector: the cell at
/// (row, column) has index `row * width + column`.
#[derive(PartialEq)]
struct Board {
    cells: Vec<u8>,
    width: usize,
}

/// Prints the board the way the puzzle draws it.
impl fmt::Debug for Board {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        for row in self.cells.chunks(self.width) {
            writeln!(f, "{}", String::from_utf8_lossy(row))?;
        }
        Ok(())
    }
}

impl Board {
    fn parse(input: &str) -> Self {
        let rows: Vec<&str> = input.lines().map(str::trim).filter(|row| !row.is_empty()).collect();
        let width = rows[0].len();
        assert!(rows.iter().all(|row| row.len() == width), "Rows have different lengths");
        Board { cells: rows.concat().into_bytes(), width }
    }

    /// The cell next to `cell` in direction `d`, unless that is off the board.
    fn neighbour(&self, cell: usize, d: Dir) -> Option<usize> {
        let (row_step, column_step) = d.step();
        let row = (cell / self.width).checked_add_signed(row_step)?;
        let column = (cell % self.width).checked_add_signed(column_step)?;
        (row < self.cells.len() / self.width && column < self.width).then_some(row * self.width + column)
    }

    /// If `cell` is a pipe, records in `paths` that it is connected to the two
    /// cells it opens toward. Does nothing for '.' and '#'.
    fn join_pipe(&self, paths: &mut Paths, cell: usize) {
        let Some(open) = openings(self.cells[cell]) else { return };
        for d in open {
            if let Some(next) = self.neighbour(cell, d) {
                paths.join(cell, next);
            }
        }
    }

    /// Helps deduce a '.' cell by looking at its neighbours.
    /// Will return a '.' if it fails.
    ///
    /// With `no_early_loop`, a neighbour this cell is already connected to is
    /// ruled out, since linking the two would close a loop.
    fn try_deduce_cell(&self, cell: usize, paths: &mut Paths, no_early_loop: bool) -> u8 {
        // Inspect all 4 cardinal neighbours and classify each connection as
        // impossible, mandatory or unknown.
        let links = Dir::ALL.map(|d| {
            let Some(next) = self.neighbour(cell, d) else { return Link::Impossible };
            match openings(self.cells[next]) {
                // The neighbour must open back toward us: the opposite direction.
                Some(o) if o.contains(&d.opposite()) => Link::Mandatory,
                Some(_) => Link::Impossible,
                None if self.cells[next] != b'.' => Link::Impossible, // '#' or anything else
                // Both damaged cells are the two ends of the same path:
                // linking them would close a loop.
                None if no_early_loop && paths.connected(cell, next) => Link::Impossible,
                None => Link::Unknown,
            }
        });

        let all = Dir::ALL.into_iter();
        let mandatory: Vec<Dir> = all.clone().filter(|&d| links[d as usize] == Link::Mandatory).collect();
        let possible: Vec<Dir> = all.filter(|&d| links[d as usize] != Link::Impossible).collect();

        if mandatory.len() > 2 {
            let (row, column) = (cell / self.width, cell % self.width);
            panic!("Cell ({row}, {column}) has {} mandatory connections", mandatory.len());
        }
        if mandatory.len() == 2 {
            return pipe_for(mandatory[0], mandatory[1]);
        }
        // Two impossible => the two remaining directions are the connections.
        if possible.len() == 2 {
            return pipe_for(possible[0], possible[1]);
        }
        b'.'
    }

    /// Deduces what it can from the neighbours alone.
    fn partial_repair(&mut self) {
        self.deduce(false);
    }

    /// Deduces every cell, knowing that all the traces form one single loop.
    fn repair(&mut self) {
        self.deduce(true);
        assert!(!self.cells.contains(&b'.'), "Deduction alone got stuck");
    }

    /// Sweeps over the damaged cells, deducing what it can. With `single_loop`,
    /// it also uses the fact that the traces must form one loop and no more.
    fn deduce(&mut self, single_loop: bool) {
        // Start from the connections made by the pipes already on the board.
        let mut paths = Paths::new(self.cells.len());
        for cell in 0..self.cells.len() {
            self.join_pipe(&mut paths, cell);
        }
        let mut damaged_left = self.cells.iter().filter(|&&c| c == b'.').count();
        // Each deduction can unlock neighbours, so sweep until nothing changes.
        loop {
            let mut changed = false;
            for cell in 0..self.cells.len() {
                if self.cells[cell] != b'.' {
                    continue;
                }
                // A loop closed while other cells are still damaged would
                // leave them out. Once only two are left, the link between
                // them is the one that completes the single loop.
                let no_early_loop = single_loop && damaged_left > 2;
                let deduced = self.try_deduce_cell(cell, &mut paths, no_early_loop);
                if deduced != b'.' {
                    self.cells[cell] = deduced;
                    self.join_pipe(&mut paths, cell);
                    damaged_left -= 1;
                    changed = true;
                }
            }
            if !changed {
                break;
            }
        }
    }

    fn print_time(&self) -> usize {
        let mut total = 0;
        for (cell, c) in self.cells.iter().enumerate() {
            let base = match c {
                b'|' => 2,
                b'-' => 3,
                b'F' => 5,
                b'7' => 7,
                b'L' => 11,
                b'J' => 13,
                _ => 0,
            };
            let position_factor = 1 + cell / self.width + 1000 * (cell % self.width);
            total += base * position_factor;
        }
        total
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn example_print_time() {
        let input = "\
            F-7
            |#|
            L-J
            ";
        let board = Board::parse(input);
        assert_eq!(board.print_time(), 50104);
    }

    #[test]
    fn example_small_board() {
        let input = "\
            ...#..
            ......
            F...F.
            L..7..
            ......
            ...#..
            ";
        let mut board = Board::parse(input);
        board.partial_repair();
        assert_eq!(board.print_time(), 290521);
        board.repair();
        assert_eq!(board.print_time(), 662985);
    }

    #[test]
    fn example_larger_board() {
        let input = "\
            ..........
            .|.F..|...
            ..|....-..
            ...L.F-..J
            L...#...-.
            .....-...|
            ..7#L..|..
            |.........
            ..||..-.-.
            ..........
            ";
        let mut board = Board::parse(input);
        board.partial_repair();
        let input_repaired = "\
            F7F-.....7
            |||F..|L..
            ..||FJL-..
            ...LJF-..J
            L..7#L..-7
            F..JF-.F7|
            |F7#L..|||
            |||F...JLJ
            ||||..---7
            LJLJL----J
            ";
        assert_eq!(board, Board::parse(input_repaired));
        assert_eq!(board.print_time(), 1853455);

        let input_repaired_full = "\
            F7F-7F7F-7
            |||FJ||L7|
            ||||FJL-J|
            |LJLJF---J
            L--7#L---7
            F--JF-7F7|
            |F7#L7||||
            |||F7|LJLJ
            |||||L---7
            LJLJL----J
            ";
        board.repair();
        assert_eq!(board, Board::parse(input_repaired_full));
        assert_eq!(board.print_time(), 2663193);
    }
}
