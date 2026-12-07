use std::{collections::HashMap, fs};

fn main() {
    let input = fs::read_to_string("data/day_07.txt").unwrap();
    let instructions = parse(&input);
    let coord = find(instructions.clone(), "SHOVEL");
    println!("SHOVEL: {coord:?}");
    let coord = find(instructions, "X");
    println!("X: {coord:?}");
}

type Coord = (i32, i32);
type LocationName = String;
// At, From, Between -> to avoid sorting htem
type Instructions = (Vec<At>, Vec<From>, Vec<Between>);

type At = (LocationName, Coord);
type From = (LocationName, Coord, LocationName);
type Between = (LocationName, LocationName, LocationName); // Means exactly halfway!

fn add(a: &Coord, b: &Coord) -> Coord {
    let new_coord_x = a.0 + b.0;
    let new_coord_y = a.1 + b.1;
    (new_coord_x, new_coord_y)
}

fn between(a: &Coord, b: &Coord) -> Coord {
    let (x, y) = add(a, b);
    (x/2, y/2)
}

fn parse(input: &str) -> Instructions {
    let mut instructions_at = Vec::new();
    let mut instructions_from = Vec::new();
    let mut instructions_between = Vec::new();
    for line in input.lines() {
        if let Some((left, right)) = line.split_once("is") {
            let left = left.trim().to_string();
            let right = right.trim();
            // At
            if let Some(at) = right.strip_prefix("at") {
                if let Some((x_str, y_str)) = at.trim().split_once(',') {
                    let x:i32 = x_str.trim().parse().unwrap();
                    let y:i32 = y_str.trim().parse().unwrap();
                    let coord: Coord = (x, y);
                    instructions_at.push((left, coord));
                }
            }
            // From
            else if let Some((from_left, from_right)) = right.split_once("from") {
                if let Some((from_x_str, from_y_str)) = from_left.trim().split_once(',') {
                    let from_x:i32 = from_x_str.trim().parse().unwrap();
                    let from_y:i32 = from_y_str.trim().parse().unwrap();
                    let from_coord: Coord = (from_x, from_y);
                    let from_right = from_right.trim().to_string(); 
                    instructions_from.push((left, from_coord, from_right));
                }
            }
            // Between
            else if let Some(between) = right.strip_prefix("between") {
                if let Some((between_left, between_right)) = between.trim().split_once("and") {
                    let between_left = between_left.trim().to_string();
                    let between_right = between_right.trim().to_string();
                    instructions_between.push((left, between_left, between_right));
                }
            }
        }
    }
    (instructions_at, instructions_from, instructions_between)
}

fn find(mut instructions: Instructions, target: &str) -> (i32, i32) {
    let mut coord_by_location: HashMap<String, Coord> = HashMap::new();
    for at in instructions.0 {
        coord_by_location.insert(at.0, at.1);
    }

    loop {
        if coord_by_location.contains_key(target) {
            break;
        }

        let mut progress_made = false;

        // From instructions
        let mut i = 0;
        while i < instructions.1.len() {
            let instr = instructions.1[i].clone();
            if let Some(from_coord) = coord_by_location.get(&instr.2) {
                let new_coord = add(&instr.1, &from_coord);
                coord_by_location.insert(instr.0, new_coord);
                instructions.1.remove(i);
                progress_made = true;
            } else {
                i += 1;
            }
        }

        // Between instructions
        i = 0;
        while i < instructions.2.len() {
            let instr = instructions.2[i].clone();
            if let (Some(c1), Some(c2)) = (
                coord_by_location.get(&instr.1),
                coord_by_location.get(&instr.2),
            ) {
                let new_coord = between(&c1, &c2);
                coord_by_location.insert(instr.0, new_coord);
                instructions.2.remove(i);
                progress_made = true;
            } else {
                i += 1;
            }
        }

        if !progress_made {
eprintln!("Cannot resolve '{}'. Remaining unresolved instructions:", target);
    
    for (i, instr) in instructions.1.iter().enumerate() {
        eprintln!("  From: {} is {:?} from {} (needs {})", 
            instr.0, instr.1, instr.2, instr.2);
    }
    for (i, instr) in instructions.2.iter().enumerate() {
        eprintln!("  Between: {} is between {} and {} (needs {} and {})", 
            instr.0, instr.1, instr.2, instr.1, instr.2);
    }
            panic!("Cannot resolve {}: circular or missing dependency", target);
        }
    }

    *coord_by_location.get(target).unwrap()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn example() {
        let input = "\
            A is at 10606,13707
            B is +17,-161 from A
            C is -91,+60 from D
            E is at 10379,13888
            G is +0,-0 from H
            SHOVEL is between F and C
            F is at 9960,13817
            D is between E and B
            ";
        let instructions = parse(&input);
        let coord = find(instructions, "SHOVEL");
        assert_eq!(coord, (10185,13797));
    }
}
