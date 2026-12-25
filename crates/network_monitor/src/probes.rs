//! Strictly opt-in async network probes (TCP latency ping and HTTPS external IPv4 lookup),
//! always gated by [`zerta_security::PrivacyPolicy`].

use rustls::RootCertStore;
use rustls_pki_types::ServerName;
use std::cmp::Ordering;
use std::net::IpAddr;
use std::sync::{Arc, OnceLock};
use std::time::{Duration, Instant};
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::TcpStream;
use tokio_rustls::TlsConnector;
use url::{Host, Url};
use zerta_core::VERSION;
use zerta_security::{redact_text, validate_https_only_url, PrivacyPolicy};

/// Maximum response payload read during an opt-in external IP lookup (16 KiB safety cap,
/// accommodating large CDN/CSP response headers before the IP payload).
const MAX_EXT_IP_RESPONSE_BYTES: usize = 16_384;

/// Process-wide cached `rustls::ClientConfig` built once from OS root certificates on a blocking
/// thread (avoids re-reading & re-parsing `/etc/ssl/certs` synchronously every 20 seconds, and
/// never caches transient initialization failures).
static CACHED_TLS_CONFIG: OnceLock<Arc<rustls::ClientConfig>> = OnceLock::new();

async fn cached_tls_connector() -> Result<TlsConnector, String> {
    if let Some(cached) = CACHED_TLS_CONFIG.get() {
        return Ok(TlsConnector::from(Arc::clone(cached)));
    }
    let built = tokio::task::spawn_blocking(|| {
        if let Some(cached) = CACHED_TLS_CONFIG.get() {
            return Ok(Arc::clone(cached));
        }
        let mut roots = RootCertStore::empty();
        let native = rustls_native_certs::load_native_certs();
        for cert in native.certs {
            let _ = roots.add(cert);
        }
        if roots.is_empty() {
            return Err("no OS root TLS certificates available".to_owned());
        }
        #[allow(deprecated)]
        let provider = Arc::new(rustls::crypto::ring::default_provider());
        let tls_cfg = rustls::ClientConfig::builder_with_provider(provider)
            .with_safe_default_protocol_versions()
            .map_err(|err| format!("TLS configuration error: {err}"))?
            .with_root_certificates(roots)
            .with_no_client_auth();
        let arc = Arc::new(tls_cfg);
        let _ = CACHED_TLS_CONFIG.set(Arc::clone(&arc));
        Ok(arc)
    })
    .await
    .map_err(|err| format!("TLS root certificate initialization task failed: {err}"))??;
    Ok(TlsConnector::from(built))
}

/// Formats an RFC 9110 `Host` header value from a parsed HTTPS [`Url`], properly bracketing
/// IPv6 addresses and appending explicit non-443 ports.
#[must_use]
pub fn format_http_host_header(parsed: &Url) -> Option<String> {
    let host_part = match parsed.host()? {
        Host::Domain(d) => d.to_owned(),
        Host::Ipv4(v4) => v4.to_string(),
        Host::Ipv6(v6) => format!("[{v6}]"),
    };
    match parsed.port() {
        Some(port) if port != 443 => Some(format!("{host_part}:{port}")),
        _ => Some(host_part),
    }
}

/// Maximum response header bytes read during a `HEAD` release redirect check (16 KiB —
/// GitHub `HEAD` responses include large `content-security-policy` headers > 4 KiB).
const MAX_UPDATE_HEAD_BYTES: usize = 16_384;

/// Maximum response payload read during an opt-in GitHub release JSON check (64 KiB safety cap).
const MAX_UPDATE_RESPONSE_BYTES: usize = 65_536;

/// Official GitHub Releases redirect endpoint for rate-limit-free opt-in ZERTA update checks
/// (`HEAD` returns `302 Location: https://github.com/Verdamt/Zerta/releases/tag/vX.Y.Z` without
/// consuming the 60 req/hr unauthenticated GitHub REST API quota).
pub const DEFAULT_RELEASES_LATEST_URL: &str = "https://github.com/Verdamt/Zerta/releases/latest";

/// Legacy GitHub Releases REST API endpoint retained for JSON manifest parsers/tests.
pub const DEFAULT_RELEASES_API_URL: &str =
    "https://api.github.com/repos/Verdamt/Zerta/releases/latest";

/// Official fallback URL for the ZERTA releases page.
const DEFAULT_RELEASES_HTML_URL: &str = "https://github.com/Verdamt/Zerta/releases";

/// Parsed metadata from an opt-in GitHub Releases API response.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ReleaseInfo {
    pub tag_name: String,
    pub html_url: String,
}

/// Result of an opt-in HTTPS release update check (`CFG-06`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum UpdateCheckOutcome {
    /// Local version is equal to or newer than the latest published release.
    UpToDate { current: String, latest: String },
    /// A newer release tag is available on GitHub Releases.
    UpdateAvailable {
        current: String,
        latest: String,
        release_url: String,
    },
    /// Blocked by ZERTA's offline-first privacy policy (`allow_update_check = false`).
    DisabledByPolicy(String),
    /// Network, TLS, HTTP status, or response parsing error.
    Failed(String),
}

/// Performs an opt-in async TCP connect latency probe (`ping_host:ping_port`, 1.9s timeout).
///
/// Returns `None` immediately with **zero network activity** when `policy.allow_ping_probe`
/// is `false` (the default offline-first setting).
pub async fn probe_tcp_ping(policy: &PrivacyPolicy) -> Option<f32> {
    if policy.check_ping_allowed().is_err() {
        return None;
    }

    let addr = format!("{}:{}", policy.ping_addr.trim(), policy.ping_port);
    let started = Instant::now();
    match tokio::time::timeout(Duration::from_millis(1900), TcpStream::connect(&addr)).await {
        Ok(Ok(_stream)) => Some((started.elapsed().as_secs_f64() * 1000.0) as f32),
        Ok(Err(_)) | Err(_) => None,
    }
}

/// Performs an opt-in HTTPS GET lookup of the user's public IPv4 address.
///
/// Returns `None` immediately with **zero network activity** when `policy.allow_external_ip_lookup`
/// is `false` (the default offline-first setting). Uses TLS 1.2/1.3 via cached `rustls` (`ring` + OS roots).
pub async fn fetch_external_ip(policy: &PrivacyPolicy) -> Option<IpAddr> {
    if policy.check_external_ip_allowed().is_err() {
        return None;
    }

    let parsed: Url = validate_https_only_url(&policy.external_ip_endpoint).ok()?;
    let raw = https_request_bounded(
        "GET",
        &parsed,
        "application/json, text/plain",
        MAX_EXT_IP_RESPONSE_BYTES,
        Duration::from_secs(4),
    )
    .await
    .ok()?;
    parse_external_ip_http_response(&raw)
}

/// Parses an HTTP/1.1 response containing either `{"ip":"..."}` JSON or a plain IP body
/// (including `Transfer-Encoding: chunked` payloads and RFC 9112 status lines without reason phrase).
#[must_use]
pub fn parse_external_ip_http_response(raw: &str) -> Option<IpAddr> {
    let (headers, body) = raw.split_once("\r\n\r\n")?;
    let status_code = headers.lines().next()?.split_whitespace().nth(1)?;
    if status_code != "200" {
        return None;
    }

    let trimmed = body.trim();
    if let Some(ip) = parse_json_ip_field(trimmed) {
        return Some(ip);
    }

    // Fallback for plain-text or chunked HTTP/1.1 body lines
    for line in trimmed.lines() {
        let candidate = line.trim();
        if let Ok(ip) = candidate.parse::<IpAddr>() {
            return Some(ip);
        }
        if candidate.starts_with('{') {
            if let Some(ip) = parse_json_ip_field(candidate) {
                return Some(ip);
            }
        }
    }
    None
}

fn parse_json_ip_field(raw: &str) -> Option<IpAddr> {
    let json = serde_json::from_str::<serde_json::Value>(raw).ok()?;
    let ip_str = json.get("ip").and_then(|v| v.as_str())?;
    ip_str.trim().parse::<IpAddr>().ok()
}

/// Parses a semantic version string (`"0.1.1"`, `"v0.2.0"`, `"v0.2.0-rc.1"`) into
/// `(major, minor, patch, is_stable)` where stable releases sort newer than prereleases
/// of the same triple.
#[must_use]
pub fn parse_semver_key(raw: &str) -> Option<(u64, u64, u64, bool)> {
    let trimmed = raw.trim().trim_start_matches(['v', 'V']);
    let without_build = trimmed.split('+').next()?;
    let (core, pre) = match without_build.split_once('-') {
        Some((c, p)) => (c, Some(p)),
        None => (without_build, None),
    };
    let mut parts = core.split('.');
    let major = parts.next()?.parse::<u64>().ok()?;
    let minor = parts.next()?.parse::<u64>().ok()?;
    let patch = parts.next()?.parse::<u64>().ok()?;
    if parts.next().is_some() {
        return None;
    }
    Some((major, minor, patch, pre.is_none()))
}

/// Compares `current` and `latest` semantic version strings.
#[must_use]
pub fn compare_release_versions(current: &str, latest: &str) -> Option<Ordering> {
    let cur = parse_semver_key(current)?;
    let lat = parse_semver_key(latest)?;
    Some(cur.cmp(&lat))
}

fn decode_chunked_body(raw_body: &str) -> Result<String, String> {
    let mut out = String::new();
    let mut rest = raw_body;
    loop {
        let Some((size_line, after_size)) = rest.split_once("\r\n") else {
            return Err("truncated chunked HTTP response".to_owned());
        };
        let hex = size_line.split(';').next().unwrap_or("").trim();
        let chunk_len = usize::from_str_radix(hex, 16)
            .map_err(|_| "invalid chunk size in HTTP response".to_owned())?;
        if chunk_len == 0 {
            break;
        }
        if after_size.len() < chunk_len {
            return Err("incomplete chunk payload in HTTP response".to_owned());
        }
        out.push_str(&after_size[..chunk_len]);
        let after_chunk = &after_size[chunk_len..];
        rest = after_chunk.strip_prefix("\r\n").unwrap_or(after_chunk);
    }
    Ok(out)
}

/// Parses an HTTP/1.1 GitHub Releases API response into [`ReleaseInfo`].
pub fn parse_github_release_response(raw: &str) -> Result<ReleaseInfo, String> {
    let (headers, raw_body) = raw
        .split_once("\r\n\r\n")
        .ok_or_else(|| "malformed HTTP response (missing header separator)".to_owned())?;

    let status_line = headers
        .lines()
        .next()
        .ok_or_else(|| "malformed HTTP response (missing status line)".to_owned())?;
    let status_code = status_line
        .split_whitespace()
        .nth(1)
        .and_then(|s| s.parse::<u16>().ok())
        .ok_or_else(|| "malformed HTTP status code".to_owned())?;
    if status_code != 200 {
        return Err(format!("HTTP {status_code} from release server"));
    }

    let is_chunked = headers.lines().skip(1).any(|line| {
        let lower = line.to_ascii_lowercase();
        lower.starts_with("transfer-encoding:") && lower.contains("chunked")
    });

    let body = if is_chunked {
        decode_chunked_body(raw_body)?
    } else {
        raw_body.to_owned()
    };

    let json: serde_json::Value = serde_json::from_str(body.trim())
        .map_err(|err| format!("invalid release JSON payload: {err}"))?;
    let tag_name = json
        .get("tag_name")
        .and_then(|v| v.as_str())
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .ok_or_else(|| "release payload missing `tag_name`".to_owned())?
        .to_owned();

    let html_url = json
        .get("html_url")
        .and_then(|v| v.as_str())
        .and_then(|u| validate_https_only_url(u).ok())
        .map_or_else(
            || DEFAULT_RELEASES_HTML_URL.to_owned(),
            |validated| validated.to_string(),
        );

    Ok(ReleaseInfo { tag_name, html_url })
}

/// Parses a `HEAD https://github.com/<owner>/<repo>/releases/latest` redirect response
/// (`301`/`302`/`303`/`307`/`308` with a `Location:` header ending in `/releases/tag/<tag>`).
///
/// Rejects redirects pointing away from `github.com` or using non-HTTPS schemes.
pub fn parse_github_release_redirect_response(raw: &str) -> Result<ReleaseInfo, String> {
    let headers = raw.split_once("\r\n\r\n").map_or(raw, |(h, _)| h);

    let status_line = headers
        .lines()
        .next()
        .ok_or_else(|| "malformed HTTP response (missing status line)".to_owned())?;
    let status_code = status_line
        .split_whitespace()
        .nth(1)
        .and_then(|s| s.parse::<u16>().ok())
        .ok_or_else(|| "malformed HTTP status code".to_owned())?;
    if !matches!(status_code, 301 | 302 | 303 | 307 | 308) {
        return Err(format!("HTTP {status_code} from release redirect endpoint"));
    }

    let location = headers
        .lines()
        .skip(1)
        .find_map(|line| {
            let (name, val) = line.split_once(':')?;
            if name.trim().eq_ignore_ascii_case("location") {
                Some(val.trim())
            } else {
                None
            }
        })
        .ok_or_else(|| "release redirect missing Location header".to_owned())?;

    let resolved_location = if location.starts_with('/') {
        format!("https://github.com{location}")
    } else {
        location.to_owned()
    };

    let parsed = validate_https_only_url(&resolved_location)
        .map_err(|err| format!("unsafe redirect Location URL: {err}"))?;
    if !parsed
        .host_str()
        .is_some_and(|h| h.eq_ignore_ascii_case("github.com"))
    {
        return Err("refusing release redirect to unexpected host".to_owned());
    }

    let tag_name = parsed
        .path()
        .split_once("/releases/tag/")
        .map(|(_, rest)| rest.trim_matches('/'))
        .filter(|s| !s.is_empty() && !s.contains('/'))
        .ok_or_else(|| "redirect Location does not point to a release tag".to_owned())?
        .to_owned();

    Ok(ReleaseInfo {
        tag_name,
        html_url: parsed.to_string(),
    })
}

async fn https_request_bounded(
    method: &str,
    parsed: &Url,
    accept_header: &str,
    max_bytes: usize,
    timeout: Duration,
) -> Result<String, String> {
    let connect_host = match parsed.host() {
        Some(Host::Domain(d)) => d.to_owned(),
        Some(Host::Ipv4(v4)) => v4.to_string(),
        Some(Host::Ipv6(v6)) => v6.to_string(),
        None => return Err("URL missing host".to_owned()),
    };
    let host_header =
        format_http_host_header(parsed).ok_or_else(|| "URL missing host".to_owned())?;
    let port = parsed.port_or_known_default().unwrap_or(443);
    let path_and_query = match parsed.query() {
        Some(q) => format!("{}?{q}", parsed.path()),
        None => parsed.path().to_owned(),
    };

    let connector = cached_tls_connector().await?;
    let server_name = ServerName::try_from(connect_host.clone())
        .map_err(|_| "invalid TLS server name".to_owned())?;

    let method = method.to_owned();
    let accept_header = accept_header.to_owned();
    let work = async move {
        let tcp = TcpStream::connect((connect_host.as_str(), port))
            .await
            .map_err(|err| format!("connection failed: {err}"))?;
        let mut tls = connector
            .connect(server_name, tcp)
            .await
            .map_err(|err| format!("TLS handshake failed: {err}"))?;

        let req = format!(
            "{method} {path_and_query} HTTP/1.1\r\n\
             Host: {host_header}\r\n\
             User-Agent: ZERTA/{VERSION}\r\n\
             Accept: {accept_header}\r\n\
             Accept-Encoding: identity\r\n\
             Connection: close\r\n\r\n"
        );
        tls.write_all(req.as_bytes())
            .await
            .map_err(|err| format!("failed to send HTTPS request: {err}"))?;
        tls.flush()
            .await
            .map_err(|err| format!("failed to flush HTTPS request: {err}"))?;

        let is_head = method.eq_ignore_ascii_case("HEAD");
        let mut buf = Vec::with_capacity(4096);
        let mut chunk = [0_u8; 4096];
        loop {
            let n = tls
                .read(&mut chunk)
                .await
                .map_err(|err| format!("failed to read HTTPS response: {err}"))?;
            if n == 0 {
                break;
            }
            let remaining = max_bytes.saturating_sub(buf.len());
            if remaining == 0 {
                break;
            }
            buf.extend_from_slice(&chunk[..n.min(remaining)]);
            if is_head && buf.windows(4).any(|w| w == b"\r\n\r\n") {
                break;
            }
        }

        Ok::<String, String>(String::from_utf8_lossy(&buf).into_owned())
    };

    tokio::time::timeout(timeout, work)
        .await
        .map_err(|_| format!("HTTPS request timed out after {}s", timeout.as_secs()))?
}

/// Performs an opt-in HTTPS release check and compares `current_version` against the published
/// `tag_name`.
///
/// For `https://github.com/.../releases/latest`, sends a lightweight `HEAD` request and reads
/// the redirect `Location` header (avoiding the unauthenticated `api.github.com` 60 req/hr IP
/// rate limit). For JSON endpoints, performs a bounded `GET` and parses `tag_name`.
///
/// Returns [`UpdateCheckOutcome::DisabledByPolicy`] immediately with **zero network activity**
/// when `policy.allow_update_check` is `false` (the default offline-first setting).
pub async fn check_latest_release(
    policy: &PrivacyPolicy,
    current_version: &str,
    endpoint: &str,
) -> UpdateCheckOutcome {
    if let Err(err) = policy.check_update_check_allowed() {
        return UpdateCheckOutcome::DisabledByPolicy(err.to_string());
    }

    let parsed = match validate_https_only_url(endpoint) {
        Ok(url) => url,
        Err(err) => return UpdateCheckOutcome::Failed(redact_text(&err.to_string())),
    };

    let use_head_redirect = parsed
        .host_str()
        .is_some_and(|h| h.eq_ignore_ascii_case("github.com"))
        && parsed
            .path()
            .trim_end_matches('/')
            .ends_with("/releases/latest");

    let release = if use_head_redirect {
        match https_request_bounded(
            "HEAD",
            &parsed,
            "*/*",
            MAX_UPDATE_HEAD_BYTES,
            Duration::from_secs(6),
        )
        .await
        {
            Ok(raw) => match parse_github_release_redirect_response(&raw) {
                Ok(info) => info,
                Err(err) => return UpdateCheckOutcome::Failed(redact_text(&err)),
            },
            Err(err) => return UpdateCheckOutcome::Failed(redact_text(&err)),
        }
    } else {
        match https_request_bounded(
            "GET",
            &parsed,
            "application/vnd.github+json",
            MAX_UPDATE_RESPONSE_BYTES,
            Duration::from_secs(6),
        )
        .await
        {
            Ok(raw) => match parse_github_release_response(&raw) {
                Ok(info) => info,
                Err(err) => return UpdateCheckOutcome::Failed(redact_text(&err)),
            },
            Err(err) => return UpdateCheckOutcome::Failed(redact_text(&err)),
        }
    };

    match compare_release_versions(current_version, &release.tag_name) {
        Some(Ordering::Less) => UpdateCheckOutcome::UpdateAvailable {
            current: current_version.to_owned(),
            latest: release.tag_name,
            release_url: release.html_url,
        },
        Some(Ordering::Equal | Ordering::Greater) => UpdateCheckOutcome::UpToDate {
            current: current_version.to_owned(),
            latest: release.tag_name,
        },
        None => UpdateCheckOutcome::Failed(format!(
            "unrecognized release version tag `{}`",
            redact_text(&release.tag_name)
        )),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn offline_default_policy_blocks_all_probes_immediately() {
        let rt = tokio::runtime::Builder::new_current_thread()
            .enable_all()
            .build()
            .unwrap_or_else(|_| std::process::abort());
        rt.block_on(async {
            let offline = PrivacyPolicy::offline_default();
            assert_eq!(probe_tcp_ping(&offline).await, None);
            assert_eq!(fetch_external_ip(&offline).await, None);
            assert!(matches!(
                check_latest_release(&offline, "0.1.1", DEFAULT_RELEASES_API_URL).await,
                UpdateCheckOutcome::DisabledByPolicy(_)
            ));
        });
    }

    #[test]
    fn parses_github_release_json_and_compares_semver() {
        assert_eq!(
            compare_release_versions("0.1.0", "v0.1.1"),
            Some(Ordering::Less)
        );
        assert_eq!(
            compare_release_versions("0.1.1", "v0.1.1"),
            Some(Ordering::Equal)
        );
        assert_eq!(
            compare_release_versions("0.2.0", "v0.1.1"),
            Some(Ordering::Greater)
        );
        assert_eq!(
            compare_release_versions("0.1.1-rc.1", "v0.1.1"),
            Some(Ordering::Less)
        );
        assert_eq!(compare_release_versions("0.1.1", "nightly"), None);

        let ok_resp = "HTTP/1.1 200 OK\r\nContent-Type: application/json\r\n\r\n\
            {\"tag_name\":\"v0.2.0\",\"html_url\":\"https://github.com/Verdamt/Zerta/releases/tag/v0.2.0\"}";
        let info = parse_github_release_response(ok_resp).unwrap_or_else(|_| ReleaseInfo {
            tag_name: String::new(),
            html_url: String::new(),
        });
        assert_eq!(info.tag_name, "v0.2.0");
        assert_eq!(
            info.html_url,
            "https://github.com/Verdamt/Zerta/releases/tag/v0.2.0"
        );

        let chunked = "HTTP/1.1 200 OK\r\nTransfer-Encoding: chunked\r\n\r\n\
            16\r\n{\"tag_name\":\"v0.1.2\"}\n\r\n0\r\n\r\n";
        let chunked_info = parse_github_release_response(chunked).unwrap_or_else(|_| ReleaseInfo {
            tag_name: String::new(),
            html_url: String::new(),
        });
        assert_eq!(chunked_info.tag_name, "v0.1.2");
        assert_eq!(chunked_info.html_url, DEFAULT_RELEASES_HTML_URL);

        let err_resp = "HTTP/1.1 403 Forbidden\r\n\r\n{\"message\":\"rate limit\"}";
        assert!(parse_github_release_response(err_resp).is_err());

        let bad_json = "HTTP/1.1 200 OK\r\n\r\nnot-json";
        assert!(parse_github_release_response(bad_json).is_err());
    }

    #[test]
    fn parses_github_release_head_redirect_and_rejects_offhost_redirects() {
        let ok_redirect = "HTTP/1.1 302 Found\r\n\
            Location: https://github.com/Verdamt/Zerta/releases/tag/v0.1.2\r\n\
            Content-Length: 0\r\n\r\n";
        let info =
            parse_github_release_redirect_response(ok_redirect).unwrap_or_else(|_| ReleaseInfo {
                tag_name: String::new(),
                html_url: String::new(),
            });
        assert_eq!(info.tag_name, "v0.1.2");
        assert_eq!(
            info.html_url,
            "https://github.com/Verdamt/Zerta/releases/tag/v0.1.2"
        );

        let evil_redirect = "HTTP/1.1 302 Found\r\n\
            Location: https://evil.example/Verdamt/Zerta/releases/tag/v9.9.9\r\n\r\n";
        assert!(parse_github_release_redirect_response(evil_redirect).is_err());

        let http_redirect = "HTTP/1.1 302 Found\r\n\
            Location: http://github.com/Verdamt/Zerta/releases/tag/v0.1.2\r\n\r\n";
        assert!(parse_github_release_redirect_response(http_redirect).is_err());

        let not_found = "HTTP/1.1 404 Not Found\r\n\r\n";
        assert!(parse_github_release_redirect_response(not_found).is_err());

        let relative_redirect = "HTTP/1.1 302 Found\r\n\
            Location: /Verdamt/Zerta/releases/tag/v0.1.2\r\n\r\n";
        let rel_info =
            parse_github_release_redirect_response(relative_redirect).unwrap_or_else(|_| {
                ReleaseInfo {
                    tag_name: String::new(),
                    html_url: String::new(),
                }
            });
        assert_eq!(rel_info.tag_name, "v0.1.2");
        assert_eq!(
            rel_info.html_url,
            "https://github.com/Verdamt/Zerta/releases/tag/v0.1.2"
        );
    }

    #[test]
    fn parses_json_and_plain_http_external_ip_responses() {
        let json_resp =
            "HTTP/1.1 200 OK\r\nContent-Type: application/json\r\n\r\n{\"ip\":\"203.0.113.42\"}";
        assert_eq!(
            parse_external_ip_http_response(json_resp),
            Some(
                "203.0.113.42"
                    .parse()
                    .unwrap_or(IpAddr::V4(std::net::Ipv4Addr::LOCALHOST))
            )
        );

        let plain_resp = "HTTP/1.1 200 OK\r\n\r\n198.51.100.7\n";
        assert_eq!(
            parse_external_ip_http_response(plain_resp),
            Some(
                "198.51.100.7"
                    .parse()
                    .unwrap_or(IpAddr::V4(std::net::Ipv4Addr::LOCALHOST))
            )
        );

        let error_resp = "HTTP/1.1 500 Internal Server Error\r\n\r\n{\"ip\":\"1.2.3.4\"}";
        assert_eq!(parse_external_ip_http_response(error_resp), None);
    }

    #[test]
    fn parses_chunked_json_and_rfc9112_status_without_reason_phrase() {
        let chunked = "HTTP/1.1 200\r\nTransfer-Encoding: chunked\r\n\r\n15\r\n{\"ip\":\"203.0.113.99\"}\r\n0\r\n\r\n";
        assert_eq!(
            parse_external_ip_http_response(chunked),
            Some(
                "203.0.113.99"
                    .parse()
                    .unwrap_or(IpAddr::V4(std::net::Ipv4Addr::LOCALHOST))
            )
        );
    }

    #[test]
    fn formats_http_host_headers_for_domains_custom_ports_and_ipv6() {
        let std_https = Url::parse("https://api.ipify.org/?format=json").ok();
        assert_eq!(
            std_https
                .as_ref()
                .and_then(format_http_host_header)
                .as_deref(),
            Some("api.ipify.org")
        );

        let custom_port = Url::parse("https://api.example.com:8443/ip").ok();
        assert_eq!(
            custom_port
                .as_ref()
                .and_then(format_http_host_header)
                .as_deref(),
            Some("api.example.com:8443")
        );

        let ipv6_std = Url::parse("https://[2001:db8::1]/ip").ok();
        assert_eq!(
            ipv6_std
                .as_ref()
                .and_then(format_http_host_header)
                .as_deref(),
            Some("[2001:db8::1]")
        );

        let ipv6_port = Url::parse("https://[2001:db8::1]:9443/ip").ok();
        assert_eq!(
            ipv6_port
                .as_ref()
                .and_then(format_http_host_header)
                .as_deref(),
            Some("[2001:db8::1]:9443")
        );
    }
}
