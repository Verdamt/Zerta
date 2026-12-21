//! Phase 4 Visual Foundation for **ZERTA**: responsive viewport layout solver,
//! SIL OFL-1.1 typography loader, GPU theme visuals, augmented-ui chamfered chrome,
//! slanted 5-tab bar, draggable multi-modal system, and visual HUD skeleton.

#![forbid(unsafe_code)]

pub mod chrome;
pub mod fonts;
pub mod hud;
pub mod layout;
pub mod modals;
pub mod theme_visuals;

pub use chrome::{
    augmented_box_fill_shape, augmented_clip_size, augmented_polygon_points, draw_augmented_box,
    draw_augmented_box_border, draw_dashed_hline, draw_dot_grid_background, draw_module_divider,
    draw_section_header, draw_slanted_tabs, slanted_tab_polygon, AugmentedStyle,
};
pub use fonts::{
    build_font_definitions, font_light, font_main, font_mono, LoadedFontsReport, FAMILY_LIGHT,
    FAMILY_MAIN, FAMILY_MONO,
};
pub use hud::{render_hud, HudState};
pub use layout::{clamp_16x9_window_size, AspectClass, LayoutGeometry, PanelRect, ViewportUnits};
pub use modals::{
    ModalAction, ModalContent, ModalId, ModalInstance, ModalManager, ModalRenderContext,
};
pub use theme_visuals::ResolvedVisualTheme;
