use unicode_normalization::UnicodeNormalization;

pub fn normalize_text(input: &str) -> String {
    input.nfkc().collect::<String>().split_whitespace().collect::<Vec<_>>().join(" ")
}

pub fn safe_preview(input: &str) -> String {
    let normalized = normalize_text(input);
    let chars: Vec<char> = normalized.chars().collect();
    match chars.len() {
        0 => String::new(),
        1..=4 => format!("{} chars redacted", chars.len()),
        len => {
            let start: String = chars.iter().take(2).collect();
            let end: String = chars.iter().skip(len.saturating_sub(2)).collect();
            format!("{start}…{end} ({len} chars redacted)")
        }
    }
}
