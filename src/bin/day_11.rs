use std::error::Error;
use std::fs;

fn main() {
    let input = fs::read_to_string("data/day_11.txt").expect("Cannot load data file");
    let pi_coord = interpret(&input, 2026).unwrap();
    println!("{pi_coord}");
    let location_count = count_sources(&input, 2026).unwrap();
    println!("{location_count}");
}

enum Operation {
    /// acc = acc + N
    Add(i128),
    /// acc = N - acc
    SubtractFrom(i128),
}

enum Condition {
    /// if acc < N
    LessThan(i128),
    /// if acc > N
    GreaterThan(i128),
}

struct Instruction {
    operation: Operation,
    condition: Option<Condition>,
}

/// Inclusive range of accumulator values.
type Range = (i128, i128);

const EVERYTHING: Range = (i128::MIN, i128::MAX);

impl Operation {
    fn apply(&self, acc: i128) -> i128 {
        match *self {
            Operation::Add(n) => acc + n,
            Operation::SubtractFrom(n) => n - acc,
        }
    }

    /// Range of values that `apply` sends into the given range.
    fn unapply(&self, (low, high): Range) -> Range {
        match *self {
            Operation::Add(n) => (low - n, high - n),
            Operation::SubtractFrom(n) => (n - high, n - low),
        }
    }
}

impl Condition {
    fn assert(&self, acc: i128) -> bool {
        match *self {
            Condition::LessThan(n) => acc < n,
            Condition::GreaterThan(n) => acc > n,
        }
    }

    /// Range where the condition holds, and range where it does not.
    fn split(&self) -> (Range, Range) {
        match *self {
            Condition::LessThan(n) => ((i128::MIN, n - 1), (n, i128::MAX)),
            Condition::GreaterThan(n) => ((n + 1, i128::MAX), (i128::MIN, n)),
        }
    }
}

fn parse(input: &str) -> Result<Vec<Instruction>, Box<dyn Error>> {
    let mut instructions = Vec::new();
    for line in input.lines() {
        let line = line.trim();
        if line.is_empty() {
            continue;
        }
        // 1. Detect and parse the if condition.
        let mut instruction = line;
        let mut parsed_condition = None;
        if let Some((left, condition)) = line.split_once("if") {
            instruction = left.trim();
            let condition = condition.trim().trim_prefix("acc ");
            let (operator, right) = condition
                .split_once(" ")
                .ok_or_else(|| format!("invalid condition: {line}"))?;
            parsed_condition = Some(match operator {
                ">" => Condition::GreaterThan(right.parse()?),
                "<" => Condition::LessThan(right.parse()?),
                _ => return Err(format!("unknown operator '{operator}': {line}").into()),
            });
        }
        // 2. Parse the operation.
        let expression = instruction
            .strip_prefix("acc = ")
            .ok_or_else(|| format!("invalid instruction: {line}"))?;
        let operation = if let Some(operand) = expression.strip_prefix("acc + ") {
            Operation::Add(operand.parse()?)
        } else if let Some(operand) = expression.strip_suffix(" - acc") {
            Operation::SubtractFrom(operand.parse()?)
        } else {
            return Err(format!("invalid instruction: {line}").into());
        };
        instructions.push(Instruction {
            operation,
            condition: parsed_condition,
        });
    }
    Ok(instructions)
}

fn interpret(input: &str, start: i128) -> Result<i128, Box<dyn Error>> {
    let mut acc = start;
    for instruction in parse(input)? {
        if instruction.condition.is_none_or(|c| c.assert(acc)) {
            acc = instruction.operation.apply(acc);
        }
    }
    Ok(acc)
}

/// All the start values for which `interpret` returns `target`, as sorted disjoint ranges.
///
/// Runs the program backwards: before each instruction, the values leading to a wanted range are
/// those that pass the condition and are moved into it by the operation, plus those already in it
/// that fail the condition and are left untouched.
fn sources(input: &str, target: i128) -> Result<Vec<Range>, Box<dyn Error>> {
    let mut ranges = vec![(target, target)];
    for instruction in parse(input)?.iter().rev() {
        let (taken, skipped) = match &instruction.condition {
            Some(condition) => {
                let (taken, skipped) = condition.split();
                (taken, Some(skipped))
            }
            None => (EVERYTHING, None),
        };
        let mut new_ranges = Vec::new();
        for &range in &ranges {
            new_ranges.extend(intersect(instruction.operation.unapply(range), taken));
            if let Some(skipped) = skipped {
                new_ranges.extend(intersect(range, skipped));
            }
        }
        merge(&mut new_ranges);
        ranges = new_ranges;
    }
    Ok(ranges)
}

fn count_sources(input: &str, target: i128) -> Result<i128, Box<dyn Error>> {
    let ranges = sources(input, target)?;
    Ok(ranges.iter().map(|(low, high)| high - low + 1).sum())
}

fn intersect(a: Range, b: Range) -> Option<Range> {
    let (low, high) = (a.0.max(b.0), a.1.min(b.1));
    (low <= high).then_some((low, high))
}

/// Sorts the ranges and fuses the ones that overlap or touch, in place.
fn merge(ranges: &mut Vec<Range>) {
    ranges.sort_unstable();
    // `dedup_by` hands us each range along with the last one kept before it, and drops the range
    // when we return true: so we grow the kept one to cover it first.
    ranges.dedup_by(|range, kept| {
        let fuse = range.0 <= kept.1 + 1;
        if fuse {
            kept.1 = kept.1.max(range.1);
        }
        fuse
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn example1() {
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

    #[test]
    fn example2() {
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
        let starts = [
            412, 415, 416, 421, 422, 423, 424, 429, 430, 433, 438, 441, 442, 447, 448, 449, 450,
            455, 456, 459, 460, 463, 464, 469, 470, 471, 472, 477, 478, 481, 486, 489, 490, 495,
            496, 497, 498, 503, 504, 507,
        ];
        for start in starts {
            let output = interpret(input, start).unwrap();
            assert_eq!(output, 2026);
        }
        let found: Vec<i128> = sources(input, 2026)
            .unwrap()
            .into_iter()
            .flat_map(|(low, high)| low..=high)
            .collect();
        assert_eq!(found, starts);
        assert_eq!(count_sources(input, 2026).unwrap(), 40);
    }
}
