use std::fs;

fn main() {
    let input = fs::read_to_string("data/day_07.txt").unwrap();
    let instructions = parse(&input);
    for instr in instructions.iter() {
        println!("{instr:?}");
    }
    let coord = shovel_coord(&instructions);
    println!("{coord:?}");
}

type Coord = (i32, i32);
type LocationName = String;

#[derive(Debug)]
enum Instruction {
    At(LocationName, Coord),
    From(LocationName, Coord, LocationName),
    Between(LocationName, LocationName, LocationName),
}

fn parse(input: &str) -> Vec<Instruction> {
    let mut instructions = Vec::new();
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
                    instructions.push(Instruction::At(left, coord));
                }
            }
            // From
            else if let Some((from_left, from_right)) = right.split_once("from") {
                if let Some((from_x_str, from_y_str)) = from_left.trim().split_once(',') {
                    let from_x:i32 = from_x_str.trim().parse().unwrap();
                    let from_y:i32 = from_y_str.trim().parse().unwrap();
                    let from_coord: Coord = (from_x, from_y);
                    let from_right = from_right.trim().to_string(); 
                    instructions.push(Instruction::From(left, from_coord, from_right));
                }
            }
            // Between
            else if let Some(between) = right.strip_prefix("between") {
                if let Some((between_left, between_right)) = between.trim().split_once("and") {
                    let between_left = between_left.trim().to_string();
                    let between_right = between_right.trim().to_string();
                    instructions.push(Instruction::Between(left, between_left, between_right));
                }
            }
        }
    }
    instructions
}

fn shovel_coord(instructions: &[Instruction]) -> (i32, i32) {
    (0, 0)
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
        let coord = shovel_coord(&instructions);
        assert_eq!(coord, (10185,13797));
    }
}
