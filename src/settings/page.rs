use crossterm::event::{KeyCode, KeyEvent};
use ratatui::Frame;
use ratatui::layout::{Constraint, Layout};
use ratatui::text::Line;
use crate::game::GameMode;
use crate::settings::Settings;

use ratatui::style::{Style, Stylize};
use ratatui::widgets::{Block, Paragraph, Tabs};

#[derive(Copy, Clone)]
enum Tab {
    General,
    Handling,
    Appearance,
    Rules
}

impl Tab {
    const ALL: [Tab; 4] = [Tab::General, Tab::Handling, Tab::Appearance, Tab::Rules];

    fn label(self) -> &'static str {
        match self {
            Tab::General => "General (0)",
            Tab::Handling => "Handling (1)",
            Tab::Appearance => "Appearance (2)",
            Tab::Rules => "Rules (3)"
        }
    }
}

#[derive(Default)]
pub struct SettingsPage {
    tab: usize,
    mode: usize,
    row: usize,
}

#[derive(Clone, Copy)]
enum Action {
    Step(i16),
    Reset,
}

impl SettingsPage {
    pub fn on_key(&mut self, key: KeyEvent, settings: &mut Settings) {
        let tabs = Tab::ALL.len();
        let rows = self.rows(settings).len();

        match key.code {
            KeyCode::Tab => self.open_tab((self.tab + 1) % tabs),
            KeyCode::BackTab => self.open_tab((self.tab + tabs - 1) % tabs),
            KeyCode::Up if rows > 0 => self.row = (self.row + rows - 1) % rows,
            KeyCode::Down if rows > 0 => self.row = (self.row + 1) % rows,
            KeyCode::Left => self.change(settings, Action::Step(-1)),
            KeyCode::Right => self.change(settings, Action::Step(1)),
            KeyCode::Char('r') => self.change(settings, Action::Reset),
            KeyCode::Char('0') => self.open_tab(0),
            KeyCode::Char('1') => self.open_tab(1),
            KeyCode::Char('2') => self.open_tab(2),
            KeyCode::Char('3') => self.open_tab(3),
            KeyCode::Char('4') => self.open_mode(0),
            KeyCode::Char('5') => self.open_mode(1),
            KeyCode::Char('6') => self.open_mode(2),
            _ => {}
        }
    }

    fn open_tab(&mut self, tab: usize) {
        self.tab = tab;
        self.row = 0;
    }

    fn open_mode(&mut self, mode: usize) {
        if let Tab::Rules = Tab::ALL[self.tab] {
            self.mode = mode;
            self.row = 0;
        }
    }

    fn rows(&self, settings: &Settings) -> Vec<(&'static str, String)> {
        let general = &settings.general;
        let handling = &settings.handling;
        let appearance = &settings.appearance;
        let rules = &settings.game_rules;

        match Tab::ALL[self.tab] {
            Tab::General => vec![
                ("Board Size X", format!("{} cells", general.board_size_x)),
                ("Board Size Y", format!("{} cells", general.board_size_y)),
                ("Next Count", format!("{} pieces", general.next_count)),
                ("Hold Enabled", on_off(general.hold_enabled)),
                ("Ghost Piece", on_off(general.ghost_piece)),
                ("Hard Drop", on_off(general.hard_drop)),
            ],
            Tab::Handling => vec![
                ("Rotation Style", handling.rotation_style.label().to_string()),
                ("Enable Half Rotations", on_off(handling.half_turn_rotations)),
                ("Clockwise Rotation", on_off(handling.rotation_clockwise)),
                ("Base Gravity", format!("{:.1} u", handling.gravity)),
                ("Base Gravity Increase", format!("{:.1}x", handling.gravity_increase)),
                ("Auto Shift Delay", format!("{} ms", handling.delayed_auto_shift_ms)),
                ("Auto Repeat Rate", format!("{} ms", handling.auto_repeat_rate_ms)),
                ("Lock Delay", format!("{} ms", handling.lock_delay_ms)),
                ("Soft Drop Speed", format!("{}x", handling.soft_drop_factor)),
            ],
            Tab::Appearance => vec![
                ("Show Grid", on_off(appearance.show_grid)),
                ("Appearance Entry Delay", format!("{} ms", appearance.appearance_entry_delay_ms)),
                ("Line Clear Appearance Entry Delay", format!("{} ms", appearance.line_clear_appearance_entry_delay_ms)),
            ],
            Tab::Rules => match GameMode::ALL[self.mode] {
                GameMode::Classic => vec![
                    ("Gravity", format!("{:.1}x", rules.classic.gravity_multiplier)),
                    ("Gravity Increase", format!("{:.1}x", rules.classic.gravity_increase_multiplier)),
                ],
                GameMode::Sprint => vec![
                    ("Gravity", format!("{:.1}x", rules.sprint.gravity_multiplier)),
                    ("Gravity Increase", format!("{:.1}x", rules.sprint.gravity_increase_multiplier)),
                ],
                GameMode::Marathon => vec![
                    ("Gravity", format!("{:.1}x", rules.marathon.gravity_multiplier)),
                    ("Gravity Increase", format!("{:.1}x", rules.marathon.gravity_increase_multiplier)),
                ],
            },
        }
    }

    fn change(&self, settings: &mut Settings, action: Action) {
        let defaults = Settings::default();

        match Tab::ALL[self.tab] {
            Tab::General => {
                let (now, default) = (&mut settings.general, defaults.general);
                match self.row {
                    0 => number(&mut now.board_size_x, default.board_size_x, action, 1, 5, 1000),
                    1 => number(&mut now.board_size_y, default.board_size_y, action, 1, 5, 1000),
                    2 => number(&mut now.next_count, default.next_count, action, 1, 0, 4),
                    3 => toggle(&mut now.hold_enabled, default.hold_enabled, action),
                    4 => toggle(&mut now.ghost_piece, default.ghost_piece, action),
                    5 => toggle(&mut now.hard_drop, default.hard_drop, action),
                    _ => {}
                }
            }
            Tab::Handling => {
                let (now, default) = (&mut settings.handling, defaults.handling);
                match self.row {
                    0 => {
                        now.rotation_style = match action {
                            Action::Step(direction) => now.rotation_style.cycle(direction),
                            Action::Reset => default.rotation_style,
                        }
                    }
                    1 => toggle(&mut now.half_turn_rotations, default.half_turn_rotations, action),
                    2 => toggle(&mut now.rotation_clockwise, default.rotation_clockwise, action),
                    3 => decimal(&mut now.gravity, default.gravity, action, 0.1, 20.0),
                    4 => decimal(&mut now.gravity_increase, default.gravity_increase, action, 1.0, 5.0),
                    5 => number(&mut now.delayed_auto_shift_ms, default.delayed_auto_shift_ms, action, 10, 0, 300),
                    6 => number(&mut now.auto_repeat_rate_ms, default.auto_repeat_rate_ms, action, 5, 0, 100),
                    7 => number(&mut now.lock_delay_ms, default.lock_delay_ms, action, 50, 0, 2000),
                    8 => number(&mut now.soft_drop_factor, default.soft_drop_factor, action, 1, 1, 40),
                    _ => {}
                }
            }
            Tab::Appearance => {
                let (now, default) = (&mut settings.appearance, defaults.appearance);
                match self.row {
                    0 => toggle(&mut now.show_grid, default.show_grid, action),
                    1 => number(&mut now.appearance_entry_delay_ms, default.appearance_entry_delay_ms, action, 10, 0, 1000),
                    2 => number(&mut now.line_clear_appearance_entry_delay_ms, default.line_clear_appearance_entry_delay_ms, action, 10, 0, 1000),
                    _ => {}
                }
            }
            Tab::Rules => {
                let (now, default) = (&mut settings.game_rules, defaults.game_rules);
                match (GameMode::ALL[self.mode], self.row) {
                    (GameMode::Classic, 0) => decimal(&mut now.classic.gravity_multiplier, default.classic.gravity_multiplier, action, 0.1, 10.0),
                    (GameMode::Classic, 1) => decimal(&mut now.classic.gravity_increase_multiplier, default.classic.gravity_increase_multiplier, action, 0.0, 10.0),
                    (GameMode::Sprint, 0) => decimal(&mut now.sprint.gravity_multiplier, default.sprint.gravity_multiplier, action, 0.1, 10.0),
                    (GameMode::Sprint, 1) => decimal(&mut now.sprint.gravity_increase_multiplier, default.sprint.gravity_increase_multiplier, action, 0.0, 10.0),
                    (GameMode::Marathon, 0) => decimal(&mut now.marathon.gravity_multiplier, default.marathon.gravity_multiplier, action, 0.1, 10.0),
                    (GameMode::Marathon, 1) => decimal(&mut now.marathon.gravity_increase_multiplier, default.marathon.gravity_increase_multiplier, action, 0.0, 10.0),
                    _ => {}
                }
            }
        }
    }

    pub fn render(&self, frame: &mut Frame, settings: &Settings) {
        let [tabs_area, body_area, help_area] = Layout::vertical([
            Constraint::Length(1),
            Constraint::Fill(1),
            Constraint::Length(1),
        ])
        .areas(frame.area());

        let tabs = Tabs::new(Tab::ALL.map(Tab::label))
            .select(self.tab)
            .highlight_style(Style::new().yellow().bold());
        frame.render_widget(tabs, tabs_area);

        let mut lines = Vec::new();
        for (i, (label, value)) in self.rows(settings).into_iter().enumerate() {
            let line = Line::from(format!("{label:<35}< {value} >"));
            lines.push(if i == self.row { line.yellow().bold() } else { line });
        }

        let block = Block::bordered();
        let mut rows_area = block.inner(body_area);
        frame.render_widget(block, body_area);

        if let Tab::Rules = Tab::ALL[self.tab] {
            let [modes_area, _, rest] = Layout::vertical([
                Constraint::Length(1),
                Constraint::Length(1),
                Constraint::Fill(1),
            ])
            .areas(rows_area);

            let labels = GameMode::ALL
                .iter()
                .enumerate()
                .map(|(i, mode)| format!("{} ({})", mode.label(), i + 4));
            let modes = Tabs::new(labels)
                .select(self.mode)
                .highlight_style(Style::new().cyan().bold());
            frame.render_widget(modes, modes_area);
            rows_area = rest;
        }

        frame.render_widget(Paragraph::new(lines), rows_area);

        let help = "Tab: next tab  Up/Down: select  Left/Right: change  r: reset  b: back";
        frame.render_widget(Line::from(help).dim(), help_area);
    }
}

fn on_off(value: bool) -> String {
    if value { "On".to_string() } else { "Off".to_string() }
}

fn toggle(value: &mut bool, default: bool, action: Action) {
    *value = match action {
        Action::Step(_) => !*value,
        Action::Reset => default,
    };
}

fn number(value: &mut u16, default: u16, action: Action, step: i16, min: u16, max: u16) {
    *value = match action {
        Action::Step(direction) => value.saturating_add_signed(direction * step).clamp(min, max),
        Action::Reset => default,
    };
}

fn decimal(value: &mut f64, default: f64, action: Action, min: f64, max: f64) {
    *value = match action {
        Action::Step(direction) => {
            let stepped = *value + f64::from(direction) * 0.1;
            ((stepped * 10.0).round() / 10.0).clamp(min, max)
        }
        Action::Reset => default,
    };
}
