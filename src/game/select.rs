use crossterm::event::{KeyCode, KeyEvent};
use ratatui::Frame;

use super::GameMode;
use crate::ui;

#[derive(Default)]
pub struct GameSelectPage {
    selected: usize,
}

impl GameSelectPage {
    pub fn on_key(&mut self, key: KeyEvent) -> Option<GameMode> {
        let count = GameMode::ALL.len();
        match key.code {
            KeyCode::Up => self.selected = (self.selected + count - 1) % count,
            KeyCode::Down => self.selected = (self.selected + 1) % count,
            KeyCode::Enter => return Some(GameMode::ALL[self.selected]),
            _ => {}
        }
        None
    }

    pub fn render(&self, frame: &mut Frame) {
        let labels = GameMode::ALL.map(GameMode::label);
        ui::render_list(frame, "Select Mode", &labels, self.selected, Some("b to go back"));
    }
}
