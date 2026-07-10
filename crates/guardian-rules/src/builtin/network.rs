use once_cell::sync::Lazy;
use regex::Regex;

static EMAIL: Lazy<Regex> = Lazy::new(|| {
    Regex::new(r"(?i)\b[A-Z0-9._%+-]+@[A-Z0-9.-]+\.[A-Z]{2,}\b").expect("valid email regex")
});

static IPV4_CANDIDATE: Lazy<Regex> =
    Lazy::new(|| Regex::new(r"\b(?:\d{1,3}\.){3}\d{1,3}\b").expect("valid ipv4 regex"));

pub fn contains_email(text: &str) -> bool {
    EMAIL.is_match(text)
}

pub fn contains_ipv4(text: &str) -> bool {
    IPV4_CANDIDATE.find_iter(text).any(|candidate| {
        candidate
            .as_str()
            .split('.')
            .all(|part| part.parse::<u8>().is_ok())
    })
}
