use std::{collections::HashSet, fs};

const MAX_PRESSES: usize = 3;
const MAX_DISPLAY_VALUE: u128 = 9999; // Max 4 digits

fn main() {
    let path = "data/day_05.txt";
    let input = fs::read_to_string(path).expect("Cannot find data file");
    let buttons = buttons(&input);
    println!("{}", reachable_sum(&buttons, MAX_PRESSES, u128::MAX));
    println!("{}", reachable_sum(&buttons, usize::MAX, MAX_DISPLAY_VALUE));
}

/// Extracts the labels between `[` and `]`, e.g. `"[9] [*9]"` -> `["9", "*9"]`.
fn buttons(input: &str) -> Vec<&str> {
    input
        .split('[')
        .skip(1)
        .filter_map(|s| s.split_once(']').map(|(inside, _)| inside))
        .collect()
}

/// Sums every distinct value reachable from 0 in at most `max_presses` presses.
///
/// A press whose result would exceed `max_value` does nothing, so the display
/// never shows anything above it.
fn reachable_sum(buttons: &[&str], max_presses: usize, max_value: u128) -> u128 {
    let mut reachable = HashSet::from([0]);
    // Values first reached at the previous depth: only these need expanding.
    let mut frontier = vec![0];
    for _ in 0..max_presses {
        // No new value last round: more presses cannot reach anything new.
        if frontier.is_empty() {
            break;
        }
        let mut next = Vec::new();
        for &value in &frontier {
            for button in buttons {
                let new_value = press(button, value);
                // An ignored press leaves `value`, which is already known.
                if new_value <= max_value && reachable.insert(new_value) {
                    next.push(new_value);
                }
            }
        }
        frontier = next;
    }
    reachable.iter().sum()
}

/// Returns the displayed value after pressing `button` while `value` is shown.
fn press(button: &str, value: u128) -> u128 {
    let digits = value.to_string();
    match button {
        "oct" => parse(&format!("{value:o}")),
        "bksp" => value / 10,
        _ => {
            if let Some(a) = button.strip_prefix('*') {
                value * parse(a)
            } else if let Some(a) = button.strip_prefix('/') {
                value / parse(a)
            } else if let Some((a, b)) = button.split_once("->") {
                parse(&digits.replace(a, b))
            } else {
                // Appending to "0" gives "0A", which parses to A: the special case is free.
                parse(&(digits + button))
            }
        }
    }
}

fn parse(digits: &str) -> u128 {
    digits
        .parse()
        .unwrap_or_else(|_| panic!("not a number: {digits:?}"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn example() {
        let buttons = buttons("[9] [*9] [/2] [1->9] [oct] [bksp]");
        assert_eq!(reachable_sum(&buttons, MAX_PRESSES, u128::MAX), 4268);
    }

    #[test]
    fn example_any_number_of_presses() {
        let buttons = buttons("[9] [*9] [/2] [1->9] [oct] [bksp]");
        assert_eq!(
            reachable_sum(&buttons, usize::MAX, MAX_DISPLAY_VALUE),
            35332647
        );
    }

    #[test]
    fn buttons_from_statement() {
        assert_eq!(press("3", 0), 3);
        assert_eq!(press("3", 3), 33);
        assert_eq!(press("*11", 0), 0);
        assert_eq!(press("*11", 123), 1353);
        assert_eq!(press("/7", 118), 16);
        assert_eq!(press("1->8", 101), 808);
        assert_eq!(press("0->8", 0), 8);
        assert_eq!(press("oct", 123), 173);
        assert_eq!(press("oct", 173), 255);
        assert_eq!(press("bksp", 26), 2);
        assert_eq!(press("bksp", 2), 0);
        assert_eq!(press("bksp", 0), 0);
    }
}
