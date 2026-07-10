use once_cell::sync::Lazy;
use regex::Regex;

static JWT: Lazy<Regex> = Lazy::new(|| {
    Regex::new(r"(?x)\b[A-Za-z0-9_-]{10,}\.[A-Za-z0-9_-]{10,}\.[A-Za-z0-9_-]{8,}\b")
        .expect("valid jwt regex")
});

static DATABASE_URL: Lazy<Regex> = Lazy::new(|| {
    Regex::new(r"(?i)\b(postgres|postgresql|mysql|mariadb|mongodb|redis)://[^\s]+")
        .expect("valid database url regex")
});

static API_KEY_PREFIX: Lazy<Regex> = Lazy::new(|| {
    Regex::new(r"(?x)\b(sk_(test|live)_[A-Za-z0-9]{8,}|ghp_[A-Za-z0-9_]{12,}|xox[baprs]-[A-Za-z0-9-]{10,}|AKIA[0-9A-Z]{12,})\b")
        .expect("valid api key prefix regex")
});

pub fn contains_jwt(text: &str) -> bool {
    JWT.is_match(text)
}

pub fn contains_pem_private_key(text: &str) -> bool {
    text.contains("-----BEGIN ") && text.contains("PRIVATE KEY-----")
}

pub fn contains_api_key_prefix(text: &str) -> bool {
    API_KEY_PREFIX.is_match(text)
}

pub fn contains_database_url(text: &str) -> bool {
    DATABASE_URL.is_match(text)
}
