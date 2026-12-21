/// Placeholder string substituted for redacted sensitive values in logs.
pub const REDACTED_PLACEHOLDER: &str = "[REDACTED]";

const SENSITIVE_KEY_MARKERS: [&str; 10] = [
    "TOKEN",
    "SECRET",
    "PASSWORD",
    "PASSWD",
    "API_KEY",
    "APIKEY",
    "PRIVATE_KEY",
    "AUTH",
    "CREDENTIAL",
    "COOKIE",
];

/// Returns `true` if an environment variable or config key name likely stores sensitive secrets.
#[must_use]
pub fn is_sensitive_key(key: &str) -> bool {
    let upper = key.to_ascii_uppercase();
    SENSITIVE_KEY_MARKERS
        .iter()
        .any(|marker| upper.contains(marker))
}

/// Returns a safely formatted `"KEY=value"` string with sensitive values masked.
#[must_use]
pub fn redact_env_entry(key: &str, value: &str) -> String {
    if is_sensitive_key(key) {
        format!("{key}={REDACTED_PLACEHOLDER}")
    } else {
        format!("{key}={value}")
    }
}

/// Scrubs common inline secret patterns (`Bearer <tok>` and sensitive `key=value` pairs) from log lines.
#[must_use]
pub fn redact_text(input: &str) -> String {
    let tokens: Vec<String> = input
        .split_whitespace()
        .scan(false, |redact_next, tok| {
            if *redact_next {
                *redact_next = false;
                return Some(REDACTED_PLACEHOLDER.to_owned());
            }
            if tok.eq_ignore_ascii_case("bearer") {
                *redact_next = true;
                return Some(tok.to_owned());
            }
            if let Some((k, _v)) = tok.split_once('=') {
                if is_sensitive_key(k) {
                    return Some(format!("{k}={REDACTED_PLACEHOLDER}"));
                }
            }
            Some(tok.to_owned())
        })
        .collect();
    tokens.join(" ")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn redacts_sensitive_env_keys_and_bearer_tokens() {
        assert_eq!(
            redact_env_entry("GITHUB_TOKEN", "ghp_123456"),
            "GITHUB_TOKEN=[REDACTED]"
        );
        assert_eq!(
            redact_env_entry("TERM", "xterm-256color"),
            "TERM=xterm-256color"
        );
        assert_eq!(
            redact_text("Authorization: Bearer supersecretvalue API_KEY=abcd1234 ok"),
            "Authorization: Bearer [REDACTED] API_KEY=[REDACTED] ok"
        );
    }
}
