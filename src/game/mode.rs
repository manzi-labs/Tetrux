#[derive(Clone, Copy)]
pub enum GameMode {
    Classic,
    Sprint,
    Marathon,
}

impl GameMode {
    pub const ALL: [GameMode; 3] = [GameMode::Classic, GameMode::Sprint, GameMode::Marathon];

    pub fn label(self) -> &'static str {
        match self {

            GameMode::Classic => "Classic",
            GameMode::Sprint => "Sprint",
            GameMode::Marathon => "Marathon",
        }
    }
}
