use std::fs;

fn main() {
    let input = fs::read_to_string("data/day_08.txt").expect("cannot open data file");
    let (seed, p_start, p_length) = parse(&input);
    println!("Seed: {seed}");
    println!("Password start: {p_start}");
    println!("Password length: {p_length}");
    let password = password(seed, p_start, p_length);
    println!("{password}");
}

/// Returns, in that order, the seed, the password start and password length.
fn parse(input: &str) -> (&str, u64, u64) {
    let mut line_iter =  input.lines();
    let seed = line_iter.next().unwrap().trim().trim_prefix("Seed: ").trim();
    let p_start: u64 = line_iter.next().unwrap().trim().trim_prefix("Password start: ").trim().parse().unwrap();
    let p_end: u64 = line_iter.next().unwrap().trim().trim_prefix("Password length: ").trim().parse().unwrap();
    (seed, p_start, p_end)
}

fn password(seed: &str, p_start: u64, p_length: u64) -> &str {
    ""
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn example() {
        let input = "\
            Seed: abcde
            Password start: 60
            Password length: 8
            ";
        let (seed, p_start, p_length) = parse(&input);
        let password = password(seed, p_start, p_length);
        assert_eq!(password, "dceacbed");
    }
}
