//! Responsive `egui` / `wgpu` visual engine for **ZERTA**:
//! - VERDAMT Obsidian precision-instrument chrome & 5 curated themes
//! - `Zerta Command` & `Zen` declarative layouts with collapsible Inspector Rail
//! - SIL OFL-1.1 typography loader (Saira + Fira Mono + Fira Code)
//! - Live 5-tab terminal cell renderer (`alacritty_terminal`)
//! - On-demand 3D WGSL Obsidian Globe
//! - Interactive CWD Filesystem Explorer & safe file viewers
//! - Sub-second VERDAMT Obsidian boot choreography & `Ctrl+Shift+P` Command Palette

#![forbid(unsafe_code)]

pub mod boot_screen;
pub mod chrome;
pub mod filesystem_view;
pub mod fonts;
pub mod globe;
pub mod hud;
pub mod layout;
mod modal_views;
pub mod modals;
pub mod terminal_view;
pub mod theme_visuals;

pub use boot_screen::{BootChoreography, BootStage};
pub use chrome::{
    augmented_box_fill_shape, augmented_clip_size, augmented_polygon_points, draw_augmented_box,
    draw_augmented_box_border, draw_corner_brackets, draw_dashed_hline, draw_dot_grid_background,
    draw_module_divider, draw_obsidian_background, draw_precision_modal_frame,
    draw_precision_panel, draw_section_header, draw_slanted_tabs, draw_top_pill_tabs,
    slanted_tab_polygon, AugmentedStyle, TabBarClick,
};
pub use filesystem_view::{render_filesystem_panel, FilesystemAction, FilesystemViewState};
pub use fonts::{
    build_font_definitions, build_font_definitions_with_override, font_light, font_main, font_mono,
    LoadedFontsReport, FAMILY_LIGHT, FAMILY_MAIN, FAMILY_MONO,
};
pub use globe::{
    clamp_scissor_rect, init_globe_gpu_resources, map_lat_lon_to_xyz, paint_globe_wgpu,
    parse_globe_mesh, resolve_globe_tile_rgb, GlobeFrameParams, GlobeGpuResources, ParsedGlobeMesh,
    GLOBE_RADIUS,
};
pub use hud::{render_hud, HudActions, HudNotice, HudNoticeSeverity, HudState, InspectorTab};
pub use layout::{clamp_16x9_window_size, AspectClass, LayoutGeometry, PanelRect, ViewportUnits};
pub use modals::{
    filter_command_palette_items, CommandPaletteItem, ModalAction, ModalContent, ModalId,
    ModalInstance, ModalManager, ModalRenderContext,
};
pub use terminal_view::{
    grid_dims_for_rect, measure_cell_metrics, render_terminal_viewport, resolve_term_color,
    shortcut_key_to_egui, snap_to_physical_pixel, TerminalAction, TerminalCellMetrics,
    TerminalViewState,
};
pub use theme_visuals::ResolvedVisualTheme;
