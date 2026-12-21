//! Strictly opt-in async network probes (TCP latency ping and HTTPS external IPv4 lookup),
//! always gated by [`zerta_security::PrivacyPolicy`].

use rustls::RootCertStore;
use rustls_pki_types::ServerName;
use std::net::IpAddr;
use std::sync::Arc;
use std::time::{Duration, Instant};
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::TcpStream;
use tokio_rustls::TlsConnector;
use url::Url;
use zerta_core::VERSION;
use zerta_security::{validate_external_url, PrivacyPolicy};

/// Maximum response payload read during an opt-in external IP lookup (4 KiB safety cap).
const MAX_EXT_IP_RESPONSE_BYTES: usize = 4096;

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
/// is `false` (the default offline-first setting). Uses TLS 1.2/1.3 via `rustls` (`ring` + OS roots).
pub async fn fetch_external_ip(policy: &PrivacyPolicy) -> Option<IpAddr> {
    if policy.check_external_ip_allowed().is_err() {
        return None;
    }

    let parsed: Url = validate_external_url(&policy.external_ip_endpoint).ok()?;
    if parsed.scheme() != "https" {
        return None;
    }

    let host = parsed.host_str()?.to_owned();
    let port = parsed.port_or_known_default().unwrap_or(443);
    let path_and_query = match parsed.query() {
        Some(q) => format!("{}?{q}", parsed.path()),
        None => parsed.path().to_owned(),
    };

    let mut roots = RootCertStore::empty();
    let native = rustls_native_certs::load_native_certs();
    for cert in native.certs {
        let _ = roots.add(cert);
    }
    if roots.is_empty() {
        return None;
    }

    #[allow(deprecated)]
    let provider = Arc::new(rustls::crypto::ring::default_provider());
    let tls_cfg = rustls::ClientConfig::builder_with_provider(provider)
        .with_safe_default_protocol_versions()
        .ok()?
        .with_root_certificates(roots)
        .with_no_client_auth();
    let connector = TlsConnector::from(Arc::new(tls_cfg));
    let server_name = ServerName::try_from(host.clone()).ok()?;

    let work = async {
        let tcp = TcpStream::connect((host.as_str(), port)).await.ok()?;
        let mut tls = connector.connect(server_name, tcp).await.ok()?;

        let req = format!(
            "GET {path_and_query} HTTP/1.1\r\n\
             Host: {host}\r\n\
             User-Agent: ZERTA/{VERSION}\r\n\
             Accept: application/json, text/plain\r\n\
             Accept-Encoding: identity\r\n\
             Connection: close\r\n\r\n"
        );
        tls.write_all(req.as_bytes()).await.ok()?;
        tls.flush().await.ok()?;

        let mut buf = Vec::with_capacity(512);
        let mut chunk = [0_u8; 512];
        loop {
            let n = tls.read(&mut chunk).await.ok()?;
            if n == 0 {
                break;
            }
            let remaining = MAX_EXT_IP_RESPONSE_BYTES.saturating_sub(buf.len());
            if remaining == 0 {
                break;
            }
            buf.extend_from_slice(&chunk[..n.min(remaining)]);
        }

        let raw = String::from_utf8_lossy(&buf);
        parse_external_ip_http_response(&raw)
    };

    tokio::time::timeout(Duration::from_secs(4), work)
        .await
        .ok()
        .flatten()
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
        });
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
}
