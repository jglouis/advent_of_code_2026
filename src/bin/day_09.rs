use std::fs;

fn main() {
    let input = fs::read_to_string("data/day_09.txt").expect("Cannot open data file");
    let mut board = parse(&input);
    partial_repair(&mut board);
    let time = print_time(&board);
    println!("{time}");
    repair(&mut board);
    println!("{}", print_time(&board));
}

// Directions: North, East, South, West.
const DIRS: [(isize, isize); 4] = [(-1, 0), (0, 1), (1, 0), (0, -1)];
const N: usize = 0;
const E: usize = 1;
const S: usize = 2;
const W: usize = 3;

/// Which directions a pipe opens toward, or None for '.', '#', etc.
fn openings(c: u8) -> Option<[bool; 4]> {
    let mut o = [false; 4];
    let (a, b) = match c {
        b'|' => (N, S),
        b'-' => (E, W),
        b'F' => (E, S),
        b'7' => (S, W),
        b'L' => (N, E),
        b'J' => (N, W),
        _ => return None,
    };
    o[a] = true;
    o[b] = true;
    Some(o)
}

fn pipe_for(a: usize, b: usize) -> u8 {
    match (a.min(b), a.max(b)) {
        (N, S) => b'|',
        (E, W) => b'-',
        (E, S) => b'F',
        (S, W) => b'7',
        (N, E) => b'L',
        (N, W) => b'J',
        _ => unreachable!(),
    }
}

#[derive(Clone, Copy, PartialEq)]
enum Link {
    Impossible,
    Mandatory,
    Unknown,
}

/// Helps deduce a '.' cell by looking at its neighbours.
/// Will return a '.' if it fails.
fn try_deduce_cell(x: usize, y: usize, board: &[Vec<u8>]) -> u8 {
    // Inspect all 4 cardinal neighbours and classify each connection as
    // impossible, mandatory or unknown.
    let links: Vec<Link> = DIRS
        .iter()
        .enumerate()
        .map(|(d, &(dr, dc))| {
            let r = x as isize + dr;
            let c = y as isize + dc;
            if r < 0 || c < 0 || r as usize >= board.len() || c as usize >= board[0].len() {
                return Link::Impossible;
            }
            let n = board[r as usize][c as usize];
            match openings(n) {
                // The neighbour must open back toward us: the opposite direction.
                Some(o) if o[(d + 2) % 4] => Link::Mandatory,
                Some(_) => Link::Impossible,
                None if n == b'.' => Link::Unknown,
                None => Link::Impossible, // '#' or anything else
            }
        })
        .collect();

    let mandatory: Vec<usize> = (0..4).filter(|&d| links[d] == Link::Mandatory).collect();
    let possible: Vec<usize> = (0..4).filter(|&d| links[d] != Link::Impossible).collect();

    if mandatory.len() > 2 {
        panic!("Cell ({x}, {y}) has {} mandatory connections", mandatory.len());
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

fn parse(input: &str) -> Vec<Vec<u8>> {
    input
        .lines()
        .map(|line| line.trim().as_bytes().to_vec())
        .filter(|row| !row.is_empty())
        .collect()
}

/// Full repair: the pipes form one single loop going through every cell that
/// is not a '#'. Neighbour deduction alone is not enough for that, so this is
/// a constraint solver working on the links between adjacent cells.
fn repair(damaged_board: &mut Vec<Vec<u8>>) {
    let mut solver = Solver::new(damaged_board);
    if !solver.solve() {
        panic!("The board cannot be repaired into a single loop");
    }
    solver.write_to(damaged_board);
}

const UNKNOWN: u8 = 0;
const ON: u8 = 1;
const OFF: u8 = 2;

enum Undo {
    Edge(usize),
    End(usize, usize),
}

/// Cells are numbered row by row. Every cell owns two edges: `2 * cell` links
/// it to its east neighbour and `2 * cell + 1` to its south neighbour.
struct Solver {
    height: usize,
    width: usize,
    wall: Vec<bool>,
    edges: Vec<u8>,
    /// Number of ON edges around each cell.
    degree: Vec<u8>,
    /// For a cell at the end of a path of ON edges: the other end of that path.
    end: Vec<usize>,
    on_count: usize,
    /// Number of cells the loop has to visit.
    cell_count: usize,
    trail: Vec<Undo>,
    queue: Vec<usize>,
}

impl Solver {
    fn new(board: &[Vec<u8>]) -> Self {
        let height = board.len();
        let width = board[0].len();
        let size = height * width;
        let wall: Vec<bool> = board.iter().flatten().map(|&c| c == b'#').collect();
        let mut solver = Solver {
            height,
            width,
            cell_count: wall.iter().filter(|&&w| !w).count(),
            wall,
            edges: vec![UNKNOWN; 2 * size],
            degree: vec![0; size],
            end: (0..size).collect(),
            on_count: 0,
            trail: Vec::new(),
            queue: (0..size).collect(),
        };
        for (cell, &c) in board.iter().flatten().enumerate() {
            let fixed = match c {
                b'#' => Some([false; 4]),
                _ => openings(c),
            };
            let Some(open) = fixed else { continue };
            for d in 0..4 {
                let ok = match solver.edge(cell, d) {
                    Some(e) => solver.set(e, if open[d] { ON } else { OFF }),
                    None => !open[d],
                };
                if !ok {
                    panic!("Cell ({}, {}) is inconsistent", cell / width, cell % width);
                }
            }
        }
        solver
    }

    /// The edge leaving `cell` in direction `d`, if it stays on the board.
    fn edge(&self, cell: usize, d: usize) -> Option<usize> {
        let (row, column) = (cell / self.width, cell % self.width);
        match d {
            N => (row > 0).then(|| 2 * (cell - self.width) + 1),
            E => (column + 1 < self.width).then_some(2 * cell),
            S => (row + 1 < self.height).then_some(2 * cell + 1),
            _ => (column > 0).then(|| 2 * (cell - 1)),
        }
    }

    /// The two cells linked by an edge.
    fn cells_of(&self, e: usize) -> (usize, usize) {
        let cell = e / 2;
        (cell, if e % 2 == 0 { cell + 1 } else { cell + self.width })
    }

    /// Decides an edge. Returns false when this contradicts the rules.
    fn set(&mut self, e: usize, value: u8) -> bool {
        if self.edges[e] != UNKNOWN {
            return self.edges[e] == value;
        }
        let (a, b) = self.cells_of(e);
        if value == ON {
            if self.degree[a] == 2 || self.degree[b] == 2 {
                return false;
            }
            let (end_a, end_b) = (self.end[a], self.end[b]);
            let last_edge = self.on_count + 1 == self.cell_count;
            if end_a == b {
                // This closes a loop, which is only fine if it is the whole loop.
                if !last_edge {
                    return false;
                }
            } else {
                // Two paths get merged into one.
                self.trail.push(Undo::End(end_a, self.end[end_a]));
                self.trail.push(Undo::End(end_b, self.end[end_b]));
                self.end[end_a] = end_b;
                self.end[end_b] = end_a;
            }
            self.edges[e] = ON;
            self.degree[a] += 1;
            self.degree[b] += 1;
            self.on_count += 1;
            self.trail.push(Undo::Edge(e));
            // The two ends of the merged path must not be joined too early.
            if end_a != b && self.on_count + 1 != self.cell_count {
                for d in 0..4 {
                    if let Some(f) = self.edge(end_a, d) {
                        let (x, y) = self.cells_of(f);
                        if (x == end_b || y == end_b) && self.edges[f] == UNKNOWN {
                            self.set(f, OFF);
                        }
                    }
                }
            }
        } else {
            self.edges[e] = OFF;
            self.trail.push(Undo::Edge(e));
        }
        self.queue.push(a);
        self.queue.push(b);
        true
    }

    fn undo(&mut self, mark: usize) {
        while self.trail.len() > mark {
            match self.trail.pop().unwrap() {
                Undo::End(cell, previous) => self.end[cell] = previous,
                Undo::Edge(e) => {
                    if self.edges[e] == ON {
                        let (a, b) = self.cells_of(e);
                        self.degree[a] -= 1;
                        self.degree[b] -= 1;
                        self.on_count -= 1;
                    }
                    self.edges[e] = UNKNOWN;
                }
            }
        }
    }

    /// Every cell has exactly two ON edges: apply that until nothing moves.
    fn propagate(&mut self) -> bool {
        while let Some(cell) = self.queue.pop() {
            if self.wall[cell] {
                continue;
            }
            let around: Vec<usize> = (0..4).filter_map(|d| self.edge(cell, d)).collect();
            let on = around.iter().filter(|&&e| self.edges[e] == ON).count();
            let unknown = around.iter().filter(|&&e| self.edges[e] == UNKNOWN).count();
            let forced = if on > 2 || on + unknown < 2 {
                self.queue.clear();
                return false;
            } else if on == 2 {
                OFF
            } else if on + unknown == 2 {
                ON
            } else {
                continue;
            };
            for e in around {
                if self.edges[e] == UNKNOWN && !self.set(e, forced) {
                    self.queue.clear();
                    return false;
                }
            }
        }
        true
    }

    /// Next edge to guess: the one extending the most constrained path end.
    fn pick(&self) -> Option<usize> {
        let mut best: Option<(usize, usize)> = None;
        for cell in 0..self.wall.len() {
            let mut unknown = (0..4)
                .filter_map(|d| self.edge(cell, d))
                .filter(|&e| self.edges[e] == UNKNOWN);
            let Some(first) = unknown.next() else { continue };
            let score = 2 * (1 + unknown.count()) + usize::from(self.degree[cell] == 0);
            if best.is_none_or(|(s, _)| score < s) {
                best = Some((score, first));
            }
        }
        best.map(|(_, e)| e)
    }

    /// Depth-first search over the edges propagation could not decide.
    fn solve(&mut self) -> bool {
        if !self.propagate() {
            return false;
        }
        let mut guesses: Vec<(usize, usize)> = Vec::new();
        loop {
            let Some(e) = self.pick() else { return true };
            guesses.push((self.trail.len(), e));
            if self.set(e, ON) && self.propagate() {
                continue;
            }
            // Dead end: go back to the last guess that can still be flipped.
            loop {
                let Some((mark, e)) = guesses.pop() else { return false };
                self.queue.clear();
                self.undo(mark);
                if self.set(e, OFF) && self.propagate() {
                    break;
                }
            }
        }
    }

    fn write_to(&self, board: &mut [Vec<u8>]) {
        for cell in 0..self.wall.len() {
            if self.wall[cell] {
                continue;
            }
            let open: Vec<usize> = (0..4)
                .filter(|&d| self.edge(cell, d).is_some_and(|e| self.edges[e] == ON))
                .collect();
            board[cell / self.width][cell % self.width] = pipe_for(open[0], open[1]);
        }
    }
}

fn partial_repair(damaged_board: &mut Vec<Vec<u8>>) {
    let max_r = damaged_board.len();
    let max_c = damaged_board[0].len();
    // Each deduction can unlock neighbours, so sweep until nothing changes.
    loop {
        let mut changed = false;
        for row in 0..max_r {
            for column in 0..max_c {
                if damaged_board[row][column] != b'.' {
                    continue;
                }
                let deduced = try_deduce_cell(row, column, damaged_board);
                if deduced != b'.' {
                    damaged_board[row][column] = deduced;
                    changed = true;
                }
            }
        }
        if !changed {
            break;
        }
    }
}

fn print_time(board: &[Vec<u8>]) -> usize {
    let mut total = 0;
    for (i, row) in board.iter().enumerate() {
        for (j, cell) in row.iter().enumerate() {
            let base = match cell {
                b'|' => 2,
                b'-' => 3,
                b'F' => 5,
                b'7' => 7,
                b'L' => 11,
                b'J' => 13,
                _ => 0,
            };
            let position_factor = 1 + i + 1000 * j;
            total += base * position_factor;
        }
    }
    total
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
        let board = parse(input);
        let time = print_time(&board);
        assert_eq!(time, 50104);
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
        let mut board = parse(input);
        partial_repair(&mut board);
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
        let board_repaired = parse(input_repaired);
        for row in &board {
            println!("{}", String::from_utf8_lossy(row));
        }
        assert_eq!(board, board_repaired);
        let time = print_time(&board);
        assert_eq!(time, 1853455);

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
        let board_repaired_full = parse(&input_repaired_full);
        repair(&mut board);
        assert_eq!(board, board_repaired_full);
        assert_eq!(print_time(&board), 2663193);
    }
}
