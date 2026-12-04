use std::fs;

fn main() {
    let path = "data/day_04.txt";
    let input = fs::read_to_string(path).expect("Cannot find data file");
    let total = total_instr(&input);
    println!("{total}");
    let total_one_barcode = one_barcode_instr(&input);
    println!("{total_one_barcode}");
}

/// Returns the shortest instruction length when all the lines form one big barcode.
fn one_barcode_instr(input: &str) -> usize {
    let barcode: String = input.lines().map(str::trim).collect();
    min_instr(&barcode)
}

fn total_instr(input: &str) -> usize {
    input
        .lines()
        .map(str::trim)
        .filter(|barcode| !barcode.is_empty())
        .map(min_instr)
        .sum()
}

/// Returns the length of the shortest instruction that, repeated, can produce the barcode.
fn min_instr(barcode: &str) -> usize {
    let barcode = barcode.as_bytes();
    (1..=barcode.len())
        .find(|&len| fits_instr_len(len, barcode))
        .unwrap_or(0)
}

/// Returns `true` if some instruction of length `len` can produce the barcode.
///
/// Position `i` of the barcode is painted by instruction slot `i % len`, so the
/// length fits when all the known colors sharing a slot agree. The '?' never
/// constrain anything, so there is no need to guess what they hide.
fn fits_instr_len(len: usize, barcode: &[u8]) -> bool {
    (0..len).all(|slot| {
        let mut known = barcode[slot..]
            .iter()
            .step_by(len)
            .filter(|&&color| color != b'?');
        match known.next() {
            Some(first) => known.all(|color| color == first),
            None => true,
        }
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn total_instr_example() {
        let input = "\
            rgbrgbrgbr
            ?rv
            o??v???y
            ??bg?v??
            ??b?????
            ???
            ";
        let total = total_instr(&input);
        assert_eq!(total, 16);
    }

    #[test]
    fn one_barcode_instr_ignores_line_breaks() {
        assert_eq!(one_barcode_instr("rgbr\ngbrg\nbr\n"), 3);
        assert_eq!(one_barcode_instr("r?\n?g\n"), 2);
    }
}
