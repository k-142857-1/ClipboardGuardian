use once_cell::sync::Lazy;
use regex::Regex;

static CARD_CANDIDATE: Lazy<Regex> =
    Lazy::new(|| Regex::new(r"(?x)\b(?:\d[ -]?){13,19}\b").expect("valid card regex"));

pub fn contains_luhn_card(text: &str) -> bool {
    CARD_CANDIDATE.find_iter(text).any(|candidate| luhn_valid_candidate(candidate.as_str()))
}

pub fn luhn_valid_candidate(candidate: &str) -> bool {
    let digits: Vec<u32> = candidate.chars().filter_map(|ch| ch.to_digit(10)).collect();
    if !(13..=19).contains(&digits.len()) {
        return false;
    }
    if digits.iter().all(|digit| *digit == digits[0]) {
        return false;
    }

    let sum: u32 = digits
        .iter()
        .rev()
        .enumerate()
        .map(|(index, digit)| {
            if index % 2 == 1 {
                let doubled = digit * 2;
                if doubled > 9 {
                    doubled - 9
                } else {
                    doubled
                }
            } else {
                *digit
            }
        })
        .sum();

    sum % 10 == 0
}
