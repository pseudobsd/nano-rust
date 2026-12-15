use crate::editor::Editor;

use crossterm::style::Color;
use std::env;
use std::fs;
use std::path::{Path, PathBuf};

#[derive(Clone, Copy)]
pub struct UiColors {
    pub accent: Color,
    pub bg: Color,
    pub fg: Color,
    pub is_dark: bool,
    pub menu_bg: Color,
    pub selected_bg: Color,
    pub title: Color,
}

const fn rgb(r: u8, g: u8, b: u8) -> Color {
    Color::Rgb { r, g, b }
}

impl UiColors {
    /// Fixed dark palette (the former default theme's colors).
    pub const DEFAULT: UiColors = UiColors {
        accent: rgb(100, 200, 255),
        bg: rgb(43, 48, 59),
        fg: rgb(192, 197, 206),
        is_dark: true,
        menu_bg: rgb(63, 68, 79),
        selected_bg: rgb(83, 88, 99),
        title: rgb(200, 200, 100),
    };
}

pub trait ConfigExt {
    fn apply_cursor_color(&self);
    fn get_base_dir() -> Option<PathBuf>;
    fn get_config_path() -> Option<PathBuf>;
    fn load_config() -> (bool, bool, bool);
    fn save_config(&self);
}

impl ConfigExt for Editor {
    fn apply_cursor_color(&self) {
        let cursor_hex = if self.colors.is_dark { "#646464" } else { "#b4b4b4" };
        print!("\x1b]12;{cursor_hex}\x07");
        let _ = std::io::Write::flush(&mut std::io::stdout());
    }

    fn get_base_dir() -> Option<PathBuf> {
        let home = env::var("HOME")
            .or_else(|_| env::var("USERPROFILE"))
            .ok()
            .filter(|h| !h.is_empty())?;

        let home_path = Path::new(&home);
        let new_dir = home_path.join(".config").join("xnano");
        let _ = fs::create_dir_all(&new_dir);

        // Migrate custom dictionary from the old location if it exists
        let old_dict = home_path.join(".xnano").join("custom_dict.txt");
        let new_dict = new_dir.join("custom_dict.txt");
        if old_dict.exists() && !new_dict.exists() {
            let _ = fs::rename(old_dict, new_dict);
        }

        Some(new_dir)
    }

    fn get_config_path() -> Option<PathBuf> {
        Self::get_base_dir().map(|p| p.join("xnanorc"))
    }

    fn load_config() -> (bool, bool, bool) {
        let mut line_numbers = false;
        let mut soft_wrap = false;
        let mut mouse_enabled = false;

        if let Some(content) = Self::get_config_path().and_then(|p| fs::read_to_string(p).ok()) {
            for line in content.lines() {
                if let Some((key, val)) = line.split_once('=') {
                    match key {
                        "line_numbers" => line_numbers = val == "true",
                        "soft_wrap" => soft_wrap = val == "true",
                        "mouse_enabled" => mouse_enabled = val == "true",
                        _ => {}
                    }
                }
            }
        }
        (line_numbers, soft_wrap, mouse_enabled)
    }

    fn save_config(&self) {
        if let Some(path) = Self::get_config_path() {
            let content = format!(
                "line_numbers={}\nsoft_wrap={}\nmouse_enabled={}\n",
                self.show_line_numbers, self.soft_wrap, self.mouse_enabled
            );
            let _ = fs::write(path, content);
        }
    }
}
