use std::fs;

const WAYPOINTS: &str ="roygbv";

fn main() {
    let instructions = fs::read_to_string("data/day_02.txt").expect("fail to read data/day_02.txt");
    let distance = distance(WAYPOINTS, &instructions);
    println!("distance: {distance}");
}

fn distance(waypoints: &str, instructions: &str) -> usize {
    let waypoint: Vec<char> = waypoints.chars().collect();
    let mut position = 0;
    let mut total = 0;

    for instruction in instructions.chars() {
        loop {
            position += 1;
            total += 1;
            if waypoint[position % 6] == instruction {
                break;
            }
        }
    }
    total
}

#[cfg(test)]
mod tests {
    use super::*;


    #[test]
    fn instruction_1() {
        let instructions = "roygbv";
        assert_eq!(distance(WAYPOINTS, instructions), 11);
    }

    #[test]
    fn instrcution_2() {
        let instructions = "vbgyor";
        assert_eq!(distance(WAYPOINTS, instructions), 30);
    }

    #[test]
    fn instruction_3() {
        let instructions = "vvvvvv";
        assert_eq!(distance(WAYPOINTS, instructions), 35);
    }

}
