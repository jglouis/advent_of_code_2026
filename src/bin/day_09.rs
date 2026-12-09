use std::fs;

fn main() {
    let input = fs::read_to_string("data/day_09.txt").expect("Cannot open data file");
    let mut board = parse(&input);
    repair(&mut board);
    let time = print_time(&board);
    println!("{time}");
}

fn parse(input: &str) -> Vec<Vec<u8>> {
    vec![]
}

fn repair(damaged_board: &mut Vec<Vec<u8>>) {
    //TODO
}

fn print_time(board: &Vec<Vec<u8>>) -> usize {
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
    use crate::print_time;

    #[test]
    fn example_print_time() {
        let board = "\
            F-7
            |#|
            L-J
            ";
        let board = board.lines()
            .map(|line| line.trim().as_bytes().to_vec()) // or line.as_bytes().to_owned()
            .collect();
        let time = print_time(&board);
        assert_eq!(time, 50104);
    }
}
