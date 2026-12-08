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
fn parse(input: &str) -> (&str, usize, usize) {
    let mut line_iter =  input.lines();
    let seed = line_iter.next().unwrap().trim().trim_prefix("Seed: ").trim();
    let p_start = line_iter.next().unwrap().trim().trim_prefix("Password start: ").trim().parse().unwrap();
    let p_end = line_iter.next().unwrap().trim().trim_prefix("Password length: ").trim().parse().unwrap();
    (seed, p_start, p_end)
}

fn password(seed: &str, p_start: usize, p_length: usize) -> String {
    let mut exp_seed: Vec<u8> = seed.to_string().into_bytes();
    let stop = p_start + p_length;
    let mut n = 1;
    while exp_seed.len() < stop {
        let mut append_to_seed = exp_seed[n-1..2 * n - 1].to_vec();
        append_to_seed.reverse();
        exp_seed.append(&mut append_to_seed);
        n += 1;
    }
    String::from(std::str::from_utf8(&exp_seed[p_start - 1..stop - 1]).unwrap())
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
