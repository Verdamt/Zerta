//! Native 3D WGSL ENCOM World View Globe rendered via `egui_wgpu::Callback`.
//!
//! Renders all 3,937 geodesic hexagon/pentagon land tiles from MIT-licensed `assets/globe/grid.json`
//! (15,745 triangles) with ENCOM depth fog, 2-second longitude sweep intro animation,
//! continuous 45-second orbit, 6 constellation satellites, local endpoint marker+pin,
//! and live `ESTABLISHED` remote peer pins. Zero `unsafe` code (`#![forbid(unsafe_code)]`).

use crate::theme_visuals::ResolvedVisualTheme;
use egui::{Color32, PaintCallbackInfo, Rect};
use egui_wgpu::{Callback, CallbackResources, CallbackTrait, RenderState, ScreenDescriptor};
use glam::camera::rh::{proj::directx::perspective as wgpu_perspective, view::look_at_mat4};
use glam::Vec3;
use serde::Deserialize;
use std::f32::consts::TAU;
use std::sync::Arc;
use wgpu::util::DeviceExt;
use zerta_network_monitor::{GeoCoord, PeerGeo};

/// Embedded MIT-licensed ENCOM Globe geodesic tile dataset (3,937 tiles).
const GLOBE_GRID_JSON: &str = include_str!("../../../assets/globe/grid.json");

/// Sphere radius matching `encom-globe.js` (`R = 500.0`).
pub const GLOBE_RADIUS: f32 = 500.0;
/// Perspective camera distance matching `encom-globe.js` (`1700.0 / 1.1`).
const CAMERA_DISTANCE: f32 = 1700.0 / 1.1;
/// Vertical camera viewing elevation angle in radians (`0.630 rad`).
const VIEW_ANGLE_RAD: f32 = 0.630;
/// Full orbital rotation period in seconds (`45s`).
const ORBIT_PERIOD_SECS: f32 = 45.0;
/// Intro sweep duration in milliseconds (`2000ms`).
const INTRO_DURATION_MS: f32 = 2000.0;
/// Maximum dynamic overlay line vertices (`60 intro arcs + 6 satellites + 64 peer pins`).
const MAX_OVERLAY_VERTICES: usize = 2048;

/// WGSL shader for the 3,937 ENCOM hex/pent land tiles with 2s intro longitude drop-in and depth fog.
const GLOBE_TILE_WGSL: &str = r#"
struct Uniforms {
    mvp: mat4x4<f32>,
    view: mat4x4<f32>,
    base_color: vec4<f32>,   // rgb = base tile color, a = global_alpha (1.0 online / 0.3 offline)
    fog_color: vec4<f32>,    // rgb = light_black fog color, a = current_time_ms
    params: vec4<f32>,       // x = camera_distance, y = intro_duration_ms, z = unused, w = unused
};

@group(0) @binding(0)
var<uniform> u: Uniforms;

struct VertexIn {
    @location(0) pos: vec3<f32>,
    @location(1) shade: f32,
    @location(2) lng: f32,
};

struct VertexOut {
    @builtin(position) clip_pos: vec4<f32>,
    @location(0) color: vec4<f32>,
    @location(1) view_depth: f32,
};

@vertex
fn vs_main(v: VertexIn) -> VertexOut {
    let t = u.fog_color.a;
    let intro_dur = u.params.y;
    let intro_start = ((v.lng + 180.0) / 360.0) * (intro_dur * 0.875);

    var pos = v.pos;
    var intro_alpha = 1.0;

    if (t < intro_dur) {
        if (t < intro_start) {
            intro_alpha = 0.0;
        } else {
            let dt = t - intro_start;
            let drop_dur = 200.0;
            if (dt < drop_dur) {
                let frac = 1.0 - (dt / drop_dur);
                pos = v.pos * (1.0 + 0.10 * frac);
                intro_alpha = mix(0.30, 1.0, dt / drop_dur);
            }
        }
    }

    let world_pos = vec4<f32>(pos, 1.0);
    let view_pos = u.view * world_pos;

    var out: VertexOut;
    out.clip_pos = u.mvp * world_pos;
    out.color = vec4<f32>(u.base_color.rgb * v.shade, intro_alpha * u.base_color.a);
    out.view_depth = -view_pos.z;
    return out;
}

@fragment
fn fs_main(in: VertexOut) -> @location(0) vec4<f32> {
    if (in.color.a <= 0.005) {
        discard;
    }
    let cam_dist = u.params.x;
    let fog = smoothstep(cam_dist - 120.0, cam_dist + 340.0, in.view_depth);
    let rgb = mix(in.color.rgb, u.fog_color.rgb, fog * 0.88);
    let alpha = in.color.a * mix(1.0, 0.18, fog);
    return vec4<f32>(rgb, alpha);
}
"#;

/// WGSL shader for overlay vectors (intro sweep arcs, 6 constellation satellites, endpoint & peer pins).
const GLOBE_OVERLAY_WGSL: &str = r#"
struct Uniforms {
    mvp: mat4x4<f32>,
    view: mat4x4<f32>,
    base_color: vec4<f32>,
    fog_color: vec4<f32>,
    params: vec4<f32>,
};

@group(0) @binding(0)
var<uniform> u: Uniforms;

struct OverlayIn {
    @location(0) pos: vec3<f32>,
    @location(1) color: vec4<f32>,
};

struct OverlayOut {
    @builtin(position) clip_pos: vec4<f32>,
    @location(0) color: vec4<f32>,
    @location(1) view_depth: f32,
};

@vertex
fn vs_overlay(v: OverlayIn) -> OverlayOut {
    let world_pos = vec4<f32>(v.pos, 1.0);
    let view_pos = u.view * world_pos;

    var out: OverlayOut;
    out.clip_pos = u.mvp * world_pos;
    out.color = vec4<f32>(v.color.rgb, v.color.a * u.base_color.a);
    out.view_depth = -view_pos.z;
    return out;
}

@fragment
fn fs_overlay(in: OverlayOut) -> @location(0) vec4<f32> {
    if (in.color.a <= 0.005) {
        discard;
    }
    let cam_dist = u.params.x;
    let fog = smoothstep(cam_dist - 80.0, cam_dist + 420.0, in.view_depth);
    let rgb = mix(in.color.rgb, u.fog_color.rgb, fog * 0.72);
    let alpha = in.color.a * mix(1.0, 0.25, fog);
    return vec4<f32>(rgb, alpha);
}
"#;

#[derive(Deserialize)]
struct RawGridFile {
    tiles: Vec<RawTile>,
}

#[derive(Deserialize)]
struct RawTile {
    #[allow(dead_code)]
    lat: f32,
    lon: f32,
    b: Vec<RawPoint>,
}

#[derive(Deserialize)]
struct RawPoint {
    x: f32,
    y: f32,
    z: f32,
}

/// Parsed CPU-side ENCOM Globe tile mesh statistics and packed vertices (`[x, y, z, shade, lng]`).
#[derive(Debug)]
pub struct ParsedGlobeMesh {
    pub tile_count: usize,
    pub triangle_count: usize,
    /// Packed `5 × f32` per vertex (`pos.xyz`, deterministic shade jitter, `lon` degrees).
    pub vertices: Vec<[f32; 5]>,
}

/// Parses `assets/globe/grid.json` into fan-triangulated land-tile vertices.
pub fn parse_globe_mesh() -> Result<ParsedGlobeMesh, serde_json::Error> {
    let raw: RawGridFile = serde_json::from_str(GLOBE_GRID_JSON)?;
    let tile_count = raw.tiles.len();
    let mut vertices: Vec<[f32; 5]> = Vec::with_capacity(tile_count * 12);
    let mut triangle_count: usize = 0;

    // Deterministic LCG shade variation matching `pusherColor.hueSet().shade(...)`
    let mut seed: u64 = 0x5A45_5254_415F_474C;
    for tile in &raw.tiles {
        if tile.b.len() < 3 {
            continue;
        }
        seed = seed
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1_442_695_040_888_963_407);
        let rand01 = ((seed >> 33) as f32) / (u32::MAX as f32);
        let shade = 0.68 + rand01 * 0.36;

        let p0 = &tile.b[0];
        let mut push_tri = |a: &RawPoint, b: &RawPoint, c: &RawPoint| {
            vertices.push([a.x, a.y, a.z, shade, tile.lon]);
            vertices.push([b.x, b.y, b.z, shade, tile.lon]);
            vertices.push([c.x, c.y, c.z, shade, tile.lon]);
            triangle_count += 1;
        };

        for idx in 1..(tile.b.len() - 1) {
            push_tri(p0, &tile.b[idx], &tile.b[idx + 1]);
        }
    }

    Ok(ParsedGlobeMesh {
        tile_count,
        triangle_count,
        vertices,
    })
}

/// Converts geographic `(lat, lon)` degrees at `radius` into ENCOM Globe 3D world coordinates
/// matching `encom-globe.js::utils.mapPoint`.
#[must_use]
pub fn map_lat_lon_to_xyz(lat_deg: f64, lon_deg: f64, radius: f32) -> Vec3 {
    let phi = ((90.0 - lat_deg) as f32).to_radians();
    let theta = ((180.0 - lon_deg) as f32).to_radians();
    let sin_phi = phi.sin();
    Vec3::new(
        radius * sin_phi * theta.cos(),
        radius * phi.cos(),
        radius * sin_phi * theta.sin(),
    )
}

/// Persistent GPU pipelines and vertex buffers stored inside `egui_wgpu::CallbackResources`.
pub struct GlobeGpuResources {
    tile_pipeline: wgpu::RenderPipeline,
    overlay_pipeline: wgpu::RenderPipeline,
    tile_vertex_buffer: wgpu::Buffer,
    tile_vertex_count: u32,
    overlay_vertex_buffer: wgpu::Buffer,
    overlay_vertex_count: u32,
    uniform_buffer: wgpu::Buffer,
    bind_group: wgpu::BindGroup,
}

impl std::fmt::Debug for GlobeGpuResources {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("GlobeGpuResources")
            .field("tile_vertex_count", &self.tile_vertex_count)
            .field("overlay_vertex_count", &self.overlay_vertex_count)
            .finish()
    }
}

/// Initializes WGSL pipelines and uploads the static 3,937-tile mesh into GPU memory once at startup.
pub fn init_globe_gpu_resources(render_state: &RenderState) -> bool {
    let mesh = match parse_globe_mesh() {
        Ok(m) => m,
        Err(err) => {
            tracing::error!(error = %err, "Failed to parse embedded assets/globe/grid.json");
            return false;
        }
    };

    let device = &render_state.device;
    let target_format = render_state.target_format;

    let tile_shader = device.create_shader_module(wgpu::ShaderModuleDescriptor {
        label: Some("zerta_globe_tile_shader"),
        source: wgpu::ShaderSource::Wgsl(GLOBE_TILE_WGSL.into()),
    });
    let overlay_shader = device.create_shader_module(wgpu::ShaderModuleDescriptor {
        label: Some("zerta_globe_overlay_shader"),
        source: wgpu::ShaderSource::Wgsl(GLOBE_OVERLAY_WGSL.into()),
    });

    let bind_group_layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
        label: Some("zerta_globe_bgl"),
        entries: &[wgpu::BindGroupLayoutEntry {
            binding: 0,
            visibility: wgpu::ShaderStages::VERTEX_FRAGMENT,
            ty: wgpu::BindingType::Buffer {
                ty: wgpu::BufferBindingType::Uniform,
                has_dynamic_offset: false,
                min_binding_size: None,
            },
            count: None,
        }],
    });

    let uniform_init = [0.0_f32; 44]; // 2×mat4 (32) + 3×vec4 (12) = 44 f32 = 176 bytes
    let uniform_buffer = device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
        label: Some("zerta_globe_uniforms"),
        contents: bytemuck::cast_slice(&uniform_init),
        usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
    });

    let bind_group = device.create_bind_group(&wgpu::BindGroupDescriptor {
        label: Some("zerta_globe_bg"),
        layout: &bind_group_layout,
        entries: &[wgpu::BindGroupEntry {
            binding: 0,
            resource: uniform_buffer.as_entire_binding(),
        }],
    });

    let pipeline_layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
        label: Some("zerta_globe_pipeline_layout"),
        bind_group_layouts: &[Some(&bind_group_layout)],
        immediate_size: 0,
    });

    let color_target = Some(wgpu::ColorTargetState {
        format: target_format,
        blend: Some(wgpu::BlendState::ALPHA_BLENDING),
        write_mask: wgpu::ColorWrites::ALL,
    });

    let tile_vertex_layout = wgpu::VertexBufferLayout {
        array_stride: (5 * std::mem::size_of::<f32>()) as wgpu::BufferAddress,
        step_mode: wgpu::VertexStepMode::Vertex,
        attributes: &[
            wgpu::VertexAttribute {
                format: wgpu::VertexFormat::Float32x3,
                offset: 0,
                shader_location: 0,
            },
            wgpu::VertexAttribute {
                format: wgpu::VertexFormat::Float32,
                offset: (3 * std::mem::size_of::<f32>()) as wgpu::BufferAddress,
                shader_location: 1,
            },
            wgpu::VertexAttribute {
                format: wgpu::VertexFormat::Float32,
                offset: (4 * std::mem::size_of::<f32>()) as wgpu::BufferAddress,
                shader_location: 2,
            },
        ],
    };

    let tile_pipeline = device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
        label: Some("zerta_globe_tile_pipeline"),
        layout: Some(&pipeline_layout),
        vertex: wgpu::VertexState {
            module: &tile_shader,
            entry_point: Some("vs_main"),
            compilation_options: wgpu::PipelineCompilationOptions::default(),
            buffers: &[Some(tile_vertex_layout)],
        },
        fragment: Some(wgpu::FragmentState {
            module: &tile_shader,
            entry_point: Some("fs_main"),
            compilation_options: wgpu::PipelineCompilationOptions::default(),
            targets: std::slice::from_ref(&color_target),
        }),
        primitive: wgpu::PrimitiveState {
            topology: wgpu::PrimitiveTopology::TriangleList,
            strip_index_format: None,
            front_face: wgpu::FrontFace::Ccw,
            cull_mode: None,
            unclipped_depth: false,
            polygon_mode: wgpu::PolygonMode::Fill,
            conservative: false,
        },
        depth_stencil: None,
        multisample: wgpu::MultisampleState::default(),
        multiview_mask: None,
        cache: None,
    });

    let overlay_vertex_layout = wgpu::VertexBufferLayout {
        array_stride: (7 * std::mem::size_of::<f32>()) as wgpu::BufferAddress,
        step_mode: wgpu::VertexStepMode::Vertex,
        attributes: &[
            wgpu::VertexAttribute {
                format: wgpu::VertexFormat::Float32x3,
                offset: 0,
                shader_location: 0,
            },
            wgpu::VertexAttribute {
                format: wgpu::VertexFormat::Float32x4,
                offset: (3 * std::mem::size_of::<f32>()) as wgpu::BufferAddress,
                shader_location: 1,
            },
        ],
    };

    let overlay_pipeline = device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
        label: Some("zerta_globe_overlay_pipeline"),
        layout: Some(&pipeline_layout),
        vertex: wgpu::VertexState {
            module: &overlay_shader,
            entry_point: Some("vs_overlay"),
            compilation_options: wgpu::PipelineCompilationOptions::default(),
            buffers: &[Some(overlay_vertex_layout)],
        },
        fragment: Some(wgpu::FragmentState {
            module: &overlay_shader,
            entry_point: Some("fs_overlay"),
            compilation_options: wgpu::PipelineCompilationOptions::default(),
            targets: &[color_target],
        }),
        primitive: wgpu::PrimitiveState {
            topology: wgpu::PrimitiveTopology::LineList,
            strip_index_format: None,
            front_face: wgpu::FrontFace::Ccw,
            cull_mode: None,
            unclipped_depth: false,
            polygon_mode: wgpu::PolygonMode::Fill,
            conservative: false,
        },
        depth_stencil: None,
        multisample: wgpu::MultisampleState::default(),
        multiview_mask: None,
        cache: None,
    });

    let tile_vertex_buffer = device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
        label: Some("zerta_globe_tile_vbo"),
        contents: bytemuck::cast_slice(&mesh.vertices),
        usage: wgpu::BufferUsages::VERTEX,
    });
    let tile_vertex_count = mesh.vertices.len() as u32;

    let overlay_vertex_buffer = device.create_buffer(&wgpu::BufferDescriptor {
        label: Some("zerta_globe_overlay_vbo"),
        size: (MAX_OVERLAY_VERTICES * 7 * std::mem::size_of::<f32>()) as wgpu::BufferAddress,
        usage: wgpu::BufferUsages::VERTEX | wgpu::BufferUsages::COPY_DST,
        mapped_at_creation: false,
    });

    render_state
        .renderer
        .write()
        .callback_resources
        .insert(GlobeGpuResources {
            tile_pipeline,
            overlay_pipeline,
            tile_vertex_buffer,
            tile_vertex_count,
            overlay_vertex_buffer,
            overlay_vertex_count: 0,
            uniform_buffer,
            bind_group,
        });

    tracing::info!(
        tiles = mesh.tile_count,
        triangles = mesh.triangle_count,
        "Initialized 3D WGSL ENCOM Globe GPU pipeline"
    );
    true
}

/// Per-frame parameters passed into [`GlobePaintCallback`].
#[derive(Debug, Clone)]
pub struct GlobeFrameParams {
    pub elapsed_secs: f32,
    pub online: bool,
    pub tile_base_rgb: [f32; 3],
    pub fog_rgb: [f32; 3],
    pub marker_rgb: [f32; 3],
    pub pin_rgb: [f32; 3],
    pub satellite_rgb: [f32; 3],
    pub endpoint_geo: Option<GeoCoord>,
    pub peers: Arc<[PeerGeo]>,
}

struct GlobePaintCallback {
    params: GlobeFrameParams,
    aspect: f32,
}

impl GlobePaintCallback {
    fn build_uniforms(&self) -> [f32; 44] {
        let orbit_angle = (self.params.elapsed_secs / ORBIT_PERIOD_SECS) * TAU;
        let cam_y = CAMERA_DISTANCE * VIEW_ANGLE_RAD.sin();
        let cam_horiz = CAMERA_DISTANCE * VIEW_ANGLE_RAD.cos();
        let eye = Vec3::new(
            cam_horiz * orbit_angle.sin(),
            cam_y,
            cam_horiz * orbit_angle.cos(),
        );
        let view = look_at_mat4(eye, Vec3::ZERO, Vec3::Y);
        let proj = wgpu_perspective(50.0_f32.to_radians(), self.aspect.max(0.25), 50.0, 4000.0);
        let mvp = proj * view;

        let global_alpha = if self.params.online { 1.0 } else { 0.52 };
        let time_ms = self.params.elapsed_secs * 1000.0;

        let mut raw = [0.0_f32; 44];
        raw[0..16].copy_from_slice(&mvp.to_cols_array());
        raw[16..32].copy_from_slice(&view.to_cols_array());
        raw[32..36].copy_from_slice(&[
            self.params.tile_base_rgb[0],
            self.params.tile_base_rgb[1],
            self.params.tile_base_rgb[2],
            global_alpha,
        ]);
        raw[36..40].copy_from_slice(&[
            self.params.fog_rgb[0],
            self.params.fog_rgb[1],
            self.params.fog_rgb[2],
            time_ms,
        ]);
        raw[40..44].copy_from_slice(&[CAMERA_DISTANCE, INTRO_DURATION_MS, 0.0, 0.0]);
        raw
    }

    fn build_overlay_vertices(&self) -> Vec<[f32; 7]> {
        let mut verts: Vec<[f32; 7]> = Vec::with_capacity(512);
        let mut push_seg = |a: Vec3, b: Vec3, rgb: [f32; 3], alpha: f32| {
            if verts.len() + 2 <= MAX_OVERLAY_VERTICES {
                verts.push([a.x, a.y, a.z, rgb[0], rgb[1], rgb[2], alpha]);
                verts.push([b.x, b.y, b.z, rgb[0], rgb[1], rgb[2], alpha]);
            }
        };

        let t = self.params.elapsed_secs;
        let time_ms = t * 1000.0;

        // 1. 2-second intro sweep lines (60 orbital meridian arcs rotating during intro)
        if time_ms < INTRO_DURATION_MS {
            let fade = 1.0 - (time_ms / INTRO_DURATION_MS);
            let sweep_lon = (time_ms / INTRO_DURATION_MS) * 360.0 - 180.0;
            for i in 0..60 {
                let lon = sweep_lon + (i as f32) * 6.0;
                let lat0 = -70.0 + ((i * 29) % 120) as f32;
                let lat1 = (lat0 + 26.0).min(80.0);
                let p0 = map_lat_lon_to_xyz(f64::from(lat0), f64::from(lon), GLOBE_RADIUS * 1.03);
                let p1 = map_lat_lon_to_xyz(f64::from(lat1), f64::from(lon), GLOBE_RADIUS * 1.03);
                push_seg(p0, p1, self.params.marker_rgb, 0.55 * fade);
            }
        }

        // 2. 6 orbiting constellation satellites (`altitudes 1.30..1.70`)
        const SAT_SEEDS: [(f32, f32, f32, f32); 6] = [
            (28.0, 0.0, 1.32, 0.42),
            (-22.0, 60.0, 1.40, -0.36),
            (46.0, 125.0, 1.48, 0.31),
            (-38.0, 190.0, 1.56, -0.28),
            (12.0, 250.0, 1.63, 0.38),
            (-52.0, 315.0, 1.70, -0.33),
        ];
        for (base_lat, base_lon, alt, speed) in SAT_SEEDS {
            let lon = (base_lon + t * speed * 28.0) % 360.0 - 180.0;
            let lat = (base_lat + (t * speed * 1.4).sin() * 14.0).clamp(-78.0, 78.0);
            let center = map_lat_lon_to_xyz(f64::from(lat), f64::from(lon), GLOBE_RADIUS * alt);
            let radial = center.normalize_or_zero();
            let tangent = radial.cross(Vec3::Y).normalize_or_zero();
            let bitangent = radial.cross(tangent).normalize_or_zero();
            let s = 18.0;

            // Crisp diamond + radar cross glyph for each satellite
            let top = center + bitangent * s;
            let bot = center - bitangent * s;
            let right = center + tangent * s;
            let left = center - tangent * s;
            push_seg(top, right, self.params.satellite_rgb, 0.9);
            push_seg(right, bot, self.params.satellite_rgb, 0.9);
            push_seg(bot, left, self.params.satellite_rgb, 0.9);
            push_seg(left, top, self.params.satellite_rgb, 0.9);
            push_seg(
                center - radial * (s * 0.8),
                center + radial * (s * 0.8),
                self.params.satellite_rgb,
                0.65,
            );
        }

        // 3. Local endpoint marker + radial pin (`1.00..1.22 × R`)
        if let Some(ep) = self.params.endpoint_geo {
            let base = map_lat_lon_to_xyz(ep.latitude, ep.longitude, GLOBE_RADIUS);
            let tip = map_lat_lon_to_xyz(ep.latitude, ep.longitude, GLOBE_RADIUS * 1.22);
            push_seg(base, tip, self.params.marker_rgb, 1.0);

            // Surface ring around local endpoint
            let n = base.normalize_or_zero();
            let u = n.cross(Vec3::Y).normalize_or_zero();
            let v = n.cross(u).normalize_or_zero();
            let r = 24.0;
            let segs = 12;
            for i in 0..segs {
                let a0 = (i as f32 / segs as f32) * TAU;
                let a1 = ((i + 1) as f32 / segs as f32) * TAU;
                let p0 = base + (u * a0.cos() + v * a0.sin()) * r;
                let p1 = base + (u * a1.cos() + v * a1.sin()) * r;
                push_seg(p0, p1, self.params.marker_rgb, 0.95);
            }
        }

        // 4. Live `ESTABLISHED` remote peer pins (`1.00..1.18 × R`)
        for peer in self.params.peers.iter().take(48) {
            let base = map_lat_lon_to_xyz(peer.coord.latitude, peer.coord.longitude, GLOBE_RADIUS);
            let tip = map_lat_lon_to_xyz(
                peer.coord.latitude,
                peer.coord.longitude,
                GLOBE_RADIUS * 1.18,
            );
            push_seg(base, tip, self.params.pin_rgb, 0.9);

            let n = base.normalize_or_zero();
            let u = n.cross(Vec3::Y).normalize_or_zero();
            let cap_r = 10.0;
            push_seg(tip - u * cap_r, tip + u * cap_r, self.params.pin_rgb, 0.9);
        }

        // Subtle spherical graticule (equator, +/-40° parallels, and 0°/90° meridians)
        // so dark obsidian themes retain a crisp 3D silhouette and visible orbital motion.
        let graticule_segs = 48;
        for &(lat_deg, alpha) in &[(0.0_f32, 0.34_f32), (40.0, 0.18), (-40.0, 0.18)] {
            let lat_rad = lat_deg.to_radians();
            let ring_r = GLOBE_RADIUS * 1.005 * lat_rad.cos();
            let ring_y = GLOBE_RADIUS * 1.005 * lat_rad.sin();
            for i in 0..graticule_segs {
                let a0 = (i as f32 / graticule_segs as f32) * TAU;
                let a1 = ((i + 1) as f32 / graticule_segs as f32) * TAU;
                push_seg(
                    Vec3::new(ring_r * a0.cos(), ring_y, ring_r * a0.sin()),
                    Vec3::new(ring_r * a1.cos(), ring_y, ring_r * a1.sin()),
                    self.params.tile_base_rgb,
                    alpha,
                );
            }
        }
        for &meridian_deg in &[0.0_f32, 90.0_f32] {
            let lon_rad = meridian_deg.to_radians();
            let r = GLOBE_RADIUS * 1.005;
            for i in 0..graticule_segs {
                let a0 = (i as f32 / graticule_segs as f32) * TAU;
                let a1 = ((i + 1) as f32 / graticule_segs as f32) * TAU;
                let p0 = Vec3::new(
                    r * a0.cos() * lon_rad.cos(),
                    r * a0.sin(),
                    r * a0.cos() * lon_rad.sin(),
                );
                let p1 = Vec3::new(
                    r * a1.cos() * lon_rad.cos(),
                    r * a1.sin(),
                    r * a1.cos() * lon_rad.sin(),
                );
                push_seg(p0, p1, self.params.tile_base_rgb, 0.18);
            }
        }

        verts
    }
}

impl CallbackTrait for GlobePaintCallback {
    fn prepare(
        &self,
        _device: &wgpu::Device,
        queue: &wgpu::Queue,
        _screen_descriptor: &ScreenDescriptor,
        _egui_encoder: &mut wgpu::CommandEncoder,
        callback_resources: &mut CallbackResources,
    ) -> Vec<wgpu::CommandBuffer> {
        if let Some(res) = callback_resources.get_mut::<GlobeGpuResources>() {
            let uniforms = self.build_uniforms();
            queue.write_buffer(&res.uniform_buffer, 0, bytemuck::cast_slice(&uniforms));

            let overlay = self.build_overlay_vertices();
            res.overlay_vertex_count = overlay.len() as u32;
            if !overlay.is_empty() {
                queue.write_buffer(
                    &res.overlay_vertex_buffer,
                    0,
                    bytemuck::cast_slice(&overlay),
                );
            }
        }
        Vec::new()
    }

    fn paint(
        &self,
        info: PaintCallbackInfo,
        render_pass: &mut wgpu::RenderPass<'static>,
        callback_resources: &CallbackResources,
    ) {
        let Some(res) = callback_resources.get::<GlobeGpuResources>() else {
            return;
        };
        let vp = info.viewport_in_pixels();
        if vp.width_px <= 0 || vp.height_px <= 0 {
            return;
        }
        let clip = info.clip_rect_in_pixels();
        if clip.width_px <= 0 || clip.height_px <= 0 {
            return;
        }

        let Some((sx, sy, sw, sh)) = clamp_scissor_rect(
            clip.left_px,
            clip.top_px,
            clip.width_px,
            clip.height_px,
            info.screen_size_px,
        ) else {
            return;
        };

        // Clamp viewport inside render target bounds to avoid wgpu OpenGL/Vulkan validation drops
        let max_w = info.screen_size_px[0] as f32;
        let max_h = info.screen_size_px[1] as f32;
        let vx = (vp.left_px as f32).clamp(0.0, (max_w - 1.0).max(0.0));
        let vy = (vp.top_px as f32).clamp(0.0, (max_h - 1.0).max(0.0));
        let vw = (vp.width_px as f32).min(max_w - vx);
        let vh = (vp.height_px as f32).min(max_h - vy);
        if vw < 1.0 || vh < 1.0 {
            return;
        }

        render_pass.set_viewport(vx, vy, vw, vh, 0.0, 1.0);
        render_pass.set_scissor_rect(sx, sy, sw, sh);

        // Pass 1: 3,937 hex/pent land tiles
        render_pass.set_pipeline(&res.tile_pipeline);
        render_pass.set_bind_group(0, &res.bind_group, &[]);
        render_pass.set_vertex_buffer(0, res.tile_vertex_buffer.slice(..));
        render_pass.draw(0..res.tile_vertex_count, 0..1);

        // Pass 2: Intro sweep lines, 6 constellation satellites, endpoint & peer pins
        if res.overlay_vertex_count > 0 {
            render_pass.set_pipeline(&res.overlay_pipeline);
            render_pass.set_bind_group(0, &res.bind_group, &[]);
            render_pass.set_vertex_buffer(0, res.overlay_vertex_buffer.slice(..));
            render_pass.draw(0..res.overlay_vertex_count, 0..1);
        }
    }
}

/// Clamps a pixel-space scissor rectangle strictly inside `screen_size_px` so fractional HiDPI
/// rounding can never overflow the render target and cause `wgpu` validation to drop the draw pass.
#[must_use]
pub fn clamp_scissor_rect(
    left_px: i32,
    top_px: i32,
    width_px: i32,
    height_px: i32,
    screen_size_px: [u32; 2],
) -> Option<(u32, u32, u32, u32)> {
    if width_px <= 0 || height_px <= 0 || screen_size_px[0] == 0 || screen_size_px[1] == 0 {
        return None;
    }
    let max_x = i64::from(screen_size_px[0]);
    let max_y = i64::from(screen_size_px[1]);
    let x0 = i64::from(left_px).clamp(0, max_x);
    let y0 = i64::from(top_px).clamp(0, max_y);
    let x1 = (i64::from(left_px) + i64::from(width_px)).clamp(0, max_x);
    let y1 = (i64::from(top_px) + i64::from(height_px)).clamp(0, max_y);
    let w = x1 - x0;
    let h = y1 - y0;
    if w <= 0 || h <= 0 {
        return None;
    }
    Some((x0 as u32, y0 as u32, w as u32, h as u32))
}

/// Resolves theme tile color cleanly: whenever `theme.globe_base` is dark (such as all
/// VERDAMT Obsidian dark themes whose base luma sits around `0.08–0.13` near the panel surface),
/// blends strongly toward `theme.accent` so the 3,937 land tiles remain unmistakably legible.
#[must_use]
pub fn resolve_globe_tile_rgb(theme: &ResolvedVisualTheme) -> [f32; 3] {
    let base = c32_to_rgb_f32(theme.globe_base);
    let accent = c32_to_rgb_f32(theme.accent);
    let luma = base[0] * 0.299 + base[1] * 0.587 + base[2] * 0.114;
    if luma < 0.28 {
        [
            (base[0] * 0.22 + accent[0] * 0.72).min(1.0),
            (base[1] * 0.22 + accent[1] * 0.72).min(1.0),
            (base[2] * 0.22 + accent[2] * 0.72).min(1.0),
        ]
    } else {
        base
    }
}

#[must_use]
fn c32_to_rgb_f32(c: Color32) -> [f32; 3] {
    [
        f32::from(c.r()) / 255.0,
        f32::from(c.g()) / 255.0,
        f32::from(c.b()) / 255.0,
    ]
}

/// Schedules the native 3D WGSL ENCOM Globe render callback inside `rect`.
pub fn paint_globe_wgpu(
    painter: &egui::Painter,
    rect: Rect,
    theme: &ResolvedVisualTheme,
    elapsed_secs: f32,
    online: bool,
    endpoint_geo: Option<GeoCoord>,
    peers: &[PeerGeo],
) {
    if rect.width() < 8.0 || rect.height() < 8.0 {
        return;
    }

    let params = GlobeFrameParams {
        elapsed_secs,
        online,
        tile_base_rgb: resolve_globe_tile_rgb(theme),
        fog_rgb: c32_to_rgb_f32(theme.light_black),
        marker_rgb: c32_to_rgb_f32(theme.globe_marker),
        pin_rgb: c32_to_rgb_f32(theme.globe_pin),
        satellite_rgb: c32_to_rgb_f32(theme.globe_satellite),
        endpoint_geo,
        peers: Arc::from(peers),
    };

    let aspect = (rect.width() / rect.height().max(1.0)).clamp(0.5, 2.0);
    painter.add(Callback::new_paint_callback(
        rect,
        GlobePaintCallback { params, aspect },
    ));
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used)]
mod tests {
    use super::*;

    #[test]
    fn parses_embedded_encom_grid_json_with_3937_tiles_and_15745_triangles() {
        let mesh = parse_globe_mesh().unwrap();
        assert_eq!(mesh.tile_count, 3_937);
        assert_eq!(mesh.triangle_count, 15_745);
        assert_eq!(mesh.vertices.len(), 15_745 * 3);

        // Verify vertices lie on the R=500 sphere and shades are bounded
        for v in mesh.vertices.iter().step_by(97) {
            let r = Vec3::new(v[0], v[1], v[2]).length();
            assert!((r - GLOBE_RADIUS).abs() < 15.0, "unexpected radius {r}");
            assert!((0.65..=1.10).contains(&v[3]));
            assert!((-180.1..=180.1).contains(&v[4]));
        }
    }

    #[test]
    fn maps_lat_lon_coordinates_onto_sphere_surface() {
        let north_pole = map_lat_lon_to_xyz(90.0, 0.0, GLOBE_RADIUS);
        assert!((north_pole.y - GLOBE_RADIUS).abs() < 1e-3);
        assert!(north_pole.x.abs() < 1e-3 && north_pole.z.abs() < 1e-3);

        let eq = map_lat_lon_to_xyz(0.0, 0.0, GLOBE_RADIUS);
        assert!((eq.length() - GLOBE_RADIUS).abs() < 1e-2);
        assert!(eq.y.abs() < 1e-2);
    }

    #[test]
    fn resolve_globe_tile_rgb_guarantees_visible_contrast_across_all_curated_themes() {
        for name in zerta_configuration::list_builtin_themes() {
            let theme = zerta_configuration::load_builtin_theme(name).unwrap();
            let resolved = ResolvedVisualTheme::from_theme(&theme).unwrap();
            let tile = resolve_globe_tile_rgb(&resolved);
            let bg = c32_to_rgb_f32(resolved.light_black);
            let tile_luma = tile[0] * 0.299 + tile[1] * 0.587 + tile[2] * 0.114;
            let bg_luma = bg[0] * 0.299 + bg[1] * 0.587 + bg[2] * 0.114;
            assert!(
                tile_luma >= 0.30,
                "theme `{name}` globe tiles too dim to see (luma={tile_luma:.3})"
            );
            assert!(
                tile_luma - bg_luma >= 0.25,
                "theme `{name}` globe tiles lack separation from panel surface (delta={:.3})",
                tile_luma - bg_luma
            );
        }
    }

    #[test]
    fn clamps_scissor_rect_within_screen_bounds_for_hidpi_safety() {
        assert_eq!(
            clamp_scissor_rect(100, 50, 300, 200, [1920, 1080]),
            Some((100, 50, 300, 200))
        );
        // Fractional HiDPI rounding 1px past right/bottom edge must clamp cleanly
        assert_eq!(
            clamp_scissor_rect(1800, 1000, 125, 85, [1920, 1080]),
            Some((1800, 1000, 120, 80))
        );
        // Negative origin clamps to 0 and trims width
        assert_eq!(
            clamp_scissor_rect(-10, -5, 50, 30, [1920, 1080]),
            Some((0, 0, 40, 25))
        );
        // Fully out of bounds returns None
        assert_eq!(clamp_scissor_rect(2000, 0, 100, 100, [1920, 1080]), None);
        assert_eq!(clamp_scissor_rect(0, 0, 0, 100, [1920, 1080]), None);
    }
}
