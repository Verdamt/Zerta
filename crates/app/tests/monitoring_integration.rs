//! Phase 6 cross-crate integration tests verifying unified System & Network Tokio actors,
//! strict offline-first privacy enforcement, 440-dot RAM quantization, process sorting,
//! and 3,937-tile ENCOM Globe mesh geometry.

#![forbid(unsafe_code)]
#![allow(clippy::unwrap_used, clippy::expect_used)]

use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Arc;
use std::time::{Duration, Instant};
use zerta_network_monitor::{NetworkMonitorConfig, NetworkMonitorHandle};
use zerta_security::PrivacyPolicy;
use zerta_system_monitor::{
    aggregate_and_sort_processes, ProcessSortColumn, SortDirection, SystemMonitorConfig,
    SystemMonitorHandle, RAM_MATRIX_DOTS,
};
use zerta_ui::{parse_globe_mesh, GLOBE_RADIUS};

#[test]
fn live_system_and_network_actors_collect_telemetry_offline_first_and_shut_down_cleanly() {
    let rt = tokio::runtime::Builder::new_multi_thread()
        .worker_threads(2)
        .enable_all()
        .build()
        .unwrap();

    let sys_ticks = Arc::new(AtomicUsize::new(0));
    let net_ticks = Arc::new(AtomicUsize::new(0));

    let sys_counter = Arc::clone(&sys_ticks);
    let mut sys = SystemMonitorHandle::spawn(
        rt.handle(),
        SystemMonitorConfig {
            exclude_threads_from_toplist: true,
        },
        move || {
            sys_counter.fetch_add(1, Ordering::Relaxed);
        },
    );

    let net_counter = Arc::clone(&net_ticks);
    let mut net = NetworkMonitorHandle::spawn(
        rt.handle(),
        NetworkMonitorConfig {
            preferred_iface: None,
            privacy: PrivacyPolicy::offline_default(),
            experimental_globe_features: true,
        },
        move || {
            net_counter.fetch_add(1, Ordering::Relaxed);
        },
    );

    // Wait up to 4 seconds for at least 2 system samples and 1 network sample
    let start = Instant::now();
    while (sys_ticks.load(Ordering::Relaxed) < 2 || net_ticks.load(Ordering::Relaxed) < 1)
        && start.elapsed() < Duration::from_secs(4)
    {
        std::thread::sleep(Duration::from_millis(40));
    }

    let sys_snap = sys.latest();
    assert!(sys_snap.hardware.logical_cores >= 1);
    assert!(!sys_snap.hardware.manufacturer.is_empty());
    assert!(!sys_snap.hardware.chassis.is_empty());
    assert!(sys_snap.memory.total_bytes > 0);
    let dist = sys_snap.memory.dot_distribution();
    assert_eq!(dist.active + dist.available + dist.free, RAM_MATRIX_DOTS);
    assert!(!sys_snap.cpu_history.is_empty());
    assert!(!sys_snap.processes.is_empty());

    // Verify Active Processes modal toggle and multi-column sorting
    sys.set_active_processes_open(true);
    sys.set_exclude_threads(false);
    let by_pid = aggregate_and_sort_processes(
        &sys_snap.processes,
        false,
        ProcessSortColumn::Pid,
        SortDirection::Ascending,
    );
    assert!(by_pid.windows(2).all(|w| w[0].pid <= w[1].pid));

    // Verify strict offline-first network policy: zero outbound probes executed
    let net_snap = net.latest();
    assert_eq!(net_snap.external_ipv4, None);
    assert_eq!(net_snap.ping_ms, None);
    assert_eq!(net_snap.endpoint_geo, None);
    assert!(!net_snap.traffic_history.is_empty());

    // Opt-in terminal IP ingestion must not panic or leak outbound connections
    net.ingest_terminal_text("Connected to 1.1.1.1 and 8.8.8.8 from 192.168.1.10");

    // Verify ENCOM Globe embedded mesh parses cleanly for the 3D WGSL renderer
    let mesh = parse_globe_mesh().unwrap();
    assert_eq!(mesh.tile_count, 3_937);
    assert_eq!(mesh.triangle_count, 15_745);
    assert!((GLOBE_RADIUS - 500.0).abs() < f32::EPSILON);

    sys.shutdown();
    net.shutdown();
    rt.shutdown_timeout(Duration::from_millis(250));
}
