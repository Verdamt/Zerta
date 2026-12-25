//! Unified Tokio background network telemetry actor (interfaces, RX/TX Mb/s,
//! `/proc/net/tcp*` peer scanner, local `.mmdb` GeoIP, and strictly opt-in probes).

use crate::geoip::LocalGeoIp;
use crate::probes::{fetch_external_ip, probe_tcp_ping};
use crate::proc_net::{extract_public_ipv4s, read_established_remote_peers};
use crate::{bytes_per_sec_to_mbps, GeoCoord, NetworkSnapshot, PeerGeo};
use std::collections::{BTreeMap, VecDeque};
use std::ffi::OsStr;
use std::net::IpAddr;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};
use sysinfo::{InterfaceOperationalState, Networks};
use tokio::sync::watch;
use zerta_security::PrivacyPolicy;

/// Maximum traffic history points retained (`120 × 1s = 2 minutes` sliding window).
const MAX_TRAFFIC_HISTORY_SAMPLES: usize = 120;
/// Duration temporary terminal-extracted IP markers remain highlighted on the 3D globe (`TERM-14`).
const TERMINAL_IP_TTL: Duration = Duration::from_secs(3);

/// Configuration options for spawning [`NetworkMonitorHandle`].
#[derive(Debug, Clone)]
pub struct NetworkMonitorConfig {
    pub preferred_iface: Option<String>,
    pub privacy: PrivacyPolicy,
    pub experimental_globe_features: bool,
}

impl Default for NetworkMonitorConfig {
    fn default() -> Self {
        Self {
            preferred_iface: None,
            privacy: PrivacyPolicy::offline_default(),
            experimental_globe_features: false,
        }
    }
}

/// Handle owning the background network telemetry actor and latest immutable [`NetworkSnapshot`].
#[derive(Debug)]
pub struct NetworkMonitorHandle {
    rx: watch::Receiver<Arc<NetworkSnapshot>>,
    experimental_enabled: Arc<AtomicBool>,
    ui_repaint_enabled: Arc<AtomicBool>,
    terminal_ips: Arc<Mutex<BTreeMap<IpAddr, Instant>>>,
    stop: Arc<AtomicBool>,
    task: Option<tokio::task::JoinHandle<()>>,
}

impl NetworkMonitorHandle {
    /// Spawns the unified network telemetry collector onto `rt`.
    #[must_use]
    pub fn spawn(
        rt: &tokio::runtime::Handle,
        config: NetworkMonitorConfig,
        on_update: impl Fn() + Send + Sync + 'static,
    ) -> Self {
        let initial = Arc::new(NetworkSnapshot::default());
        let (tx, rx) = watch::channel(initial);
        let experimental_enabled = Arc::new(AtomicBool::new(config.experimental_globe_features));
        let ui_repaint_enabled = Arc::new(AtomicBool::new(true));
        let terminal_ips = Arc::new(Mutex::new(BTreeMap::new()));
        let stop = Arc::new(AtomicBool::new(false));

        let exp_flag = Arc::clone(&experimental_enabled);
        let repaint_flag = Arc::clone(&ui_repaint_enabled);
        let term_ips = Arc::clone(&terminal_ips);
        let stop_flag = Arc::clone(&stop);

        let task = rt.spawn(async move {
            run_network_loop(
                tx,
                config,
                exp_flag,
                repaint_flag,
                term_ips,
                stop_flag,
                Arc::new(on_update),
            )
            .await;
        });

        Self {
            rx,
            experimental_enabled,
            ui_repaint_enabled,
            terminal_ips,
            stop,
            task: Some(task),
        }
    }

    /// Returns the most recent immutable network telemetry snapshot without blocking the UI thread.
    #[must_use]
    pub fn latest(&self) -> Arc<NetworkSnapshot> {
        Arc::clone(&self.rx.borrow())
    }

    /// Gates UI repaint wakeups and `/proc/net/tcp*` peer scans when no network panel is visible
    /// (e.g. `Zen` mode, collapsed Inspector Rail, or `FILES` tab).
    pub fn set_ui_repaint_enabled(&self, enabled: bool) {
        self.ui_repaint_enabled.store(enabled, Ordering::Relaxed);
    }

    /// Feeds terminal text into the opt-in `experimental_globe_features` IPv4 pin extractor.
    pub fn ingest_terminal_text(&self, text: &str) {
        if !self.experimental_enabled.load(Ordering::Relaxed) || text.is_empty() {
            return;
        }
        let ips = extract_public_ipv4s(text);
        if ips.is_empty() {
            return;
        }
        let now = Instant::now();
        if let Ok(mut guard) = self.terminal_ips.lock() {
            for v4 in ips {
                guard.insert(IpAddr::V4(v4), now);
            }
            // Cap tracked temporary IPs to prevent unbounded growth under noisy terminal output
            while guard.len() > 64 {
                if let Some(first_key) = guard.keys().next().copied() {
                    guard.remove(&first_key);
                } else {
                    break;
                }
            }
        }
    }

    /// Stops the background network telemetry actor cleanly.
    pub fn shutdown(&mut self) {
        self.stop.store(true, Ordering::Release);
        if let Some(handle) = self.task.take() {
            handle.abort();
        }
    }
}

impl Drop for NetworkMonitorHandle {
    fn drop(&mut self) {
        self.shutdown();
    }
}

struct NetworkTickSample {
    available_ifaces: Vec<String>,
    selected_iface: Option<String>,
    online: bool,
    local_ipv4: Option<IpAddr>,
    tx_total: u64,
    rx_total: u64,
    tx_mbps: f32,
    rx_mbps: f32,
    peer_ips: Option<Vec<IpAddr>>,
}

fn collect_network_tick_blocking(
    networks: &mut Networks,
    preferred_iface: Option<&str>,
    tick: u64,
    dt_secs: f64,
    scan_peers: bool,
) -> NetworkTickSample {
    networks.refresh(true);

    let mut available_ifaces: Vec<String> = networks
        .keys()
        .map(|k| k.to_string_lossy().into_owned())
        .collect();
    available_ifaces.sort();

    let selected = pick_interface(networks, preferred_iface);
    let (selected_iface, online, local_ipv4, tx_total, rx_total, tx_mbps, rx_mbps) =
        if let Some(iface_name) = selected {
            if let Some(data) = networks.get(OsStr::new(&iface_name)) {
                let ipv4 = pick_ipv4(data);
                let is_up = matches!(
                    data.operational_state(),
                    InterfaceOperationalState::Up | InterfaceOperationalState::Unknown
                ) && ipv4.is_some();
                let tx_bps = if tick == 0 {
                    0.0
                } else {
                    data.transmitted() as f64 / dt_secs
                };
                let rx_bps = if tick == 0 {
                    0.0
                } else {
                    data.received() as f64 / dt_secs
                };
                (
                    Some(iface_name),
                    is_up,
                    ipv4,
                    data.total_transmitted(),
                    data.total_received(),
                    bytes_per_sec_to_mbps(tx_bps),
                    bytes_per_sec_to_mbps(rx_bps),
                )
            } else {
                (None, false, None, 0, 0, 0.0, 0.0)
            }
        } else {
            (None, false, None, 0, 0, 0.0, 0.0)
        };

    let peer_ips = if scan_peers {
        Some(read_established_remote_peers())
    } else {
        None
    };

    NetworkTickSample {
        available_ifaces,
        selected_iface,
        online,
        local_ipv4,
        tx_total,
        rx_total,
        tx_mbps,
        rx_mbps,
        peer_ips,
    }
}

async fn run_network_loop(
    tx: watch::Sender<Arc<NetworkSnapshot>>,
    config: NetworkMonitorConfig,
    experimental_enabled: Arc<AtomicBool>,
    ui_repaint_enabled: Arc<AtomicBool>,
    terminal_ips: Arc<Mutex<BTreeMap<IpAddr, Instant>>>,
    stop: Arc<AtomicBool>,
    on_update: Arc<dyn Fn() + Send + Sync>,
) {
    let geoip_path = config.privacy.geoip_db_path.clone();
    let Ok(Some((mut networks, geoip))) = tokio::task::spawn_blocking(move || {
        let networks = match Networks::new_with_refreshed_list() {
            Ok(n) => n,
            Err(err) => {
                tracing::error!(error = %err, "Failed to initialize sysinfo::Networks");
                return None;
            }
        };
        let geoip = geoip_path.as_deref().and_then(|path| match LocalGeoIp::open(path) {
            Ok(db) => {
                tracing::info!(path = %path.display(), "Loaded local offline GeoIP database");
                Some(db)
            }
            Err(err) => {
                tracing::warn!(path = %path.display(), error = %err, "Ignoring invalid local GeoIP database");
                None
            }
        });
        Some((networks, geoip))
    })
    .await
    else {
        return;
    };

    let start_instant = Instant::now();
    let mut last_sample_time = Instant::now();
    let mut traffic_history: VecDeque<(f64, f32, f32)> =
        VecDeque::with_capacity(MAX_TRAFFIC_HISTORY_SAMPLES);

    let mut cached_ping_ms: Option<f32> = None;
    let mut cached_external_ip: Option<IpAddr> = None;
    let mut cached_endpoint_geo: Option<GeoCoord> = None;
    let mut cached_peers: Vec<PeerGeo> = Vec::new();
    let mut cached_remote_ips: Vec<IpAddr> = Vec::new();
    let mut tick: u64 = 0;

    let mut interval = tokio::time::interval(Duration::from_secs(1));
    interval.set_missed_tick_behavior(tokio::time::MissedTickBehavior::Skip);

    while !stop.load(Ordering::Acquire) {
        interval.tick().await;
        if stop.load(Ordering::Acquire) {
            break;
        }

        let now = Instant::now();
        let dt_secs = now.duration_since(last_sample_time).as_secs_f64().max(0.1);
        last_sample_time = now;
        let elapsed_secs = start_instant.elapsed().as_secs_f64();

        let pref_iface = config.preferred_iface.clone();
        let cur_tick = tick;
        let ui_visible = ui_repaint_enabled.load(Ordering::Relaxed);
        let scan_peers = cur_tick.is_multiple_of(3)
            && (ui_visible || experimental_enabled.load(Ordering::Relaxed));
        let Ok((next_networks, sample)) = tokio::task::spawn_blocking(move || {
            let sample = collect_network_tick_blocking(
                &mut networks,
                pref_iface.as_deref(),
                cur_tick,
                dt_secs,
                scan_peers,
            );
            (networks, sample)
        })
        .await
        else {
            break;
        };
        networks = next_networks;

        let NetworkTickSample {
            available_ifaces,
            selected_iface,
            online,
            local_ipv4,
            tx_total,
            rx_total,
            tx_mbps,
            rx_mbps,
            peer_ips,
        } = sample;

        if traffic_history.len() >= MAX_TRAFFIC_HISTORY_SAMPLES {
            traffic_history.pop_front();
        }
        traffic_history.push_back((elapsed_secs, tx_mbps, rx_mbps));

        // Strictly opt-in TCP ping probe every 2s (no-op when allow_ping_probe == false)
        if config.privacy.allow_ping_probe && online && tick.is_multiple_of(2) {
            cached_ping_ms = probe_tcp_ping(&config.privacy).await;
        } else if !online {
            cached_ping_ms = None;
        }

        // Strictly opt-in HTTPS external IP lookup every 20s (no-op when allow_external_ip_lookup == false)
        if config.privacy.allow_external_ip_lookup && online && tick.is_multiple_of(20) {
            cached_external_ip = fetch_external_ip(&config.privacy).await;
            cached_endpoint_geo =
                cached_external_ip.and_then(|ip| geoip.as_ref().and_then(|db| db.lookup(ip)));
        } else if !online {
            cached_external_ip = None;
            cached_endpoint_geo = None;
        }

        // Local `/proc/net/tcp*` established peer scan + opt-in terminal IP markers every 3s
        if let Some(mut peer_ips) = peer_ips {
            if experimental_enabled.load(Ordering::Relaxed) {
                if let Ok(mut guard) = terminal_ips.lock() {
                    guard.retain(|_, ts| now.duration_since(*ts) <= TERMINAL_IP_TTL);
                    for &ip in guard.keys() {
                        if !peer_ips.contains(&ip) {
                            peer_ips.push(ip);
                        }
                    }
                }
            }
            peer_ips.truncate(64);
            cached_remote_ips = peer_ips.clone();
            cached_peers = if let Some(ref db) = geoip {
                peer_ips
                    .into_iter()
                    .filter_map(|ip| db.lookup(ip).map(|coord| PeerGeo { ip, coord }))
                    .collect()
            } else {
                Vec::new()
            };
        }

        let snapshot = Arc::new(NetworkSnapshot {
            selected_iface,
            available_ifaces,
            online,
            local_ipv4,
            external_ipv4: cached_external_ip,
            ping_ms: cached_ping_ms,
            endpoint_geo: cached_endpoint_geo,
            active_peers: cached_peers.clone(),
            established_remote_ips: cached_remote_ips.clone(),
            tx_bytes_total: tx_total,
            rx_bytes_total: rx_total,
            tx_mbps,
            rx_mbps,
            traffic_history: traffic_history.iter().copied().collect(),
            sample_clock_secs: elapsed_secs,
        });

        if tx.send(snapshot).is_err() {
            break;
        }
        if ui_visible {
            on_update();
        }
        tick = tick.wrapping_add(1);
    }
}

fn pick_interface(networks: &Networks, preferred: Option<&str>) -> Option<String> {
    if let Some(pref) = preferred {
        if networks.get(OsStr::new(pref)).is_some() {
            return Some(pref.to_owned());
        }
    }

    // Prefer non-loopback `Up` interface with a non-loopback IPv4 address (matching `mod_netstat`)
    let mut best_up: Option<String> = None;
    let mut best_fallback: Option<String> = None;

    let mut names: Vec<String> = networks
        .keys()
        .map(|k| k.to_string_lossy().into_owned())
        .collect();
    names.sort();

    for name in &names {
        if is_loopback_or_virtual(name) {
            continue;
        }
        let Some(data) = networks.get(OsStr::new(name)) else {
            continue;
        };
        let has_ipv4 = pick_ipv4(data).is_some();
        let is_up = matches!(data.operational_state(), InterfaceOperationalState::Up);
        if is_up && has_ipv4 && best_up.is_none() {
            best_up = Some(name.clone());
        } else if has_ipv4 && best_fallback.is_none() {
            best_fallback = Some(name.clone());
        }
    }

    best_up.or(best_fallback)
}

fn pick_ipv4(data: &sysinfo::NetworkData) -> Option<IpAddr> {
    data.ip_networks().iter().find_map(|net| match net.addr {
        IpAddr::V4(v4) if !v4.is_loopback() && !v4.is_unspecified() => Some(IpAddr::V4(v4)),
        _ => None,
    })
}

fn is_loopback_or_virtual(name: &str) -> bool {
    let lower = name.to_ascii_lowercase();
    lower == "lo"
        || lower.starts_with("docker")
        || lower.starts_with("br-")
        || lower.starts_with("veth")
        || lower.starts_with("virbr")
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used)]
mod tests {
    use super::*;

    #[test]
    fn filters_loopback_and_virtual_bridge_interfaces() {
        assert!(is_loopback_or_virtual("lo"));
        assert!(is_loopback_or_virtual("docker0"));
        assert!(is_loopback_or_virtual("br-1234abcd"));
        assert!(is_loopback_or_virtual("veth9f12a"));
        assert!(is_loopback_or_virtual("virbr0"));
        assert!(!is_loopback_or_virtual("wlan0"));
        assert!(!is_loopback_or_virtual("enp3s0"));
    }

    #[test]
    fn collector_handle_enforces_offline_first_and_caps_terminal_ips() {
        let rt = tokio::runtime::Builder::new_multi_thread()
            .worker_threads(1)
            .enable_all()
            .build()
            .unwrap();

        let mut handle = NetworkMonitorHandle::spawn(
            rt.handle(),
            NetworkMonitorConfig {
                preferred_iface: None,
                privacy: PrivacyPolicy::offline_default(),
                experimental_globe_features: true,
            },
            || {},
        );

        // Feed 80 distinct public IPv4s and confirm the temporary IP map caps at 64 entries.
        let mut synthetic = String::new();
        for host in 1..=80_u8 {
            synthetic.push_str(&format!("1.1.1.{host} "));
        }
        handle.ingest_terminal_text(&synthetic);
        assert!(handle.terminal_ips.lock().unwrap().len() <= 64);

        let deadline = Instant::now() + Duration::from_secs(4);
        let mut snap = handle.latest();
        while snap.sample_clock_secs <= 0.0 && Instant::now() < deadline {
            std::thread::sleep(Duration::from_millis(25));
            snap = handle.latest();
        }
        assert!(snap.sample_clock_secs > 0.0);
        // Strict offline-first: neither ping probe nor external IP lookup may fire.
        assert!(snap.ping_ms.is_none());
        assert!(snap.external_ipv4.is_none());

        handle.shutdown();
        rt.shutdown_timeout(Duration::from_millis(250));
    }
}
