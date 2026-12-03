use std::{fs, io::BufRead};

fn main() {
    let map = read_file_to_bool_matrix("data/day_03.txt").expect("Cannot open data file");
    let count = count_square_of_trees(&map);
    println!("number of squares: {count}");
    let rotated_count = count_rotated_square_of_trees(&map);
    println!("number of rotated squares: {rotated_count}");
}

/// Produces a map of boolean. True if there is a tree at that position.
fn read_file_to_bool_matrix(path: &str) -> Result<Vec<Vec<bool>>, std::io::Error> {
    let file = fs::File::open(path)?;
    let reader = std::io::BufReader::new(file);
    let char_matrix: Vec<Vec<bool>> = reader
        .lines()
        .filter_map(|line_result| {
            line_result.ok().map(|line| line.chars().map(|c| c == '#').collect::<Vec<bool>>())
        })
        .collect();
    Ok(char_matrix)
}

fn count_square_of_trees(map: &Vec<Vec<bool>>) -> u32 {
    let mut row = 0;
    let mut column = 0;
    let mut count = 0;
    loop {
        if map[row][column] {
            let mut next_tree_column = column + 1;
            while next_tree_column < map[row].len() {
                if map[row][next_tree_column] {
                    let square_size = next_tree_column - column;
                    let bottom_row = row + square_size;
                    if bottom_row < map.len()
                    && map[bottom_row][column]
                    && map[bottom_row][next_tree_column]
                    {
                        count += 1;
                    }
                }
                next_tree_column += 1;
                if map[row].len() == next_tree_column {
                    break;
                }
            }
        }
        column += 1;
        if column == map[0].len() {
            column = 0;
            row += 1;
            if row == map.len() {
                return count;
            }
        }
    }
}

fn count_rotated_square_of_trees(map: &Vec<Vec<bool>>) -> u32 {
    let rows = map.len() as i64;
    let cols = map[0].len() as i64;
    let mut count = 0;

    // Axis-aligned squares: top-left (r, c), size s > 0
    for r in 0..rows {
        for c in 0..cols {
            if !map[r as usize][c as usize] {
                continue;
            }
            for s in 1..cols - c {
                let r2 = r + s;
                if r2 >= rows {
                    break;
                }
                if map[r as usize][(c + s) as usize]
                    && map[r2 as usize][c as usize]
                    && map[r2 as usize][(c + s) as usize]
                {
                    count += 1;
                }
            }
        }
    }

    // Rotated (45°) squares: top corner (r, c), step (dr, dc) with dr > 0, dc > 0
    for r in 0..rows {
        for c in 0..cols {
            if !map[r as usize][c as usize] {
                continue;
            }
            for dr in 1..rows {
                for dc in 1..cols {
                    let cr = r + dr;
                    let cc = c + dc;
                    let br = r + dr + dc;
                    let bc = c + dc - dr;
                    let lr = r + dc;
                    let lc = c as i64 - dr;

                    if cr < 0 || cr >= rows
                        || cc < 0 || cc >= cols
                        || br < 0 || br >= rows
                        || bc < 0 || bc >= cols
                        || lr < 0 || lr >= rows
                        || lc < 0 || lc >= cols
                    {
                        continue;
                    }

                    if map[cr as usize][cc as usize]
                        && map[br as usize][bc as usize]
                        && map[lr as usize][lc as usize]
                    {
                        count += 1;
                    }
                }
            }
        }
    }

    count
}


#[cfg(test)]
mod tests {
    use super::*;

    fn parse_map(s: &str) -> Vec<Vec<bool>> {
        s.lines()
            .map(|line| line.trim())
            .filter(|line| !line.is_empty())
            .map(|line| line.chars().map(|c| c == '#').collect())
            .collect()
    }

    #[test]
    fn count_square_map_01() {
        let map = parse_map("\
            #...#
            .....
            .....
            .....
            #...#
            ");
        assert_eq!(count_square_of_trees(&map), 1);
    }

    #[test]
    fn count_square_map_02() {
        let map = parse_map("\
            .#..#
            .....
            .....
            .#..#
            .....
            ");
        assert_eq!(count_square_of_trees(&map), 1);
    }

    #[test]
    fn count_square_map_03() {
        let map = parse_map("\
            .....
            .....
            .##..
            .##..
            .....
            ");
        assert_eq!(count_square_of_trees(&map), 1);
    }

    #[test]
    fn count_square_map_04() {
        let map = parse_map("\
            #.###
            .##.#
            ##.##
            .#.#.
            .##.#
            ");
        assert_eq!(count_square_of_trees(&map), 1);
    }

    #[test]
    fn count_square_map_05() {
        let map = parse_map("\
            #..#
            .##.
            .##.
            #..#
            ");
        assert_eq!(count_square_of_trees(&map), 2);
    }

    #[test]
    fn count_square_map_06() {
        let map = parse_map("\
            #...#
            .....
            ..#.#
            .....
            #.#.#
            ");
        assert_eq!(count_square_of_trees(&map), 2);
    }

    #[test]
    fn count_square_map_07() {
        let map = parse_map("\
            #...#..
            .......
            ..#...#
            .......
            #...#..
            .......
            ..#...#
            ");
        assert_eq!(count_square_of_trees(&map), 2);
    }

    #[test]
    fn count_square_map_08() {
        let map = parse_map("\
            .##..
            .##.#
            .....
            #.##.
            ..##.
            ");
        assert_eq!(count_square_of_trees(&map), 2);
    }

    #[test]
    fn count_square_map_09() {
        let map = parse_map("\
            #.#.#
            .....
            #.#.#
            .....
            #.#.#
            ");
        assert_eq!(count_square_of_trees(&map), 5);
    }

    #[test]
    fn count_square_map_10() {
        let map = parse_map("\
            #####
            #####
            #####
            #####
            #####
            ");
        assert_eq!(count_square_of_trees(&map), 30);
    }

    #[test]
    fn count_rotated_square_map_01() {
        let map = parse_map("\
            #...#
            .....
            .....
            .....
            #...#
            ");
        assert_eq!(count_rotated_square_of_trees(&map), 1);
    }

    #[test]
    fn count_rotated_square_map_02() {
        let map = parse_map("\
            .#...
            ....#
            .....
            #....
            ...#.
            ");
        assert_eq!(count_rotated_square_of_trees(&map), 1);
    }

    #[test]
    fn count_rotated_square_map_03() {
        let map = parse_map("\
            ..#..
            .....
            #...#
            .....
            ..#..
            ");
        assert_eq!(count_rotated_square_of_trees(&map), 1);
    }

    #[test]
    fn count_rotated_square_map_04() {
        let map = parse_map("\
            ....#..
            .......
            #......
            .......
            ......#
            .......
            ..#....
            ");
        assert_eq!(count_rotated_square_of_trees(&map), 1);
    }

    #[test]
    fn count_rotated_square_map_05() {
        let map = parse_map("\
            #..#..#
            .......
            .......
            #..#..#
            .......
            .......
            #..#..#
            ");
        assert_eq!(count_rotated_square_of_trees(&map), 6);
    }

    #[test]
    fn count_rotated_square_map_06() {
        let map = parse_map("\
            ..#....
            ....#..
            .#....#
            ...#...
            #....#.
            ..#....
            ....#..
            ");
        assert_eq!(count_rotated_square_of_trees(&map), 6);
    }

    #[test]
    fn count_rotated_square_map_07() {
        let map = parse_map("\
            #.###
            .##.#
            ##.##
            .#.#.
            .##.#
            ");
        assert_eq!(count_rotated_square_of_trees(&map), 5);
    }

    #[test]
    fn count_rotated_square_map_08() {
        let map = parse_map("\
            #######
            #######
            #######
            #######
            #######
            #######
            #######
            ");
        assert_eq!(count_rotated_square_of_trees(&map), 196);
    }

}
