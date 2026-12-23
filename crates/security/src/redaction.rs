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

const SENSITIVE_TOKEN_PREFIXES: [&str; 8] = [
    "ghp_",
    "github_pat_",
    "gho_",
    "ghu_",
    "ghs_",
    "sk-",
    "AKIA",
    "xoxb-",
];

fn looks_like_secret_token(tok: &str) -> bool {
    let trimmed = tok.trim_matches(['"', '\'', ',', ';', ')', '(']);
    SENSITIVE_TOKEN_PREFIXES
        .iter()
        .any(|prefix| trimmed.starts_with(prefix) && trimmed.len() > prefix.len() + 3)
}

fn redact_url_credentials(tok: &str) -> Option<String> {
    let scheme_end = tok.find("://")?;
    let after_scheme = &tok[scheme_end + 3..];
    let authority_end = after_scheme
        .find(['/', '?', '#'])
        .unwrap_or(after_scheme.len());
    let authority = &after_scheme[..authority_end];
    let at_pos = authority.rfind('@')?;
    let rest = &after_scheme[at_pos + 1..];
    Some(format!(
        "{}://{REDACTED_PLACEHOLDER}@{rest}",
        &tok[..scheme_end]
    ))
}

fn redact_single_line(line: &str) -> String {
    let mut out = String::with_capacity(line.len());
    let mut redact_next = false;
    let mut idx = 0;

    while idx < line.len() {
        let rest = &line[idx..];
        let ws_len = rest
            .char_indices()
            .find(|(_, c)| !c.is_whitespace())
            .map_or(rest.len(), |(pos, _)| pos);
        if ws_len > 0 {
            out.push_str(&rest[..ws_len]);
            idx += ws_len;
            continue;
        }

        let tok_len = rest
            .char_indices()
            .find(|(_, c)| c.is_whitespace())
            .map_or(rest.len(), |(pos, _)| pos);
        let tok = &rest[..tok_len];
        idx += tok_len;

        if redact_next {
            redact_next = false;
            out.push_str(REDACTED_PLACEHOLDER);
            continue;
        }

        if tok.eq_ignore_ascii_case("bearer") || tok.eq_ignore_ascii_case("basic") {
            redact_next = true;
            out.push_str(tok);
            continue;
        }

        if let Some(redacted_url) = redact_url_credentials(tok) {
            out.push_str(&redacted_url);
            continue;
        }

        if let Some((k, _v)) = tok.split_once('=') {
            if is_sensitive_key(k) {
                out.push_str(k);
                out.push('=');
                out.push_str(REDACTED_PLACEHOLDER);
                continue;
            }
        }

        if let Some((k, v)) = tok.split_once(':') {
            if !v.is_empty() && is_sensitive_key(k) && !v.starts_with("//") {
                out.push_str(k);
                out.push(':');
                out.push_str(REDACTED_PLACEHOLDER);
                continue;
            }
        }

        if looks_like_secret_token(tok) {
            out.push_str(REDACTED_PLACEHOLDER);
            continue;
        }

        out.push_str(tok);
    }

    out
}

/// Scrubs common inline secret patterns (`Bearer`/`Basic` tokens, URL credentials,
/// known token prefixes, and sensitive `key=value` / `key:value` pairs) while preserving
/// original newlines and spacing.
#[must_use]
pub fn redact_text(input: &str) -> String {
    let mut out = String::with_capacity(input.len());
    for (idx, line) in input.split('\n').enumerate() {
        if idx > 0 {
            out.push('\n');
        }
        out.push_str(&redact_single_line(line));
    }
    out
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

    #[test]
    fn preserves_newlines_and_redacts_basic_url_creds_and_token_prefixes() {
        let raw = "line1: https://alice:s3cr3t@example.com/api\nAuthorization: Basic dXNlcjpwYXNz\ntoken ghp_1234567890abcdef and sk-live123456 ok";
        let redacted = redact_text(raw);
        assert_eq!(
            redacted,
            "line1: https://[REDACTED]@example.com/api\nAuthorization: Basic [REDACTED]\ntoken [REDACTED] and [REDACTED] ok"
        );
        assert!(!redacted.contains("s3cr3t"));
        assert!(!redacted.contains("dXNlcjpwYXNz"));
        assert!(!redacted.contains("ghp_1234567890abcdef"));
        assert!(!redacted.contains("sk-live123456"));
    }
}
