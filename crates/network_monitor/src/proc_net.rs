//! Linux `/proc/net/tcp` & `/proc/net/tcp6` `ESTABLISHED` peer scanner and opt-in
//! terminal IPv4 extractor (zero subprocesses, 100% safe Rust).

use std::collections::BTreeSet;
use std::net::{IpAddr, Ipv4Addr, Ipv6Addr};

/// Returns `true` if `ip` is globally routable (excludes loopback, private RFC1918,
/// link-local, multicast, unspecified, and documentation ranges).
#[must_use]
pub fn is_globally_routable(ip: IpAddr) -> bool {
    match ip {
        IpAddr::V4(v4) => is_public_ipv4(v4),
        IpAddr::V6(v6) => {
            if let Some(mapped) = v6.to_ipv4_mapped() {
                return is_public_ipv4(mapped);
            }
            !v6.is_loopback()
                && !v6.is_unspecified()
                && !v6.is_multicast()
                && !v6.is_unique_local()
                && !v6.is_unicast_link_local()
        }
    }
}

#[must_use]
fn is_public_ipv4(v4: Ipv4Addr) -> bool {
    let [a, b, ..] = v4.octets();
    let is_cgnat = a == 100 && (64..=127).contains(&b);
    !v4.is_private()
        && !v4.is_loopback()
        && !v4.is_link_local()
        && !v4.is_broadcast()
        && !v4.is_documentation()
        && !v4.is_unspecified()
        && !v4.is_multicast()
        && !is_cgnat
}

/// Parses Linux `/proc/net/tcp` content and returns unique public remote IPv4 peers in
/// `TCP_ESTABLISHED` (`01`) state.
#[must_use]
pub fn parse_proc_net_tcp(content: &str) -> Vec<IpAddr> {
    let mut peers = BTreeSet::new();
    for line in content.lines().skip(1) {
        let cols: Vec<&str> = line.split_whitespace().collect();
        if cols.len() < 4 || cols[3] != "01" {
            continue;
        }
        let Some(hex_ip) = cols[2].split(':').next() else {
            continue;
        };
        if let Some(v4) = parse_linux_hex_ipv4(hex_ip) {
            let ip = IpAddr::V4(v4);
            if is_globally_routable(ip) {
                peers.insert(ip);
            }
        }
    }
    peers.into_iter().collect()
}

/// Parses Linux `/proc/net/tcp6` content and returns unique public remote IPv6/IPv4-mapped
/// peers in `TCP_ESTABLISHED` (`01`) state.
#[must_use]
pub fn parse_proc_net_tcp6(content: &str) -> Vec<IpAddr> {
    let mut peers = BTreeSet::new();
    for line in content.lines().skip(1) {
        let cols: Vec<&str> = line.split_whitespace().collect();
        if cols.len() < 4 || cols[3] != "01" {
            continue;
        }
        let Some(hex_ip) = cols[2].split(':').next() else {
            continue;
        };
        if let Some(v6) = parse_linux_hex_ipv6(hex_ip) {
            let ip = v6.to_ipv4_mapped().map_or(IpAddr::V6(v6), IpAddr::V4);
            if is_globally_routable(ip) {
                peers.insert(ip);
            }
        }
    }
    peers.into_iter().collect()
}

/// Reads currently `ESTABLISHED` public remote peers from `/proc/net/tcp` and `/proc/net/tcp6`.
#[must_use]
pub fn read_established_remote_peers() -> Vec<IpAddr> {
    #[cfg(target_os = "linux")]
    {
        let mut out = BTreeSet::new();
        if let Ok(tcp4) = std::fs::read_to_string("/proc/net/tcp") {
            out.extend(parse_proc_net_tcp(&tcp4));
        }
        if let Ok(tcp6) = std::fs::read_to_string("/proc/net/tcp6") {
            out.extend(parse_proc_net_tcp6(&tcp6));
        }
        out.into_iter().collect()
    }
    #[cfg(not(target_os = "linux"))]
    {
        Vec::new()
    }
}

/// Extracts unique globally-routable IPv4 addresses from terminal text (`experimental_globe_features`).
#[must_use]
pub fn extract_public_ipv4s(text: &str) -> Vec<Ipv4Addr> {
    let mut found = BTreeSet::new();
    for token in text.split(|c: char| !(c.is_ascii_digit() || c == '.')) {
        if token.len() < 7 || token.len() > 15 {
            continue;
        }
        let trimmed = token.trim_matches('.');
        if let Ok(v4) = trimmed.parse::<Ipv4Addr>() {
            if is_public_ipv4(v4) {
                found.insert(v4);
            }
        }
    }
    found.into_iter().collect()
}

/// Parses an 8-hex-character Linux `/proc/net/tcp` address into an [`Ipv4Addr`].
///
/// Linux emits `/proc/net/tcp` IPv4 integers in host byte order (`to_ne_bytes()`).
fn parse_linux_hex_ipv4(hex: &str) -> Option<Ipv4Addr> {
    if hex.len() != 8 {
        return None;
    }
    let raw = u32::from_str_radix(hex, 16).ok()?;
    Some(Ipv4Addr::from(raw.to_ne_bytes()))
}

/// Parses a 32-hex-character Linux `/proc/net/tcp6` address (four 32-bit host-order words).
fn parse_linux_hex_ipv6(hex: &str) -> Option<Ipv6Addr> {
    if hex.len() != 32 {
        return None;
    }
    let mut octets = [0_u8; 16];
    for (idx, chunk) in hex.as_bytes().as_chunks::<8>().0.iter().enumerate() {
        let word_str = std::str::from_utf8(chunk).ok()?;
        let word = u32::from_str_radix(word_str, 16).ok()?;
        let bytes = word.to_ne_bytes();
        octets[idx * 4..idx * 4 + 4].copy_from_slice(&bytes);
    }
    Some(Ipv6Addr::from(octets))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_established_public_peers_from_proc_net_tcp_and_filters_private() {
        // On little-endian x86_64: 1.1.1.1 = 01010101, 8.8.4.4 = 04040808, 127.0.0.1 = 0100007F
        let fixture = "\
  sl  local_address rem_address   st tx_queue rx_queue tr tm->when retrnsmt   uid  timeout inode
   0: 0100007F:0050 01010101:01BB 01 00000000:00000000 00:00000000 00000000  1000        0 12345
   1: 0100007F:0050 0100007F:1234 01 00000000:00000000 00:00000000 00000000  1000        0 12346
   2: 00000000:0016 00000000:0000 0A 00000000:00000000 00:00000000 00000000     0        0 12347
";
        let peers = parse_proc_net_tcp(fixture);
        assert_eq!(peers, vec![IpAddr::V4(Ipv4Addr::new(1, 1, 1, 1))]);
    }

    #[test]
    fn extracts_only_public_ipv4_addresses_from_terminal_output() {
        let sample =
            "PING 1.1.1.1 (1.1.1.1) from 192.168.1.50 via 10.0.0.1; dns=8.8.8.8, local=127.0.0.1";
        assert_eq!(
            extract_public_ipv4s(sample),
            vec![Ipv4Addr::new(1, 1, 1, 1), Ipv4Addr::new(8, 8, 8, 8)]
        );
    }
}
