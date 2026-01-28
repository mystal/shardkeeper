//! TUI Panels Plugin - bevy_tui_texture panel rendering
//!
//! Renders ratatui widgets as GPU textures positioned around the game viewport:
//! - Status bar (top)
//! - Info panel (right)
//! - Hints bar (bottom)
//! - Overlays (centered, when active)
//!
//! Uses Bevy UI flexbox layout for proper positioning.

use std::sync::Arc;

use bevy::prelude::*;
use bevy::render::renderer::{RenderDevice, RenderQueue};
use bevy::ui::{AlignItems, FlexDirection, JustifyContent, Overflow, PositionType, Val};
use bevy::window::PrimaryWindow;
use bevy_tui_texture::fonts::{Font, Fonts};
use bevy_tui_texture::prelude::TerminalSystemSet;
use bevy_tui_texture::setup::SimpleTerminal2D;
use ratatui::style::{Color, Style};
use ratatui::widgets::Block;
use crate::state::GameState;
use crate::ui::layout::{render_hints_bar_to_frame, render_info_panel_to_frame, render_status_bar_to_frame};
use crate::ui::overlays::{render_command_palette_to_frame, render_inventory_overlay_to_frame, render_stats_overlay_to_frame};

/// Plugin for TUI panel rendering via bevy_tui_texture
pub struct TuiPanelsPlugin;

impl Plugin for TuiPanelsPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<TuiLayout>()
            .add_systems(Startup, setup_tui_panels.after(super::setup))
            // Use TerminalSystemSet::Render to ensure proper system ordering
            .add_systems(Update, render_tui_panels.in_set(TerminalSystemSet::Render));
    }
}

/// Layout configuration for TUI panels
#[derive(Resource)]
pub struct TuiLayout {
    pub status_bar_height: u16,   // rows
    pub hints_bar_height: u16,    // rows
    pub info_panel_width: u16,    // cols
    pub char_width: f32,          // approximate pixel width per char
    pub char_height: f32,         // approximate pixel height per char
}

impl Default for TuiLayout {
    fn default() -> Self {
        use crate::ui::layout_constants::*;
        Self {
            status_bar_height: STATUS_BAR_ROWS,
            hints_bar_height: HINTS_BAR_ROWS,
            info_panel_width: INFO_PANEL_COLS,
            char_width: CHAR_WIDTH_PX,
            char_height: CHAR_HEIGHT_PX,
        }
    }
}

/// Calculated panel dimensions (positions handled by flexbox)
struct PanelDimensions {
    status_bar_cols: u16,
    info_panel_rows: u16,
    hints_bar_cols: u16,
    // Exact pixel dimensions for flexbox containers (match terminal textures)
    status_width_px: f32,
    status_height_px: f32,
    hints_width_px: f32,
    hints_height_px: f32,
    info_width_px: f32,
    info_height_px: f32,
    // Overlay dimensions
    overlay_cols: u16,
    overlay_rows: u16,
    overlay_width_px: f32,
    overlay_height_px: f32,
}

/// Calculate panel dimensions based on window dimensions using actual font metrics
fn calculate_dimensions(width: f32, height: f32, layout: &TuiLayout) -> PanelDimensions {
    let char_w = layout.char_width;
    let char_h = layout.char_height;

    // Calculate column/row counts based on actual font dimensions
    let full_cols = (width / char_w) as u16;
    let status_h = layout.status_bar_height as f32 * char_h;
    let hints_h = layout.hints_bar_height as f32 * char_h;
    let middle_height = height - status_h - hints_h;
    let info_rows = (middle_height / char_h) as u16;

    // Calculate exact pixel dimensions that match terminal textures
    let status_width_px = full_cols as f32 * char_w;
    let hints_width_px = full_cols as f32 * char_w;
    let info_width_px = layout.info_panel_width as f32 * char_w;
    let info_height_px = info_rows as f32 * char_h;

    // Overlay dimensions
    let overlay_cols: u16 = 60;
    let overlay_rows: u16 = 25;
    let overlay_width_px = overlay_cols as f32 * char_w;
    let overlay_height_px = overlay_rows as f32 * char_h;

    info!(
        "Window: {}x{}, Char: {}x{}, Status: {}cols x {}rows = {}x{}px, Hints: {}x{}px, Info: {}x{}px",
        width, height, char_w, char_h,
        full_cols, layout.status_bar_height, status_width_px, status_h,
        hints_width_px, hints_h,
        info_width_px, info_height_px
    );

    PanelDimensions {
        status_bar_cols: full_cols,
        info_panel_rows: info_rows,
        hints_bar_cols: full_cols,
        status_width_px,
        status_height_px: status_h,
        hints_width_px,
        hints_height_px: hints_h,
        info_width_px,
        info_height_px,
        overlay_cols,
        overlay_rows,
        overlay_width_px,
        overlay_height_px,
    }
}

/// Resource holding font data for TUI rendering
#[derive(Resource)]
pub struct TuiFonts {
    pub fonts: Arc<Fonts>,
}

/// Resource holding all TUI panel terminals
#[derive(Resource)]
pub struct TuiPanels {
    pub status_bar: SimpleTerminal2D,
    pub info_panel: SimpleTerminal2D,
    pub hints_bar: SimpleTerminal2D,
    pub overlay: Option<SimpleTerminal2D>,
    /// Container entity for overlay (for proper despawn)
    pub overlay_container: Option<Entity>,
}

/// Setup TUI panels using Bevy UI flexbox layout
fn setup_tui_panels(
    mut commands: Commands,
    render_device: Res<RenderDevice>,
    render_queue: Res<RenderQueue>,
    mut images: ResMut<Assets<Image>>,
    windows: Query<&Window, With<PrimaryWindow>>,
    mut layout: ResMut<TuiLayout>,
) {
    // Load monospace font
    let font_data = include_bytes!("../../assets/fonts/JetBrainsMono-Regular.ttf");
    let font = Font::new(font_data).expect("Failed to load font");
    let fonts = Arc::new(Fonts::new(font, 16));

    // Use actual font metrics instead of hardcoded values
    layout.char_width = fonts.min_width_px() as f32;
    layout.char_height = fonts.height_px() as f32;
    info!("Font metrics: {}x{} px per char", layout.char_width, layout.char_height);

    // Store fonts as resource
    commands.insert_resource(TuiFonts { fonts: fonts.clone() });

    // Get window dimensions for layout calculations
    let Ok(window) = windows.single() else {
        error!("No primary window found for TUI layout");
        return;
    };
    let dims = calculate_dimensions(window.width(), window.height(), &layout);

    // === CREATE FLEXBOX LAYOUT HIERARCHY ===
    //
    // TUI Root (100% screen, absolute positioned at 0,0, column direction)
    // ├── Status Bar Container (exact terminal width/height, overflow clipped)
    // │   └── status_bar terminal (child)
    // │
    // ├── Middle Row (width: 100%, flex: 1 to fill remaining height, row direction)
    // │   ├── Viewport Spacer (flex: 1, fills game viewport area)
    // │   └── Info Panel Container (exact terminal width/height, overflow clipped)
    // │       └── info_panel terminal (child)
    // │
    // └── Hints Bar Container (exact terminal width/height, overflow clipped)
    //     └── hints_bar terminal (child)

    // Root container (full screen, absolute positioned)
    let ui_root = commands.spawn((
        Node {
            width: Val::Percent(100.0),
            height: Val::Percent(100.0),
            position_type: PositionType::Absolute,
            left: Val::Px(0.0),
            top: Val::Px(0.0),
            flex_direction: FlexDirection::Column,
            ..default()
        },
        Name::new("TUI Root"),
    )).id();

    // Status bar container (top, exact terminal dimensions)
    let status_container = commands.spawn((
        Node {
            width: Val::Px(dims.status_width_px),
            height: Val::Px(dims.status_height_px),
            overflow: Overflow::clip(),
            ..default()
        },
        Name::new("Status Container"),
    )).id();
    commands.entity(status_container).set_parent_in_place(ui_root);

    // Middle row (fills remaining space, row direction)
    let middle_row = commands.spawn((
        Node {
            width: Val::Percent(100.0),
            flex_grow: 1.0,
            flex_direction: FlexDirection::Row,
            ..default()
        },
        Name::new("Middle Row"),
    )).id();
    commands.entity(middle_row).set_parent_in_place(ui_root);

    // Viewport spacer (fills game area - no content, just spacing)
    let viewport_spacer = commands.spawn((
        Node {
            flex_grow: 1.0,
            height: Val::Percent(100.0),
            ..default()
        },
        Name::new("Viewport Spacer"),
    )).id();
    commands.entity(viewport_spacer).set_parent_in_place(middle_row);

    // Info panel container (right side of middle row, exact terminal dimensions)
    let info_container = commands.spawn((
        Node {
            width: Val::Px(dims.info_width_px),
            height: Val::Px(dims.info_height_px),
            overflow: Overflow::clip(),
            ..default()
        },
        Name::new("Info Container"),
    )).id();
    commands.entity(info_container).set_parent_in_place(middle_row);

    // Hints bar container (bottom, exact terminal dimensions)
    let hints_container = commands.spawn((
        Node {
            width: Val::Px(dims.hints_width_px),
            height: Val::Px(dims.hints_height_px),
            overflow: Overflow::clip(),
            ..default()
        },
        Name::new("Hints Container"),
    )).id();
    commands.entity(hints_container).set_parent_in_place(ui_root);

    // === CREATE TERMINALS (position (0,0) - flexbox handles positioning) ===

    // Status bar terminal
    let mut status_bar = SimpleTerminal2D::create_and_spawn(
        dims.status_bar_cols, layout.status_bar_height,
        fonts.clone(),
        (0.0, 0.0),  // Position handled by flexbox
        true, false, false,  // programmatic_glyphs, enable_keyboard, enable_mouse
        &mut commands,
        &render_device,
        &render_queue,
        &mut images,
    ).expect("Failed to create status bar terminal");
    commands.entity(status_bar.entity()).set_parent_in_place(status_container);

    // Pre-fill status bar with background to avoid white flash
    status_bar.draw_and_render(
        &render_device,
        &render_queue,
        &mut images,
        |frame| {
            let area = frame.area();
            let bg = Block::default().style(Style::default().bg(Color::Rgb(20, 20, 25)));
            frame.render_widget(bg, area);
        },
    );

    // Info panel terminal
    let mut info_panel = SimpleTerminal2D::create_and_spawn(
        layout.info_panel_width, dims.info_panel_rows,
        fonts.clone(),
        (0.0, 0.0),
        true, false, false,
        &mut commands,
        &render_device,
        &render_queue,
        &mut images,
    ).expect("Failed to create info panel terminal");
    commands.entity(info_panel.entity()).set_parent_in_place(info_container);

    // Pre-fill info panel with background to avoid white flash
    info_panel.draw_and_render(
        &render_device,
        &render_queue,
        &mut images,
        |frame| {
            let area = frame.area();
            let bg = Block::default().style(Style::default().bg(Color::Rgb(20, 20, 25)));
            frame.render_widget(bg, area);
        },
    );

    // Hints bar terminal
    let mut hints_bar = SimpleTerminal2D::create_and_spawn(
        dims.hints_bar_cols, layout.hints_bar_height,
        fonts.clone(),
        (0.0, 0.0),
        true, false, false,
        &mut commands,
        &render_device,
        &render_queue,
        &mut images,
    ).expect("Failed to create hints bar terminal");
    commands.entity(hints_bar.entity()).set_parent_in_place(hints_container);

    // Pre-fill hints bar with background to avoid white flash
    hints_bar.draw_and_render(
        &render_device,
        &render_queue,
        &mut images,
        |frame| {
            let area = frame.area();
            let bg = Block::default().style(Style::default().bg(Color::Rgb(30, 30, 35)));
            frame.render_widget(bg, area);
        },
    );

    commands.insert_resource(TuiPanels {
        status_bar,
        info_panel,
        hints_bar,
        overlay: None,
        overlay_container: None,
    });
}

/// Render TUI panels each frame
fn render_tui_panels(
    mut panels: ResMut<TuiPanels>,
    game_state: Res<GameState>,
    render_device: Res<RenderDevice>,
    render_queue: Res<RenderQueue>,
    mut images: ResMut<Assets<Image>>,
    tui_fonts: Res<TuiFonts>,
    layout: Res<TuiLayout>,
    mut commands: Commands,
    windows: Query<&Window, With<PrimaryWindow>>,
) {
    // Render status bar
    panels.status_bar.draw_and_render(
        &render_device,
        &render_queue,
        &mut images,
        |frame| {
            render_status_bar_to_frame(frame, &game_state);
        },
    );

    // Render info panel
    panels.info_panel.draw_and_render(
        &render_device,
        &render_queue,
        &mut images,
        |frame| {
            render_info_panel_to_frame(frame, &game_state);
        },
    );

    // Render hints bar
    panels.hints_bar.draw_and_render(
        &render_device,
        &render_queue,
        &mut images,
        |frame| {
            render_hints_bar_to_frame(frame, &game_state);
        },
    );

    // Handle overlays
    let needs_overlay = game_state.command_palette_open
        || game_state.inventory_open
        || game_state.stats_panel_open;

    if needs_overlay {
        // Create overlay if needed
        if panels.overlay.is_none() {
            let Ok(window) = windows.single() else { return };
            let dims = calculate_dimensions(window.width(), window.height(), &layout);

            // Create centered overlay container using flexbox
            let overlay_container = commands.spawn((
                Node {
                    width: Val::Percent(100.0),
                    height: Val::Percent(100.0),
                    position_type: PositionType::Absolute,
                    left: Val::Px(0.0),
                    top: Val::Px(0.0),
                    justify_content: JustifyContent::Center,
                    align_items: AlignItems::Center,
                    ..default()
                },
                ZIndex(100),
                Name::new("Overlay Container"),
            )).id();

            // Inner container with exact terminal dimensions and overflow clipping
            let overlay_inner = commands.spawn((
                Node {
                    width: Val::Px(dims.overlay_width_px),
                    height: Val::Px(dims.overlay_height_px),
                    overflow: Overflow::clip(),
                    ..default()
                },
                Name::new("Overlay Inner"),
            )).id();
            commands.entity(overlay_inner).set_parent_in_place(overlay_container);

            let mut overlay = SimpleTerminal2D::create_and_spawn(
                dims.overlay_cols, dims.overlay_rows,
                tui_fonts.fonts.clone(),
                (0.0, 0.0),  // Position handled by flexbox centering
                true, false, false,
                &mut commands,
                &render_device,
                &render_queue,
                &mut images,
            ).expect("Failed to create overlay terminal");

            commands.entity(overlay.entity()).set_parent_in_place(overlay_inner);

            // Pre-fill overlay with background to avoid white flash
            overlay.draw_and_render(
                &render_device,
                &render_queue,
                &mut images,
                |frame| {
                    let area = frame.area();
                    let bg = Block::default().style(Style::default().bg(Color::Rgb(20, 20, 25)));
                    frame.render_widget(bg, area);
                },
            );

            panels.overlay = Some(overlay);
            panels.overlay_container = Some(overlay_container);
        }

        // Render the appropriate overlay
        if let Some(ref mut overlay) = panels.overlay {
            overlay.draw_and_render(
                &render_device,
                &render_queue,
                &mut images,
                |frame| {
                    if game_state.command_palette_open {
                        render_command_palette_to_frame(frame, &game_state);
                    } else if game_state.inventory_open {
                        render_inventory_overlay_to_frame(frame, &game_state);
                    } else if game_state.stats_panel_open {
                        render_stats_overlay_to_frame(frame, &game_state);
                    }
                },
            );
        }
    } else if panels.overlay.is_some() {
        // Despawn overlay container and its children
        if let Some(container) = panels.overlay_container.take() {
            commands.entity(container).despawn();
        }
        // Despawn the overlay terminal entity separately since despawn doesn't cascade
        if let Some(overlay) = panels.overlay.take() {
            commands.entity(overlay.entity()).despawn();
        }
    }
}
