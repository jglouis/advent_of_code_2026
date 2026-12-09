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

/// The cell next to (row, column) in direction `d`, unless that is off the board.
fn neighbour(board: &[Vec<u8>], row: usize, column: usize, d: usize) -> Option<(usize, usize)> {
    let r = row.checked_add_signed(DIRS[d].0)?;
    let c = column.checked_add_signed(DIRS[d].1)?;
    (r < board.len() && c < board[0].len()).then_some((r, c))
}

/// `paths` is a union-find over the cells (numbered row by row): two cells
/// have the same root when traces already link them into one path.
fn root(paths: &mut [usize], mut cell: usize) -> usize {
    while paths[cell] != cell {
        paths[cell] = paths[paths[cell]];
        cell = paths[cell];
    }
    cell
}

/// Records in `paths` the two cells the pipe at (row, column) connects to.
fn link(board: &[Vec<u8>], paths: &mut [usize], row: usize, column: usize) {
    let Some(open) = openings(board[row][column]) else { return };
    let width = board[0].len();
    for d in (0..4).filter(|&d| open[d]) {
        if let Some((r, c)) = neighbour(board, row, column, d) {
            let (a, b) = (root(paths, row * width + column), root(paths, r * width + c));
            paths[a] = b;
        }
    }
}

/// Helps deduce a '.' cell by looking at its neighbours.
/// Will return a '.' if it fails.
fn try_deduce_cell(x: usize, y: usize, board: &[Vec<u8>], paths: &mut [usize], no_early_loop: bool) -> u8 {
    let width = board[0].len();
    // Inspect all 4 cardinal neighbours and classify each connection as
    // impossible, mandatory or unknown.
    let links: Vec<Link> = (0..4)
        .map(|d| {
            let Some((r, c)) = neighbour(board, x, y, d) else { return Link::Impossible };
            match openings(board[r][c]) {
                // The neighbour must open back toward us: the opposite direction.
                Some(o) if o[(d + 2) % 4] => Link::Mandatory,
                Some(_) => Link::Impossible,
                None if board[r][c] != b'.' => Link::Impossible, // '#' or anything else
                // Both cells are ends of the same path: linking them closes a loop.
                None if no_early_loop && root(paths, x * width + y) == root(paths, r * width + c) => {
                    Link::Impossible
                }
                None => Link::Unknown,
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

/// Deduces what it can from the neighbours alone.
fn partial_repair(damaged_board: &mut [Vec<u8>]) {
    deduce(damaged_board, false);
}

/// Deduces every cell, knowing that all the traces form one single loop.
fn repair(damaged_board: &mut [Vec<u8>]) {
    deduce(damaged_board, true);
    assert!(!damaged_board.iter().flatten().any(|&c| c == b'.'), "Deduction alone got stuck");
}

fn deduce(board: &mut [Vec<u8>], single_loop: bool) {
    let (max_r, max_c) = (board.len(), board[0].len());
    let mut paths: Vec<usize> = (0..max_r * max_c).collect();
    for row in 0..max_r {
        for column in 0..max_c {
            link(board, &mut paths, row, column);
        }
    }
    let mut damaged = board.iter().flatten().filter(|&&c| c == b'.').count();
    // Each deduction can unlock neighbours, so sweep until nothing changes.
    loop {
        let mut changed = false;
        for row in 0..max_r {
            for column in 0..max_c {
                if board[row][column] != b'.' {
                    continue;
                }
                // Only the link between the last two cells may close the loop.
                let no_early_loop = single_loop && damaged > 2;
                let deduced = try_deduce_cell(row, column, board, &mut paths, no_early_loop);
                if deduced != b'.' {
                    board[row][column] = deduced;
                    link(board, &mut paths, row, column);
                    damaged -= 1;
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
    fn example_small_board() {
        let input = "\
            ...#..
            ......
            F...F.
            L..7..
            ......
            ...#..
            ";
        let mut board = parse(input);
        partial_repair(&mut board);
        assert_eq!(print_time(&board), 290521);
        repair(&mut board);
        assert_eq!(print_time(&board), 662985);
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
