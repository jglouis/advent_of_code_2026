use std::fs;

fn main() {
    let map = read_file_to_bool_matrix("data/day_03.txt").expect("Cannot open data file");
    let count = count_square_of_trees(&map);
    println!("number of squares: {count}");
    let rotated_count = count_rotated_square_of_trees(&map);
    println!("number of rotated squares: {rotated_count}");
}

/// Produces a map of boolean. True if there is a tree at that position.
fn read_file_to_bool_matrix(path: &str) -> Result<Vec<Vec<bool>>, std::io::Error> {
    let content = fs::read_to_string(path)?;
    Ok(content
        .lines()
        .map(|line| line.chars().map(|c| c == '#').collect())
        .collect())
}

/// Counts axis-aligned squares whose four corners are trees.
fn count_square_of_trees(map: &[Vec<bool>]) -> u32 {
    let rows = map.len();
    let cols = map[0].len();
    let mut count = 0;
    // Top-left corner (r, c), side length s > 0.
    for r in 0..rows {
        for c in 0..cols {
            if !map[r][c] {
                continue;
            }
            for s in 1..cols - c {
                let r2 = r + s;
                if r2 >= rows {
                    break;
                }
                if map[r][c + s] && map[r2][c] && map[r2][c + s] {
                    count += 1;
                }
            }
        }
    }
    count
}

/// Counts squares at any orientation whose four corners are trees.
fn count_rotated_square_of_trees(map: &[Vec<bool>]) -> u32 {
    let rows = map.len();
    let cols = map[0].len();
    let mut count = 0;
    // Top corner (r, c), edge vector (dr, dc) with dr >= 0, dc >= 1.
    // dr == 0 gives the axis-aligned squares; each square is counted once.
    for r in 0..rows {
        for c in 0..cols {
            if !map[r][c] {
                continue;
            }
            for dr in 0..=c {
                for dc in 1..cols - c {
                    let br = r + dr + dc;
                    if br >= rows {
                        break;
                    }
                    if map[r + dr][c + dc] && map[br][c + dc - dr] && map[r + dc][c - dr] {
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
