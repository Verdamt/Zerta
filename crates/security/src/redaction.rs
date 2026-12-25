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

/// Returns `true` if an environment variable, HTTP header, or config key name likely stores
/// sensitive secrets (normalizing `-` and `_` separators).
#[must_use]
pub fn is_sensitive_key(key: &str) -> bool {
    let normalized = key.to_ascii_uppercase().replace('-', "_");
    SENSITIVE_KEY_MARKERS
        .iter()
        .any(|marker| normalized.contains(marker))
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

const SENSITIVE_CLI_FLAGS: [&str; 6] = [
    "--password",
    "--passwd",
    "--token",
    "--api-key",
    "--apikey",
    "--secret",
];

fn is_jwt_token(tok: &str) -> bool {
    let trimmed = tok.trim_matches(['"', '\'', ',', ';', ')', '(']);
    if !trimmed.starts_with("eyJ") {
        return false;
    }
    let mut parts = trimmed.split('.');
    let Some(header) = parts.next() else {
        return false;
    };
    let Some(payload) = parts.next() else {
        return false;
    };
    let Some(sig) = parts.next() else {
        return false;
    };
    if parts.next().is_some() {
        return false;
    }
    let valid_b64url = |s: &str| {
        !s.is_empty()
            && s.bytes()
                .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'-' | b'_' | b'='))
    };
    header.len() >= 8
        && payload.len() >= 8
        && valid_b64url(header)
        && valid_b64url(payload)
        && valid_b64url(sig)
}

fn looks_like_secret_token(tok: &str) -> bool {
    if is_jwt_token(tok) {
        return true;
    }
    let trimmed = tok.trim_matches(['"', '\'', ',', ';', ')', '(']);
    SENSITIVE_TOKEN_PREFIXES
        .iter()
        .any(|prefix| trimmed.starts_with(prefix) && trimmed.len() > prefix.len() + 3)
}

fn redact_short_password_flag(tok: &str) -> Option<String> {
    // Matches mysql/7z-style attached short password flag `-p<secret>` (e.g. `-pMySecret123`)
    if let Some(rest) = tok.strip_prefix("-p") {
        if !rest.is_empty() && !rest.starts_with('-') {
            return Some(format!("-p{REDACTED_PLACEHOLDER}"));
        }
    }
    None
}

fn is_sensitive_cli_flag(tok: &str) -> bool {
    SENSITIVE_CLI_FLAGS
        .iter()
        .any(|flag| tok.eq_ignore_ascii_case(flag))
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
            if tok.eq_ignore_ascii_case("bearer") || tok.eq_ignore_ascii_case("basic") {
                // Keep auth scheme prefix (`Authorization: Bearer <secret>`) and redact the token next.
                out.push_str(tok);
                continue;
            }
            redact_next = false;
            out.push_str(REDACTED_PLACEHOLDER);
            continue;
        }

        if tok.eq_ignore_ascii_case("bearer")
            || tok.eq_ignore_ascii_case("basic")
            || is_sensitive_cli_flag(tok)
        {
            redact_next = true;
            out.push_str(tok);
            continue;
        }

        if let Some(redacted_flag) = redact_short_password_flag(tok) {
            out.push_str(&redacted_flag);
            continue;
        }

        if let Some(redacted_url) = redact_url_credentials(tok) {
            out.push_str(&redacted_url);
            continue;
        }

        // Check known secret token prefixes/JWTs BEFORE `key=value` splitting so a secret
        // containing `=` or `:` (e.g. base64 padding or concatenated tokens) is never treated
        // as an unredacted key name.
        if looks_like_secret_token(tok) {
            out.push_str(REDACTED_PLACEHOLDER);
            continue;
        }

        if let Some((k, v)) = tok.split_once('=') {
            if is_sensitive_key(k) {
                if v.is_empty() {
                    redact_next = true;
                    out.push_str(tok);
                } else {
                    out.push_str(k);
                    out.push('=');
                    out.push_str(REDACTED_PLACEHOLDER);
                }
                continue;
            }
        }

        if let Some((k, v)) = tok.split_once(':') {
            if is_sensitive_key(k) && !v.starts_with("//") {
                if v.is_empty() {
                    // Handles spaced JSON/YAML/HTTP header secrets: `"password": "secret"`,
                    // `api_key: supersecret`, `X-Api-Key: secret123`.
                    redact_next = true;
                    out.push_str(tok);
                } else {
                    out.push_str(k);
                    out.push(':');
                    out.push_str(REDACTED_PLACEHOLDER);
                }
                continue;
            }
        }

        // Catch known token prefixes glued directly after ANSI escapes or punctuation without spaces.
        if let Some(prefix_pos) = SENSITIVE_TOKEN_PREFIXES
            .iter()
            .filter_map(|p| {
                tok.find(p)
                    .filter(|&pos| tok.len().saturating_sub(pos) > p.len() + 3)
            })
            .min()
        {
            out.push_str(&tok[..prefix_pos]);
            out.push_str(REDACTED_PLACEHOLDER);
            continue;
        }

        out.push_str(tok);
    }

    out
}

/// Scrubs common inline secret patterns (`Bearer`/`Basic` tokens, JWTs, multi-line PEM private
/// keys, URL credentials, known token prefixes, CLI password/token flags, and sensitive
/// `key=value` / `key:value` pairs) while preserving original newlines and spacing.
///
/// Redaction is intentionally **best-effort** and should be treated as defense-in-depth rather
/// than a guarantee that arbitrary unstructured secrets cannot appear.
#[must_use]
pub fn redact_text(input: &str) -> String {
    let mut out = String::with_capacity(input.len());
    let mut in_pem_private_key = false;

    for (idx, line) in input.split('\n').enumerate() {
        if idx > 0 {
            out.push('\n');
        }
        let trimmed = line.trim();
        if trimmed.starts_with("-----BEGIN ") && trimmed.contains("PRIVATE KEY-----") {
            in_pem_private_key = true;
            out.push_str(REDACTED_PLACEHOLDER);
            continue;
        }
        if in_pem_private_key {
            if trimmed.starts_with("-----END ") && trimmed.contains("PRIVATE KEY-----") {
                in_pem_private_key = false;
            }
            out.push_str(REDACTED_PLACEHOLDER);
            continue;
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

    #[test]
    fn redacts_jwt_pem_private_keys_and_cli_password_flags() {
        let jwt = "eyJhbGciOiJIUzI1NiJ9.eyJzdWIiOiJhZG1pbiJ9.sig123456789";
        let pem = "-----BEGIN OPENSSH PRIVATE KEY-----\nb3BlbnNzaC1rZXktdjEAAAAABG5vbmU=\n-----END OPENSSH PRIVATE KEY-----";
        let input = format!(
            "mysql -u root -pTopSecret --password Hunter2 --token tok999 {jwt}\n{pem}\nafter ok"
        );
        let scrubbed = redact_text(&input);
        assert!(!scrubbed.contains("TopSecret"));
        assert!(!scrubbed.contains("Hunter2"));
        assert!(!scrubbed.contains("tok999"));
        assert!(!scrubbed.contains("eyJhbGciOiJIUzI1NiJ9"));
        assert!(!scrubbed.contains("b3BlbnNzaC1rZXktdjE"));
        assert!(scrubbed.contains(
            "mysql -u root -p[REDACTED] --password [REDACTED] --token [REDACTED] [REDACTED]"
        ));
        assert!(scrubbed.ends_with("\nafter ok"));

        // JSON/YAML/HTTP header key with whitespace after colon (`"password": "secret"`)
        let spaced = "{\"password\": \"JsonSecret123\", \"ok\": true}\nX-Api-Key: HeaderSecret456";
        let scrubbed_spaced = redact_text(spaced);
        assert!(!scrubbed_spaced.contains("JsonSecret123"));
        assert!(!scrubbed_spaced.contains("HeaderSecret456"));
        assert!(scrubbed_spaced.contains("\"password\": [REDACTED]"));
        assert!(scrubbed_spaced.contains("X-Api-Key: [REDACTED]"));
    }

    #[test]
    fn redacts_secret_tokens_with_equals_padding_or_glued_ansi_prefixes() {
        let with_eq = "sk-secretToken1234567890==\x1b]52;c;YQ==";
        let scrubbed_eq = redact_text(with_eq);
        assert_eq!(scrubbed_eq, REDACTED_PLACEHOLDER);

        let glued = "\x1b[31mghp_1234567890abcdef";
        let scrubbed_glued = redact_text(glued);
        assert!(!scrubbed_glued.contains("ghp_1234567890abcdef"));
        assert!(scrubbed_glued.contains(REDACTED_PLACEHOLDER));
    }
}
