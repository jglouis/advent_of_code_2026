use std::{collections::HashMap, fs};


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

    let mut solution = 1;

    println!("most commons");
    println!("------------");

    let mut sorted: Vec<(&u32, &u32)> = counts.iter().collect();
    sorted.sort_by(|a, b| b.1.cmp(a.1));
    for (id, count) in sorted.iter().take(3) {
        println!("{id}: {count}");
        solution *= *id; 
    }

    println!();

    println!("{solution}");

    println!("least commons");
    println!("-------------");

    let mut sorted: Vec<(&u32, &u32)> = counts.iter().collect();
    sorted.sort_by_key(|&(_, v)| *v);
    solution = 1;
    for (id, count) in sorted.iter().take(3) {
        println!("{id}: {count}");
        solution *= *id; 
    }
    
    println!("{solution}")

}
