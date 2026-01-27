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
use bevy::ui::{AlignItems, FlexDirection, JustifyContent, PositionType, Val};
use bevy::window::{PrimaryWindow, WindowResized};
use bevy_tui_texture::fonts::{Font, Fonts};
use bevy_tui_texture::prelude::TerminalSystemSet;
use bevy_tui_texture::setup::SimpleTerminal2D;
use crate::state::GameState;
use crate::ui::layout::{render_hints_bar_to_frame, render_info_panel_to_frame, render_status_bar_to_frame};
use crate::ui::overlays::{render_combat_overlay_to_frame, render_command_palette_to_frame, render_inventory_overlay_to_frame, render_stats_overlay_to_frame};

/// Plugin for TUI panel rendering via bevy_tui_texture
pub struct TuiPanelsPlugin;

impl Plugin for TuiPanelsPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<TuiLayout>()
            .add_systems(Startup, setup_tui_panels.after(super::setup))
            // Handle window resize before recreation and rendering
            .add_systems(Update, handle_window_resize.before(recreate_tui_panels_if_missing))
            .add_systems(Update, recreate_tui_panels_if_missing.before(TerminalSystemSet::Render))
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
        Self {
            status_bar_height: 3,
            hints_bar_height: 2,  // 2 rows for better visibility
            info_panel_width: 25,
            char_width: 8.0,      // JetBrains Mono at 16px
            char_height: 16.0,
        }
    }
}

/// Calculated panel dimensions (positions handled by flexbox)
struct PanelDimensions {
    status_bar_cols: u16,
    info_panel_rows: u16,
    hints_bar_cols: u16,
    // Pixel dimensions for flexbox containers
    status_height_px: f32,
    hints_height_px: f32,
    info_width_px: f32,
    // Overlay dimensions
    overlay_cols: u16,
    overlay_rows: u16,
}

/// Calculate panel dimensions based on window dimensions using actual font metrics
fn calculate_dimensions(width: f32, height: f32, layout: &TuiLayout) -> PanelDimensions {
    let char_w = layout.char_width;
    let char_h = layout.char_height;

    let status_h = layout.status_bar_height as f32 * char_h;
    let hints_h = layout.hints_bar_height as f32 * char_h;
    let info_w = layout.info_panel_width as f32 * char_w;

    // Calculate column/row counts based on actual font dimensions
    // Subtract 1 column as safety buffer to prevent texture overflow
    let full_cols = ((width / char_w) as u16).saturating_sub(1);
    let middle_height = height - status_h - hints_h;
    let info_rows = (middle_height / char_h) as u16;

    PanelDimensions {
        status_bar_cols: full_cols,
        info_panel_rows: info_rows,
        hints_bar_cols: full_cols,
        status_height_px: status_h,
        hints_height_px: hints_h,
        info_width_px: info_w,
        overlay_cols: 60,
        overlay_rows: 25,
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
    /// Root container entity (for cleanup on resize)
    pub root_container: Entity,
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
    // ├── Status Bar Container (width: 100%, height: status_height_px)
    // │   └── status_bar terminal (child)
    // │
    // ├── Middle Row (width: 100%, flex: 1 to fill remaining height, row direction)
    // │   ├── Viewport Spacer (flex: 1, fills game viewport area)
    // │   └── Info Panel Container (width: info_width_px, height: 100%)
    // │       └── info_panel terminal (child)
    // │
    // └── Hints Bar Container (width: 100%, height: hints_height_px)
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

    // Status bar container (top, full width)
    let status_container = commands.spawn((
        Node {
            width: Val::Percent(100.0),
            height: Val::Px(dims.status_height_px),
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

    // Info panel container (right side of middle row)
    let info_container = commands.spawn((
        Node {
            width: Val::Px(dims.info_width_px),
            height: Val::Percent(100.0),
            ..default()
        },
        Name::new("Info Container"),
    )).id();
    commands.entity(info_container).set_parent_in_place(middle_row);

    // Hints bar container (bottom, full width)
    let hints_container = commands.spawn((
        Node {
            width: Val::Percent(100.0),
            height: Val::Px(dims.hints_height_px),
            ..default()
        },
        Name::new("Hints Container"),
    )).id();
    commands.entity(hints_container).set_parent_in_place(ui_root);

    // === CREATE TERMINALS (position (0,0) - flexbox handles positioning) ===

    // Status bar terminal
    let status_bar = SimpleTerminal2D::create_and_spawn(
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

    // Info panel terminal
    let info_panel = SimpleTerminal2D::create_and_spawn(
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

    // Hints bar terminal
    let hints_bar = SimpleTerminal2D::create_and_spawn(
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

    commands.insert_resource(TuiPanels {
        status_bar,
        info_panel,
        hints_bar,
        overlay: None,
        overlay_container: None,
        root_container: ui_root,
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

            let overlay = SimpleTerminal2D::create_and_spawn(
                dims.overlay_cols, dims.overlay_rows,
                tui_fonts.fonts.clone(),
                (0.0, 0.0),  // Position handled by flexbox centering
                true, false, false,
                &mut commands,
                &render_device,
                &render_queue,
                &mut images,
            ).expect("Failed to create overlay terminal");

            commands.entity(overlay.entity()).set_parent_in_place(overlay_container);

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

/// Handle window resize events by recreating TUI panels
fn handle_window_resize(
    mut resize_events: MessageReader<WindowResized>,
    panels: Option<ResMut<TuiPanels>>,
    mut commands: Commands,
    children_query: Query<&Children>,
) {
    // Only process if there are resize events
    let mut resized = false;
    for _event in resize_events.read() {
        resized = true;
    }

    if !resized {
        return;
    }

    // Despawn existing panels if they exist
    if let Some(panels) = panels {
        // Despawn all entities in the TUI hierarchy
        // First despawn terminal entities
        commands.entity(panels.status_bar.entity()).despawn();
        commands.entity(panels.info_panel.entity()).despawn();
        commands.entity(panels.hints_bar.entity()).despawn();

        // Despawn overlay if present
        if let Some(ref overlay) = panels.overlay {
            commands.entity(overlay.entity()).despawn();
        }
        if let Some(container) = panels.overlay_container {
            despawn_with_children(&mut commands, container, &children_query);
        }

        // Despawn root container and its children (containers)
        despawn_with_children(&mut commands, panels.root_container, &children_query);

        // Remove the resource so setup_tui_panels can recreate it
        commands.remove_resource::<TuiPanels>();
    }

    // The setup_tui_panels system will recreate panels next frame
    // since TuiPanels resource will be missing
}

/// Recursively despawn an entity and all its children
fn despawn_with_children(commands: &mut Commands, entity: Entity, children_query: &Query<&Children>) {
    // First despawn all children recursively
    if let Ok(children) = children_query.get(entity) {
        for child in children.iter() {
            despawn_with_children(commands, child, children_query);
        }
    }
    // Then despawn the entity itself
    commands.entity(entity).despawn();
}

/// Recreate TUI panels after resize (runs when TuiPanels resource is missing)
fn recreate_tui_panels_if_missing(
    panels: Option<Res<TuiPanels>>,
    tui_fonts: Option<Res<TuiFonts>>,
    mut commands: Commands,
    render_device: Res<RenderDevice>,
    render_queue: Res<RenderQueue>,
    mut images: ResMut<Assets<Image>>,
    windows: Query<&Window, With<PrimaryWindow>>,
    layout: Res<TuiLayout>,
) {
    // Only run if TuiPanels doesn't exist but TuiFonts does (meaning we've initialized before)
    if panels.is_some() || tui_fonts.is_none() {
        return;
    }

    let fonts = tui_fonts.unwrap().fonts.clone();

    let Ok(window) = windows.single() else {
        return;
    };
    let dims = calculate_dimensions(window.width(), window.height(), &layout);

    // === RECREATE FLEXBOX LAYOUT HIERARCHY ===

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

    let status_container = commands.spawn((
        Node {
            width: Val::Percent(100.0),
            height: Val::Px(dims.status_height_px),
            ..default()
        },
        Name::new("Status Container"),
    )).id();
    commands.entity(status_container).set_parent_in_place(ui_root);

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

    let viewport_spacer = commands.spawn((
        Node {
            flex_grow: 1.0,
            height: Val::Percent(100.0),
            ..default()
        },
        Name::new("Viewport Spacer"),
    )).id();
    commands.entity(viewport_spacer).set_parent_in_place(middle_row);

    let info_container = commands.spawn((
        Node {
            width: Val::Px(dims.info_width_px),
            height: Val::Percent(100.0),
            ..default()
        },
        Name::new("Info Container"),
    )).id();
    commands.entity(info_container).set_parent_in_place(middle_row);

    let hints_container = commands.spawn((
        Node {
            width: Val::Percent(100.0),
            height: Val::Px(dims.hints_height_px),
            ..default()
        },
        Name::new("Hints Container"),
    )).id();
    commands.entity(hints_container).set_parent_in_place(ui_root);

    // === CREATE TERMINALS ===

    let status_bar = SimpleTerminal2D::create_and_spawn(
        dims.status_bar_cols, layout.status_bar_height,
        fonts.clone(),
        (0.0, 0.0),
        true, false, false,
        &mut commands,
        &render_device,
        &render_queue,
        &mut images,
    ).expect("Failed to create status bar terminal");
    commands.entity(status_bar.entity()).set_parent_in_place(status_container);

    let info_panel = SimpleTerminal2D::create_and_spawn(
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

    let hints_bar = SimpleTerminal2D::create_and_spawn(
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

    commands.insert_resource(TuiPanels {
        status_bar,
        info_panel,
        hints_bar,
        overlay: None,
        overlay_container: None,
        root_container: ui_root,
    });

    info!("TUI panels recreated after window resize");
}
