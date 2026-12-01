use std::{cmp::Reverse, collections::HashMap, fs};

fn product_of_top_3(counts: &[(u32, u32)]) -> u64 {
    counts.iter().take(3).map(|&(id, _)| id as u64).product()
}

fn main() {
    println!("day 01");
    println!("------");

    let content = fs::read_to_string("data/day_01.txt").expect("fail to read data/day_01.txt");
    let mut counts: HashMap<u32, u32> = HashMap::new();

    for line in content.lines() {
        if let Ok(id) = line.trim().parse() {
            *counts.entry(id).or_insert(0) += 1;
        }
    }

    println!("most commons");
    println!("------------");

    // Count descending.
    let mut sorted: Vec<(u32, u32)> = counts.into_iter().collect();
    sorted.sort_unstable_by_key(|&(id, count)| (Reverse(count), id));

    println!();

    let solution = product_of_top_3(&sorted);
    println!("{solution}");

    println!("least commons");
    println!("-------------");

    sorted.reverse(); // Count ascending.
    
    let solution = product_of_top_3(&sorted);
    println!("{solution}")

}
