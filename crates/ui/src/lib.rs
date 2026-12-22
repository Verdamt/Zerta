//! Responsive `egui` / `wgpu` visual engine, augmented-ui vector chrome, SIL OFL-1.1 font loader,
//! live terminal cell renderer, 3D WGSL ENCOM Globe, interactive Filesystem & Virtual Keyboard
//! panels, boot choreography, and draggable multi-modal framework for **ZERTA**.

#![forbid(unsafe_code)]

pub mod boot_screen;
pub mod chrome;
pub mod filesystem_view;
pub mod fonts;
pub mod globe;
pub mod hud;
pub mod keyboard_view;
pub mod layout;
mod modal_views;
pub mod modals;
pub mod terminal_view;
pub mod theme_visuals;

pub use boot_screen::{BootChoreography, BootStage};
pub use chrome::{
    augmented_box_fill_shape, augmented_clip_size, augmented_polygon_points, draw_augmented_box,
    draw_augmented_box_border, draw_dashed_hline, draw_dot_grid_background, draw_module_divider,
    draw_section_header, draw_slanted_tabs, slanted_tab_polygon, AugmentedStyle, TabBarClick,
};
pub use filesystem_view::{render_filesystem_panel, FilesystemAction, FilesystemViewState};
pub use fonts::{
    build_font_definitions, font_light, font_main, font_mono, LoadedFontsReport, FAMILY_LIGHT,
    FAMILY_MAIN, FAMILY_MONO,
};
pub use globe::{
    init_globe_gpu_resources, map_lat_lon_to_xyz, paint_globe_wgpu, parse_globe_mesh,
    resolve_globe_tile_rgb, GlobeFrameParams, GlobeGpuResources, ParsedGlobeMesh, GLOBE_RADIUS,
};
pub use hud::{render_hud, HudActions, HudState};
pub use keyboard_view::{render_keyboard_panel, KeyboardAction};
pub use layout::{clamp_16x9_window_size, AspectClass, LayoutGeometry, PanelRect, ViewportUnits};
pub use modals::{
    ModalAction, ModalContent, ModalId, ModalInstance, ModalManager, ModalRenderContext,
};
pub use terminal_view::{
    grid_dims_for_rect, measure_cell_metrics, render_terminal_viewport, resolve_term_color,
    TerminalAction, TerminalCellMetrics, TerminalViewState,
};
pub use theme_visuals::ResolvedVisualTheme;
