use std::{fs, io, path::PathBuf};
use serde::{Deserialize, Serialize};

#[derive(Default, Serialize, Deserialize)]
#[serde(default)]
pub struct Settings {
    pub general: General,
    pub handling: Handling,
    pub appearance: Appearance,
    pub game_rules: GameRules,
}

impl Settings {
    pub fn load() -> Self {
        let Some(path) = settings_path() else{
            return Self::default();
        };
        match fs::read_to_string(path) {
            Ok(data) => toml::from_str(&data).unwrap_or_default(),
            Err(_) => Self::default(),
        }
    }

    pub fn save(&self) -> io::Result<()> {
        let Some(path) = settings_path() else{
            return Ok(());
        };
        if let Some(folder) = path.parent() {
            fs::create_dir_all(folder)?;
        }
        let data = toml::to_string_pretty(self).map_err(io::Error::other)?;
        fs::write(path, data)
    }
}

fn settings_path() -> Option<PathBuf> {
    Some(dirs::config_dir()?.join("tetrux").join("settings.toml"))
}

#[derive(Serialize, Deserialize)]
#[serde(default)]
pub struct General {
    pub board_size_x: u16,
    pub board_size_y: u16,
    pub next_count: u16,
    pub hold_enabled: bool,
    pub ghost_piece: bool,
    pub hard_drop: bool,
}

impl Default for General {
    fn default() -> Self {
        Self {
            board_size_x: 10,
            board_size_y: 20,
            next_count: 4,
            hold_enabled: true,
            ghost_piece: false,
            hard_drop: false,
        }
    }
}



#[derive(Serialize, Deserialize)]
#[serde(default)]
pub struct Handling {
    pub rotation_style: RotationStyle,
    pub rotation_clockwise: bool,
    pub half_turn_rotations: bool,

    pub gravity: f64,
    pub gravity_increase: f64,

    pub lock_delay_ms: u16,

    pub delayed_auto_shift_ms: u16,
    pub auto_repeat_rate_ms: u16,
    pub soft_drop_factor: u16,
}

#[derive(Clone, Copy, Serialize, Deserialize)]
pub enum RotationStyle {
    Classic,
    Srs,
    AkiraSrs,
}

impl RotationStyle {
    const ALL: [RotationStyle; 3] = [
        RotationStyle::Classic,
        RotationStyle::Srs,
        RotationStyle::AkiraSrs,
    ];

    pub fn label(self) -> &'static str {
        match self {
            RotationStyle::Classic => "Classic",
            RotationStyle::Srs => "SRS",
            RotationStyle::AkiraSrs => "Akira SRS",
        }
    }

    pub fn cycle(self, direction: i16) -> Self {
        let count = Self::ALL.len() as i16;
        let index = (self as i16 + direction).rem_euclid(count);
        Self::ALL[index as usize]
    }
}

impl Default for Handling {
    fn default() -> Self {
        Self {
            rotation_style: RotationStyle::Classic,
            rotation_clockwise: true,
            half_turn_rotations: true,
            gravity: 1.0,
            gravity_increase: 1.0,
            lock_delay_ms: 500,
            delayed_auto_shift_ms: 170,
            auto_repeat_rate_ms: 30,
            soft_drop_factor: 20,
        }
    }
}

#[derive(Serialize, Deserialize)]
#[serde(default)]
pub struct Appearance {
    pub show_grid: bool,
    pub appearance_entry_delay_ms: u16,
    pub line_clear_appearance_entry_delay_ms: u16,
}

impl Default for Appearance {
    fn default() -> Self {
        Self {
            show_grid: true,
            appearance_entry_delay_ms: 0,
            line_clear_appearance_entry_delay_ms: 0,
        }
    }
}


#[derive(Default, Serialize, Deserialize)]
#[serde(default)]
pub struct GameRules {
    pub classic: ClassicRules,
    pub sprint: SprintRules,
    pub marathon: MarathonRules,
}
#[derive(Serialize, Deserialize)]
#[serde(default)]
pub struct ClassicRules {
    pub gravity_multiplier: f64,
    pub gravity_increase_multiplier: f64,
}

impl Default for ClassicRules {
    fn default() -> Self {
        Self {
            gravity_multiplier: 1.0,
            gravity_increase_multiplier: 1.0,
        }
    }
}

#[derive(Serialize, Deserialize)]
#[serde(default)]
pub struct SprintRules {
    pub gravity_multiplier: f64,
    pub gravity_increase_multiplier: f64,
}

impl Default for SprintRules {
    fn default() -> Self {
        Self {
            gravity_multiplier: 1.0,
            gravity_increase_multiplier: 1.0,
        }
    }
}

#[derive(Serialize, Deserialize)]
#[serde(default)]
pub struct MarathonRules {
    pub gravity_multiplier: f64,
    pub gravity_increase_multiplier: f64,
}

impl Default for MarathonRules {
    fn default() -> Self {
        Self {
            gravity_multiplier: 1.0,
            gravity_increase_multiplier: 1.0,
        }
    }
}