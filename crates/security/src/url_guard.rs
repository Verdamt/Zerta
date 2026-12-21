use crate::error::SecurityError;
use url::Url;

/// Validates an external URL opened in a web browser (`http://` or `https://` only, no embedded credentials).
pub fn validate_external_url(raw: &str) -> Result<Url, SecurityError> {
    let parsed = Url::parse(raw).map_err(|_| SecurityError::UnsafeUrl {
        url: raw.to_owned(),
        reason: "malformed URL",
    })?;

    if !matches!(parsed.scheme(), "http" | "https") {
        return Err(SecurityError::UnsafeUrl {
            url: raw.to_owned(),
            reason: "only http:// and https:// schemes are permitted",
        });
    }

    if !parsed.username().is_empty() || parsed.password().is_some() {
        return Err(SecurityError::UnsafeUrl {
            url: raw.to_owned(),
            reason: "embedded credentials in URLs are not permitted",
        });
    }

    if parsed.host_str().is_none() {
        return Err(SecurityError::UnsafeUrl {
            url: raw.to_owned(),
            reason: "URL must include a host",
        });
    }

    Ok(parsed)
}

/// Validates an HTTPS-only URL (required for external IP lookups and update endpoints).
pub fn validate_https_only_url(raw: &str) -> Result<Url, SecurityError> {
    let parsed = validate_external_url(raw)?;
    if parsed.scheme() != "https" {
        return Err(SecurityError::UnsafeUrl {
            url: raw.to_owned(),
            reason: "only https:// endpoints are permitted",
        });
    }
    Ok(parsed)
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used)]
mod tests {
    use super::*;

    #[test]
    fn rejects_dangerous_schemes_and_credentials() {
        assert!(validate_external_url("javascript:alert(1)").is_err());
        assert!(validate_external_url("file:///etc/passwd").is_err());
        assert!(validate_external_url("https://user:pass@example.com").is_err());
        assert!(validate_https_only_url("http://example.com").is_err());
        assert!(validate_external_url("http://example.com").is_ok());
        assert!(validate_https_only_url("https://api.ipify.org?format=json").is_ok());
    }
}
