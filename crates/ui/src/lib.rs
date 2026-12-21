//! Responsive viewport layout solver, SIL OFL-1.1 typography loader, GPU theme visuals,
//! augmented-ui chamfered chrome, slanted 5-tab bar, draggable multi-modal system,
//! native live terminal renderer, and visual HUD for **ZERTA**.

#![forbid(unsafe_code)]

pub mod chrome;
pub mod fonts;
pub mod globe;
pub mod hud;
pub mod layout;
pub mod modals;
pub mod terminal_view;
pub mod theme_visuals;

pub use chrome::{
    augmented_box_fill_shape, augmented_clip_size, augmented_polygon_points, draw_augmented_box,
    draw_augmented_box_border, draw_dashed_hline, draw_dot_grid_background, draw_module_divider,
    draw_section_header, draw_slanted_tabs, slanted_tab_polygon, AugmentedStyle, TabBarClick,
};
pub use fonts::{
    build_font_definitions, font_light, font_main, font_mono, LoadedFontsReport, FAMILY_LIGHT,
    FAMILY_MAIN, FAMILY_MONO,
};
pub use globe::{
    init_globe_gpu_resources, map_lat_lon_to_xyz, paint_globe_wgpu, parse_globe_mesh,
    resolve_globe_tile_rgb, GlobeFrameParams, GlobeGpuResources, ParsedGlobeMesh, GLOBE_RADIUS,
};
pub use hud::{render_hud, HudActions, HudState};
pub use layout::{clamp_16x9_window_size, AspectClass, LayoutGeometry, PanelRect, ViewportUnits};
pub use modals::{
    ModalAction, ModalContent, ModalId, ModalInstance, ModalManager, ModalRenderContext,
};
pub use terminal_view::{
    grid_dims_for_rect, measure_cell_metrics, render_terminal_viewport, resolve_term_color,
    TerminalAction, TerminalCellMetrics, TerminalViewState,
};
pub use theme_visuals::ResolvedVisualTheme;
