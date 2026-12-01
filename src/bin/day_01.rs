use std::{cmp::Reverse, collections::HashMap, fs};

/// Counts each id, sorted by count descending (ties broken by id).
fn sorted_counts(input: &str) -> Vec<(u32, u32)> {
    let mut counts: HashMap<u32, u32> = HashMap::new();
    for line in input.lines() {
        if let Ok(id) = line.trim().parse() {
            *counts.entry(id).or_insert(0) += 1;
        }
    }
    let mut sorted: Vec<(u32, u32)> = counts.into_iter().collect();
    sorted.sort_unstable_by_key(|&(id, count)| (Reverse(count), id));
    sorted
}

fn product_of_ids<'a>(counts: impl Iterator<Item = &'a (u32, u32)>) -> u64 {
    counts.take(3).map(|&(id, _)| id as u64).product()
}

fn part1(input: &str) -> u64 {
    product_of_ids(sorted_counts(input).iter())
}

fn part2(input: &str) -> u64 {
    product_of_ids(sorted_counts(input).iter().rev())
}

fn main() {
    let input = fs::read_to_string("data/day_01.txt").expect("fail to read data/day_01.txt");

    println!("part 1: {}", part1(&input));
    println!("part 2: {}", part2(&input));
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str ="\
        57
        57
        55
        57
        76
        78
        57
        45
        43
        78
        43
        76
        43
        78
        57
        45
        57
        76
        43
        43
        76
        ";

    #[test]
    fn part1_example() {
        assert_eq!(part1(EXAMPLE), 186276);
    }

    #[test]
    fn part2_example() {
        assert_eq!(part2(EXAMPLE), 193050);
    }

}
