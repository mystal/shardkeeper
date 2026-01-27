//! Tile data structures and map representation

use bevy::prelude::*;
use ratatui::style::Color;

/// A single tile type in the map
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Tile {
    Floor,
    Wall,
    Door,
    Terminal,
    Void,
}

impl Tile {
    /// Get the character to render for this tile
    pub fn glyph(&self) -> char {
        match self {
            Tile::Floor => '·',    // U+00B7 middle dot
            Tile::Wall => '█',     // U+2588 full block
            Tile::Door => '▒',     // U+2592 medium shade
            Tile::Terminal => '◈', // U+25C8 diamond in square
            Tile::Void => ' ',
        }
    }

    /// Get the foreground color for this tile
    pub fn fg_color(&self) -> Color {
        match self {
            Tile::Floor => Color::Rgb(60, 60, 65),
            Tile::Wall => Color::Rgb(120, 120, 130),
            Tile::Door => Color::Rgb(180, 140, 80),
            Tile::Terminal => Color::Rgb(0, 255, 200),
            Tile::Void => Color::Rgb(20, 20, 25),
        }
    }

    /// Get the background color for this tile (if any)
    pub fn bg_color(&self) -> Option<Color> {
        match self {
            Tile::Terminal => Some(Color::Rgb(30, 50, 45)),
            _ => None,
        }
    }

    /// Check if this tile blocks movement
    pub fn is_solid(&self) -> bool {
        matches!(self, Tile::Wall | Tile::Void)
    }

    /// Check if this tile blocks sight
    pub fn is_opaque(&self) -> bool {
        matches!(self, Tile::Wall | Tile::Void)
    }

    /// Get the sprite index from the tilemap for this tile
    /// The monochrome_tilemap.png is 20x20 tiles (16px each with 1px spacing)
    /// Index = row * 20 + col
    pub fn sprite_index(&self) -> u32 {
        match self {
            Tile::Floor => 0,      // Row 0, Col 0 - empty/floor
            Tile::Wall => 9,       // Row 12, Col 17 - solid block
            Tile::Door => 285,     // Row 14, Col 5 - door
            Tile::Terminal => 247, // Row 12, Col 7 - terminal/screen
            Tile::Void => 0,       // Same as floor (transparent)
        }
    }
}

/// The game map containing all tiles
#[derive(Resource, Clone)]
pub struct TileMap {
    pub width: u32,
    pub height: u32,
    tiles: Vec<Tile>,
}

impl Default for TileMap {
    fn default() -> Self {
        Self::demo_map()
    }
}

impl TileMap {
    /// Create a new empty map filled with floor tiles
    pub fn new(width: u32, height: u32) -> Self {
        Self {
            width,
            height,
            tiles: vec![Tile::Floor; (width * height) as usize],
        }
    }

    /// Get the tile at the given position
    pub fn get(&self, x: i32, y: i32) -> Tile {
        if x < 0 || y < 0 || x >= self.width as i32 || y >= self.height as i32 {
            return Tile::Void;
        }
        let idx = (y as u32 * self.width + x as u32) as usize;
        self.tiles.get(idx).copied().unwrap_or(Tile::Void)
    }

    /// Set the tile at the given position
    pub fn set(&mut self, x: i32, y: i32, tile: Tile) {
        if x < 0 || y < 0 || x >= self.width as i32 || y >= self.height as i32 {
            return;
        }
        let idx = (y as u32 * self.width + x as u32) as usize;
        if idx < self.tiles.len() {
            self.tiles[idx] = tile;
        }
    }

    /// Check if a position is passable (not blocked)
    pub fn is_passable(&self, x: i32, y: i32) -> bool {
        !self.get(x, y).is_solid()
    }

    /// Create a demo map for testing
    pub fn demo_map() -> Self {
        let width = 40;
        let height = 20;
        let mut map = Self::new(width, height);

        // Fill borders with walls
        for x in 0..width as i32 {
            map.set(x, 0, Tile::Wall);
            map.set(x, height as i32 - 1, Tile::Wall);
        }
        for y in 0..height as i32 {
            map.set(0, y, Tile::Wall);
            map.set(width as i32 - 1, y, Tile::Wall);
        }

        // Add some internal walls (a room)
        for x in 10..20 {
            map.set(x, 5, Tile::Wall);
            map.set(x, 12, Tile::Wall);
        }
        for y in 5..13 {
            map.set(10, y, Tile::Wall);
            map.set(19, y, Tile::Wall);
        }

        // Add doors
        map.set(15, 5, Tile::Door);
        map.set(15, 12, Tile::Door);

        // Add a terminal
        map.set(14, 8, Tile::Terminal);

        // Add another room
        for x in 25..35 {
            map.set(x, 8, Tile::Wall);
            map.set(x, 15, Tile::Wall);
        }
        for y in 8..16 {
            map.set(25, y, Tile::Wall);
            map.set(34, y, Tile::Wall);
        }
        map.set(30, 8, Tile::Door);

        map
    }
}
