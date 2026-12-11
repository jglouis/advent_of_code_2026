use std::error::Error;
use std::fs;

fn main() {
    let input = fs::read_to_string("data/day_11.txt").expect("Cannot load data file");
    let pi_coord = interpret(&input, 2026).unwrap();
    println!("{pi_coord}");
}

fn interpret(input: &str, start: i128) -> Result<i128, Box<dyn Error>> {
    let mut acc = start;
    for line in input.lines() {
        let line = line.trim();
        if line.is_empty() {
            continue;
        }
        // 1. Detect and test for if condition.
        let mut instruction = line;
        if let Some((left, condition)) = line.split_once("if") {
            instruction = left.trim();
            let condition = condition.trim().trim_prefix("acc ");
            let (operator, right) = condition
                .split_once(" ")
                .ok_or_else(|| format!("invalid condition: {line}"))?;
            match operator {
                ">" => {
                    if acc <= right.parse()? {
                        continue;
                    }
                }
                "<" => {
                    if acc >= right.parse()? {
                        continue;
                    }
                }
                _ => return Err(format!("unknown operator '{operator}': {line}").into()),
            }
        }
        // 2. Parse instruction and compute.
        let expression = instruction
            .strip_prefix("acc = ")
            .ok_or_else(|| format!("invalid instruction: {line}"))?;
        acc = if let Some(operand) = expression.strip_prefix("acc + ") {
            // acc = acc + N
            acc + operand.parse::<i128>()?
        } else if let Some(operand) = expression.strip_suffix(" - acc") {
            // acc = N - acc
            operand.parse::<i128>()? - acc
        } else {
            return Err(format!("invalid instruction: {line}").into());
        };
    }
    Ok(acc)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn example() {
        let input = "\
            acc = acc + 48 if acc < 460
            acc = 1538 - acc
            acc = 2109 - acc if acc > 1055
            acc = acc + 513
            acc = acc + -8 if acc > 1554
            acc = 3937 - acc
            acc = 4773 - acc if acc > 2385
            acc = acc + 1 if acc > 2380
            acc = 4765 - acc if acc < 2382
            acc = acc + -1 if acc < 2384
            acc = 4769 - acc if acc < 2385
            acc = acc + -359
        ";
        let pi_coord = interpret(input, 2026).unwrap();
        assert_eq!(pi_coord, 3545);
    }
}
