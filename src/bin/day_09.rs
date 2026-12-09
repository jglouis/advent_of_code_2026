use std::fs;

fn main() {
    let input = fs::read_to_string("data/day_09.txt").expect("Cannot open data file");
    let mut board = parse(&input);
    repair(&mut board);
    let time = print_time(&board);
    println!("{time}");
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

fn repair(damaged_board: &mut Vec<Vec<u8>>) {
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
        repair(&mut board);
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
    }
}
