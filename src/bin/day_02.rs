use std::fs;

const WAYPOINTS: &[u8] = b"roygbv";
const WAYPOINTS_LEN: usize = WAYPOINTS.len();

fn main() {
    let input = fs::read_to_string("data/day_02.txt")
        .expect("fail to read data/day_02.txt");
    let instructions = input.trim();
    println!("distance: {}", distance(instructions));
    println!("rearranged distance: {}", max_distance(instructions));
}

fn index_of(c: u8) -> usize {
    WAYPOINTS
        .iter()
        .position(|&w| w == c)
        .unwrap_or_else(|| panic!("unknown instruction {:?}", c as char))
}

/// Steps moving forward from `from` to `to`; a full lap if they are equal.
fn steps(from: usize, to: usize) -> usize {
    (to + WAYPOINTS_LEN - from - 1) % WAYPOINTS_LEN + 1
}

fn distance(instructions: &str) -> usize {
    let mut pos = 0;
    let mut total = 0;
    for next in instructions.bytes().map(index_of) {
        total += steps(pos, next);
        pos = next;
    }
    total
}

/// Total = final index + N * (number of wrap-arounds). The best order is all
/// 'r's first, then the rest in descending order: every step but one wraps,
/// and we end on the lowest non-'r' waypoint.
fn max_distance(instructions: &str) -> usize {
    let n = instructions.len();
    match instructions.bytes().map(index_of).filter(|&i| i != 0).min() {
        Some(lowest) => WAYPOINTS_LEN * (n - 1) + lowest,
        None => WAYPOINTS_LEN * n, // empty or all 'r'
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn instruction_1() {
        assert_eq!(distance("roygbv"), 11);
    }

    #[test]
    fn instruction_2() {
        assert_eq!(distance("vbgyor"), 30);
    }

    #[test]
    fn instruction_3() {
        assert_eq!(distance("vvvvvv"), 35);
    }

    #[test]
    fn rearrange_1() {
        assert_eq!(max_distance("rybryb"), 32);
    }

    #[test]
    fn rearrange_2() {
        assert_eq!(max_distance("vrvbvg"), 33);
    }

    #[test]
    fn rearrange_3() {
        assert_eq!(max_distance("groovyyoyo"), 55);
    }

    #[test]
    fn rearrange_4() {
        assert_eq!(max_distance("roygbvroygbvroygbv"), 103);
    }
}
