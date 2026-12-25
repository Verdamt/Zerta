//! Phase 8 zero-dependency deterministic microbenchmark suite (`TESTING_STRATEGY.md` §5).
//!
//! Measures real workstation timings (mean, p50, p95, p99) for:
//! 1. `icon_match_1000_files` — matching 1,000 filenames against all 1,664 icons / 2,415 rules
//! 2. `terminal_parse_1mb_ansi` — parsing 1 MiB of ANSI/SGR/TrueColor stream in `alacritty_terminal`
//! 3. `ram_440_update` — 440-dot RAM matrix quantization across 10,000 samples
//! 4. `color_filter_16` — full 16-slot ANSI `colorFilter` pipeline resolution
//! 5. `layout_solver_matrix` — solving all 6 layout presets across 6 viewport resolutions
//! 6. `globe_mesh_parse` — parsing all 3,937 ENCOM hex/pent tiles (15,745 triangles)
//! 8. `egui_terminal_frame_120x36` — full headless `egui` terminal layout + tessellation at 1.25× HiDPI
//! 9. `egui_full_hud_1080p_frame` — full 1920×1080 VERDAMT Obsidian `Command` HUD frame build + tessellation

#![forbid(unsafe_code)]
#![allow(clippy::unwrap_used, clippy::expect_used)]

use egui::{CentralPanel, Frame, RawInput, Rect, Vec2};
use std::collections::BTreeMap;
use std::hint::black_box;
use std::path::PathBuf;
use std::time::{Duration, Instant};
use tempfile::tempdir;
use zerta_configuration::{AppConfig, ShortcutsConfig};
use zerta_core::{CursorStyle, LayoutPreset, Theme};
use zerta_filesystem::{fuzzy_search_entries, match_filename_icon, FsEntry, FsEntryKind};
use zerta_network_monitor::NetworkSnapshot;
use zerta_system_monitor::{
    CpuSnapshot, HardwareInfo, MemorySnapshot, ProcessEntry, RamDotDistribution, SystemSnapshot,
};
use zerta_terminal::{RepaintCallback, SessionSpec, TerminalBackend, TerminalManager};
use zerta_ui::{
    build_font_definitions, parse_globe_mesh, render_hud, render_terminal_viewport,
    BootChoreography, HudState, LayoutGeometry, ResolvedVisualTheme, TerminalViewState,
    ViewportUnits,
};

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
    let bench_term_snapshot = mgr.snapshot(0, CursorStyle::Bar).unwrap();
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
    let obsidian = Theme::default_verdamt_obsidian();
    let mut color_res = measure("color_filter_16_x100", 10, 100, || {
        let mut sum = 0u32;
        for _ in 0..100 {
            let pal = black_box(&obsidian).resolve_ansi_palette().unwrap();
            sum = sum.wrapping_add(u32::from(pal.colors[1].r));
        }
        black_box(sum);
    });
    color_res.extra = format!("{:.2} us/palette (p50)", color_res.p50_us / 100.0);
    results.push(color_res);

    // 5. layout_solver_matrix (2 presets x 2 rail states x 6 resolutions = 24 solves per batch)
    let presets = [LayoutPreset::Command, LayoutPreset::Zen];
    let sizes = [
        (1920.0_f32, 1080.0_f32),
        (1920.0, 1200.0),
        (2560.0, 1080.0),
        (1280.0, 1024.0),
        (1024.0, 768.0),
        (960.0, 540.0),
    ];
    let mut layout_res = measure("layout_solver_24_cases", 10, 200, || {
        let mut width_sum = 0.0_f32;
        for &(w, h) in &sizes {
            let units = ViewportUnits::from_size(black_box(w), black_box(h));
            for &preset in &presets {
                for collapsed in [false, true] {
                    let geom = LayoutGeometry::compute(units, black_box(preset), collapsed);
                    width_sum += geom.main_shell.width;
                }
            }
        }
        black_box(width_sum);
    });
    layout_res.extra = format!("{:.2} us/solve (p50)", layout_res.p50_us / 24.0);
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

    // 8. egui_terminal_frame_120x36 (headless CPU render + tessellation at 1.25× fractional HiDPI)
    let visual_theme = ResolvedVisualTheme::from_theme(&obsidian).unwrap();
    let (font_defs, _) = build_font_definitions(&obsidian, None);
    let egui_ctx = egui::Context::default();
    egui_ctx.set_fonts(font_defs);
    visual_theme.apply_to_egui(&egui_ctx);
    let shortcuts = ShortcutsConfig::default();
    let mut term_view = TerminalViewState::default();
    let mut frame_clock = 1.0_f64;

    let mut term_render_res = measure("egui_terminal_frame_120x36", 5, 50, || {
        frame_clock += 1.0 / 60.0;
        let mut raw = RawInput {
            screen_rect: Some(Rect::from_min_size(
                egui::Pos2::ZERO,
                Vec2::new(1440.0, 900.0),
            )),
            time: Some(frame_clock),
            ..RawInput::default()
        };
        if let Some(vp) = raw.viewports.get_mut(&egui::ViewportId::ROOT) {
            vp.native_pixels_per_point = Some(1.25);
        }
        let mut term_actions = Vec::new();
        let output = egui_ctx.run_ui(raw, |ui| {
            CentralPanel::default()
                .frame(Frame::NONE.fill(visual_theme.light_black))
                .show(ui, |ui| {
                    let rect = ui.available_rect_before_wrap();
                    render_terminal_viewport(
                        ui,
                        rect,
                        Some(&bench_term_snapshot),
                        &mut term_view,
                        &visual_theme,
                        &shortcuts,
                        15.0,
                        true,
                        &mut term_actions,
                    );
                });
        });
        let meshes = egui_ctx.tessellate(output.shapes, output.pixels_per_point);
        black_box(meshes.len());
    });
    let term_fps = 1_000_000.0 / term_render_res.p50_us.max(1.0);
    term_render_res.extra = format!(
        "{:.2} ms/frame p50 (~{term_fps:.0} CPU FPS, 1.25x HiDPI)",
        term_render_res.p50_us / 1_000.0
    );
    results.push(term_render_res);

    // 9. egui_full_hud_1080p_frame (full 1920×1080 VERDAMT Obsidian Command HUD + tessellation)
    let bench_config = AppConfig::default();
    let mut hud_state = HudState::new(
        "Headless Benchmark [CPU]".to_owned(),
        "UI=saira_medium / saira_light | Terminal=fira_mono".to_owned(),
        "null".to_owned(),
        BootChoreography::new(true, "operator".to_owned()),
        None,
    );
    let bench_sys = SystemSnapshot {
        hardware: HardwareInfo {
            manufacturer: "Generic".to_owned(),
            model: "Workstation".to_owned(),
            chassis: "Laptop".to_owned(),
            cpu_brand: "Quad-Core x86_64".to_owned(),
            logical_cores: 4,
            os_label: "linux".to_owned(),
        },
        uptime_secs: 7_260,
        cpu: CpuSnapshot {
            per_core_load_pct: vec![22.0, 35.0, 18.0, 29.0],
            bank_0_avg_pct: 28,
            bank_1_avg_pct: 23,
            temp_celsius: Some(54.0),
            speed_ghz: 2.1,
            max_speed_ghz: 2.7,
            total_tasks: 148,
        },
        cpu_history: (0..4)
            .map(|c| {
                (0..60)
                    .map(|i| (i as f64 * 0.5, ((i * 7 + c * 13) % 75) as f32))
                    .collect()
            })
            .collect(),
        sample_clock_secs: 30.0,
        memory: MemorySnapshot {
            total_bytes: 4_000_000_000,
            active_bytes: 1_500_000_000,
            available_bytes: 2_500_000_000,
            free_bytes: 900_000_000,
            swap_total_bytes: 4_000_000_000,
            swap_used_bytes: 0,
        },
        processes: (0..5)
            .map(|i| ProcessEntry {
                pid: 1000 + i,
                name: format!("worker-{i}"),
                user: "user".to_owned(),
                cpu_pct: 4.5 - (i as f32 * 0.6),
                mem_pct: 3.2 - (i as f32 * 0.3),
                mem_is_pss: true,
                state: "Run".to_owned(),
                started_unix_secs: 1_700_000_000,
                runtime_secs: 3600,
            })
            .collect(),
        ..SystemSnapshot::default()
    };
    let bench_net = NetworkSnapshot {
        selected_iface: Some("wlan0".to_owned()),
        online: true,
        traffic_history: (0..60)
            .map(|i| (i as f64, (i % 9) as f32 * 0.4, (i % 11) as f32 * 0.8))
            .collect(),
        sample_clock_secs: 60.0,
        ..NetworkSnapshot::default()
    };

    let mut hud_render_res = measure("egui_full_hud_1080p_frame", 5, 40, || {
        frame_clock += 1.0 / 60.0;
        let raw = RawInput {
            screen_rect: Some(Rect::from_min_size(
                egui::Pos2::ZERO,
                Vec2::new(1920.0, 1080.0),
            )),
            time: Some(frame_clock),
            ..RawInput::default()
        };
        let output = egui_ctx.run_ui(raw, |ui| {
            CentralPanel::default()
                .frame(Frame::NONE.fill(visual_theme.light_black))
                .show(ui, |ui| {
                    let actions = render_hud(
                        ui,
                        &mut hud_state,
                        &visual_theme,
                        &bench_config,
                        &shortcuts,
                        Some(&bench_term_snapshot),
                        &bench_sys,
                        &bench_net,
                    );
                    black_box(actions.terminal_actions.len());
                });
        });
        let meshes = egui_ctx.tessellate(output.shapes, output.pixels_per_point);
        black_box(meshes.len());
    });
    let hud_fps = 1_000_000.0 / hud_render_res.p50_us.max(1.0);
    hud_render_res.extra = format!(
        "{:.2} ms/frame p50 (~{hud_fps:.0} CPU FPS vs 16.67ms budget)",
        hud_render_res.p50_us / 1_000.0
    );
    results.push(hud_render_res);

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
