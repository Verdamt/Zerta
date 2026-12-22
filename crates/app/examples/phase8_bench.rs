//! Phase 8 zero-dependency deterministic microbenchmark suite (`TESTING_STRATEGY.md` §5).
//!
//! Measures real workstation timings (mean, p50, p95, p99) for:
//! 1. `icon_match_1000_files` — matching 1,000 filenames against all 1,664 icons / 2,415 rules
//! 2. `terminal_parse_1mb_ansi` — parsing 1 MiB of ANSI/SGR/TrueColor stream in `alacritty_terminal`
//! 3. `ram_440_update` — 440-dot RAM matrix quantization across 10,000 samples
//! 4. `color_filter_16` — full 16-slot ANSI `colorFilter` pipeline resolution
//! 5. `layout_solver_matrix` — solving all 6 layout presets across 6 viewport resolutions
//! 6. `globe_mesh_parse` — parsing all 3,937 ENCOM hex/pent tiles (15,745 triangles)
//! 7. `fuzzy_search_1000_entries` — prefix-prioritized fuzzy search over 1,000 directory entries

#![forbid(unsafe_code)]
#![allow(clippy::unwrap_used, clippy::expect_used)]

use std::collections::BTreeMap;
use std::hint::black_box;
use std::path::PathBuf;
use std::time::{Duration, Instant};
use tempfile::tempdir;
use zerta_core::{LayoutPreset, Theme};
use zerta_filesystem::{fuzzy_search_entries, match_filename_icon, FsEntry, FsEntryKind};
use zerta_system_monitor::RamDotDistribution;
use zerta_terminal::{RepaintCallback, SessionSpec, TerminalBackend, TerminalManager};
use zerta_ui::{parse_globe_mesh, LayoutGeometry, ViewportUnits};

struct BenchSummary {
    name: &'static str,
    iterations: usize,
    mean_us: f64,
    p50_us: f64,
    p95_us: f64,
    p99_us: f64,
    extra: String,
}

fn measure<F>(name: &'static str, warmup: usize, iterations: usize, mut f: F) -> BenchSummary
where
    F: FnMut(),
{
    for _ in 0..warmup {
        f();
    }
    let mut samples_ns = Vec::with_capacity(iterations);
    for _ in 0..iterations {
        let start = Instant::now();
        f();
        samples_ns.push(start.elapsed().as_nanos() as f64);
    }
    samples_ns.sort_by(f64::total_cmp);
    let mean_us = (samples_ns.iter().sum::<f64>() / samples_ns.len() as f64) / 1_000.0;
    let pct = |p: f64| -> f64 {
        let idx = ((p * (samples_ns.len().saturating_sub(1)) as f64).round() as usize)
            .min(samples_ns.len().saturating_sub(1));
        samples_ns[idx] / 1_000.0
    };
    BenchSummary {
        name,
        iterations,
        mean_us,
        p50_us: pct(0.50),
        p95_us: pct(0.95),
        p99_us: pct(0.99),
        extra: String::new(),
    }
}

fn main() {
    let mut results = Vec::new();

    // 1. icon_match (1,000 diverse filenames)
    let sample_names = [
        "main.rs",
        "Cargo.toml",
        "Dockerfile",
        "README.md",
        "index.tsx",
        "styles.scss",
        "archive.tar.gz",
        "photo.webp",
        "manual.pdf",
        "audio.flac",
        "video.mp4",
        "Makefile",
        ".gitignore",
        "package.json",
        "schema.sql",
        "script.py",
        "config.yaml",
        "kernel.c",
        "notes.txt",
        "unknown_file_no_ext",
    ];
    let corpus_1000: Vec<String> = (0..1_000)
        .map(|i| {
            let base = sample_names[i % sample_names.len()];
            if i < sample_names.len() {
                base.to_owned()
            } else {
                format!("f{i}_{base}")
            }
        })
        .collect();
    // Prime OnceLock icon matcher before timed iterations
    let _ = black_box(match_filename_icon("Cargo.toml"));
    let mut icon_res = measure("icon_match_1000_files", 5, 50, || {
        let mut matched = 0usize;
        for name in &corpus_1000 {
            if black_box(match_filename_icon(black_box(name))).is_some() {
                matched += 1;
            }
        }
        black_box(matched);
    });
    icon_res.extra = format!("{:.3} us/file (p50)", icon_res.p50_us / 1_000.0);
    results.push(icon_res);

    // 2. terminal_parse_1mb_ansi (1 MiB ANSI + TrueColor + cursor stream)
    let mut ansi_1mb = Vec::with_capacity(1024 * 1024 + 256);
    let line_tpl = b"\x1b[1;38;2;170;207;209m[ZERTA]\x1b[0m \x1b[38;5;208mmetrics\x1b[0m cpu=42.7% mem=1.4GiB net=12.4Mb/s status=OK\r\n";
    while ansi_1mb.len() < 1024 * 1024 {
        ansi_1mb.extend_from_slice(line_tpl);
    }
    let mb_bytes = ansi_1mb.len();
    let tmp = tempdir().unwrap();
    let mut mgr = TerminalManager::new(RepaintCallback::noop());
    mgr.spawn_tab(
        0,
        SessionSpec {
            shell: PathBuf::from("/bin/sh"),
            args: Vec::new(),
            cwd: tmp.path().to_path_buf(),
            env: BTreeMap::new(),
            cols: 120,
            rows: 36,
            welcome_banner: None,
        },
    )
    .unwrap();
    let mut term_res = measure("terminal_parse_1mb_ansi", 2, 15, || {
        mgr.feed_local_output(0, black_box(&ansi_1mb)).unwrap();
    });
    let mib_per_sec = (mb_bytes as f64 / (1024.0 * 1024.0)) / (term_res.p50_us / 1_000_000.0);
    term_res.extra = format!("{mib_per_sec:.1} MiB/s (p50)");
    mgr.close_all();
    results.push(term_res);

    // 3. ram_440_update (10,000 quantizations per batch)
    let mut ram_res = measure("ram_440_update_10k", 10, 100, || {
        let mut acc = 0u64;
        for i in 0..10_000u64 {
            let total = 3_972_844_748u64;
            let active = (i * 397_284) % total;
            let free = (total - active) / 3;
            let avail = total - active;
            let d = RamDotDistribution::from_bytes(
                black_box(total),
                black_box(active),
                black_box(avail),
                black_box(free),
            );
            acc =
                acc.wrapping_add(u64::from(d.active) + u64::from(d.available) + u64::from(d.free));
        }
        black_box(acc);
    });
    ram_res.extra = format!(
        "{:.3} ns/update (p50)",
        (ram_res.p50_us * 1_000.0) / 10_000.0
    );
    results.push(ram_res);

    // 4. color_filter_16 (full 16-slot ANSI palette transform, 100x batch)
    let tron = Theme::default_tron();
    let mut color_res = measure("color_filter_16_x100", 10, 100, || {
        let mut sum = 0u32;
        for _ in 0..100 {
            let pal = black_box(&tron).resolve_ansi_palette().unwrap();
            sum = sum.wrapping_add(u32::from(pal.colors[1].r));
        }
        black_box(sum);
    });
    color_res.extra = format!("{:.2} us/palette (p50)", color_res.p50_us / 100.0);
    results.push(color_res);

    // 5. layout_solver_matrix (6 presets x 6 resolutions = 36 solves per batch)
    let presets = [
        LayoutPreset::Standard,
        LayoutPreset::NoType,
        LayoutPreset::Disrupted,
        LayoutPreset::FullType,
        LayoutPreset::TypeLeft,
        LayoutPreset::Focus,
    ];
    let sizes = [
        (1920.0_f32, 1080.0_f32),
        (1920.0, 1200.0),
        (2560.0, 1080.0),
        (1280.0, 1024.0),
        (1024.0, 768.0),
        (960.0, 540.0),
    ];
    let mut layout_res = measure("layout_solver_36_cases", 10, 200, || {
        let mut width_sum = 0.0_f32;
        for &(w, h) in &sizes {
            let units = ViewportUnits::from_size(black_box(w), black_box(h));
            for &preset in &presets {
                let geom = LayoutGeometry::compute(units, black_box(preset));
                width_sum += geom.main_shell.width;
            }
        }
        black_box(width_sum);
    });
    layout_res.extra = format!("{:.2} us/solve (p50)", layout_res.p50_us / 36.0);
    results.push(layout_res);

    // 6. globe_mesh_parse (3,937 hex/pent tiles -> 15,745 triangles)
    let mut globe_res = measure("globe_mesh_parse_3937_tiles", 2, 15, || {
        let mesh = parse_globe_mesh().unwrap();
        black_box(mesh.triangle_count);
    });
    globe_res.extra = "3,937 tiles / 15,745 tris".to_owned();
    results.push(globe_res);

    // 7. fuzzy_search_1000_entries
    let entries: Vec<FsEntry> = corpus_1000
        .iter()
        .enumerate()
        .map(|(i, name)| FsEntry {
            name: name.clone(),
            path: PathBuf::from(format!("/tmp/{name}")),
            kind: if i % 10 == 0 {
                FsEntryKind::Directory
            } else {
                FsEntryKind::File
            },
            hidden: name.starts_with('.'),
            size_bytes: Some(1024),
            modified_unix_secs: Some(1_700_000_000),
            icon_key: "file".to_owned(),
            type_label: "file".to_owned(),
            special: None,
        })
        .collect();
    let mut fuzzy_res = measure("fuzzy_search_1000_entries", 5, 100, || {
        let hits = fuzzy_search_entries(black_box(&entries), black_box("cargo"), 5);
        black_box(hits.len());
    });
    fuzzy_res.extra = "top-5 over 1,000 entries".to_owned();
    results.push(fuzzy_res);

    println!("ZERTA Phase 8 Microbenchmark Results");
    println!("====================================");
    println!(
        "{:<28} {:>6} {:>11} {:>11} {:>11} {:>11}  Notes",
        "Benchmark", "Iters", "Mean (us)", "p50 (us)", "p95 (us)", "p99 (us)"
    );
    for r in &results {
        println!(
            "{:<28} {:>6} {:>11.2} {:>11.2} {:>11.2} {:>11.2}  {}",
            r.name, r.iterations, r.mean_us, r.p50_us, r.p95_us, r.p99_us, r.extra
        );
    }

    // Also report process RSS from /proc/self/smaps_rollup after running all benchmarks
    if let Ok(smaps) = std::fs::read_to_string("/proc/self/smaps_rollup") {
        println!("\nHeadless Benchmark Process Memory (/proc/self/smaps_rollup):");
        for line in smaps.lines() {
            if line.starts_with("Rss:") || line.starts_with("Pss:") {
                println!("  {line}");
            }
        }
    }
    let _ = Duration::from_secs(0);
}
