use std::{fs, io::BufRead};

fn main() {
    let map = read_file_to_bool_matrix("data/day_03.txt").expect("Cannot open data file");
    let count = count_square_of_trees(&map);
    println!("number of squares: {count}");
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
}
