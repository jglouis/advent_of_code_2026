use std::fs;

fn main() {
    let input = fs::read_to_string("data/day_08.txt").expect("cannot open data file");
    let (seed, p_start, p_length) = parse(&input);
    println!("Seed: {seed}");
    println!("Password start: {p_start}");
    println!("Password length: {p_length}");
    let password = pass(seed, p_start, p_length);
    println!("{password}");
    let salt: usize = 100000000000000;
    let password_corrected = pass(seed, p_start + salt, p_length);
    println!("{password_corrected}");
}

/// Returns, in that order, the seed, the password start and password length.
fn parse(input: &str) -> (&str, usize, usize) {
    let mut line_iter =  input.lines();
    let seed = line_iter.next().unwrap().trim().trim_prefix("Seed: ").trim();
    let p_start = line_iter.next().unwrap().trim().trim_prefix("Password start: ").trim().parse().unwrap();
    let p_end = line_iter.next().unwrap().trim().trim_prefix("Password length: ").trim().parse().unwrap();
    (seed, p_start, p_end)
}

/// Returns the character at 0-based `pos`.
///
/// After the seed, the string is a series of chunks: chunk n (n = 1, 2, 3, ...)
/// has length n and is the reverse of the n characters starting at index n - 1.
/// So character `offset` of chunk n is a copy of index (n - 1) + (n - 1 - offset).
/// We keep jumping back to that source until we land inside the seed.
fn char_at(seed: &str, pos: usize) -> char {
    let l = seed.len();
    let mut p = pos;
    while p >= l { // Loop until p is within the seed.
        // Find which chunk (n value) holds the the current position p.
        // First chunk starts at l (seed length).
        let x = p - l;
        // Largest n with n(n-1)/2 <= x
        // Solution of the quadratic equation n² - n - 2x = 0
        #[allow(clippy::manual_div_ceil)]
        let n = (1 + (1 + 8 * x).isqrt()) / 2;
        let chunk_start = l + (n - 1) * n / 2;
        let offset = p - chunk_start;
        let copied_from = n - 1;
        let reversed = n - 1 - offset;
        p = copied_from + reversed;
    }
    seed.chars().nth(p).unwrap()
}

/// Note: `p_start` is 1-based in the puzzle input.
fn pass(seed: &str, p_start: usize, p_length: usize) -> String {
    (0..p_length)
        .map(|i| char_at(seed, p_start - 1 + i))
        .collect()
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
        let (seed, p_start, p_length) = parse(input);
        let password = pass(seed, p_start, p_length);
        assert_eq!(password, "dceacbed");
    }
}
