use std::fs;

const WAYPOINTS: &str ="roygbv";

fn main() {
    let instructions = fs::read_to_string("data/day_02.txt").expect("fail to read data/day_02.txt");
    let distance = distance(WAYPOINTS, &instructions);
    println!("distance: {distance}");
    let rearrange_instr_dist = rearrange_to_max_dist(WAYPOINTS, &instructions);
    println!("rearranged distance: {rearrange_instr_dist}");
}

fn distance(waypoints: &str, instructions: &str) -> usize {
    let waypoint: Vec<char> = waypoints.chars().collect();
    let mut position = 0;
    let mut total = 0;

    for instruction in instructions.chars() {
        loop {
            position += 1;
            total += 1;
            if waypoint[position % waypoints.len()] == instruction {
                break;
            }
        }
    }
    total
}

fn rearrange_to_max_dist(waypoints: &str, instructions: &str) -> usize {
    let waypoints_vec: Vec<char> = waypoints.chars().collect();
    let mut remaining_instructions: Vec<char> = instructions.chars().collect();
    let mut total = 0;

    while remaining_instructions.len() != 0 {
        let mut index_of_max_distance = 0;
        let mut max_distance = 0;
        let mut index = 0;
        for instruction in &remaining_instructions {
            let distance = dist_to_next_waypoint(&waypoints_vec, total % waypoints.len(), *instruction);
            if distance > max_distance {
                max_distance = distance;
                index_of_max_distance = index;
            }
            index += 1;
        }
        // Remove the instruction producing the max distance
        remaining_instructions.remove(index_of_max_distance);
        total += max_distance;

    }
    total
}

fn dist_to_next_waypoint(waypoints: &Vec<char>, current_postion: usize, instruction: char) -> usize {
    let mut position = current_postion;
    let mut total = 0;
        loop {
            position += 1;
            total += 1;
            if waypoints[position % 6] == instruction {
                break;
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
    fn instruction_2() {
        let instructions = "vbgyor";
        assert_eq!(distance(WAYPOINTS, instructions), 30);
    }

    #[test]
    fn instruction_3() {
        let instructions = "vvvvvv";
        assert_eq!(distance(WAYPOINTS, instructions), 35);
    }

    #[test]
    fn rearrange_1() {
        let instructions = "rybryb";
        assert_eq!(rearrange_to_max_dist(WAYPOINTS, instructions), 32);
    }

    #[test]
    fn rearrange_2() {
        let instructions = "vrvbvg";
        assert_eq!(rearrange_to_max_dist(WAYPOINTS, instructions), 33);
    }

    #[test]
    fn rearrange_3() {
        let instructions = "groovyyoyo";
        assert_eq!(rearrange_to_max_dist(WAYPOINTS, instructions), 55);
    }

    #[test]
    fn rearrange_4() {
        let instructions = "roygbvroygbvroygbv";
        assert_eq!(rearrange_to_max_dist(WAYPOINTS, instructions), 103);
    }

}
