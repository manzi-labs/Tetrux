use std::time::{Duration, Instant};
use crossterm::event;
use crossterm::event::{Event, KeyCode, KeyEvent, KeyEventKind, KeyModifiers};
use ratatui::{DefaultTerminal, Frame};
use crate::game::{GameMode, GameSelectPage};
use crate::settings::{Settings, SettingsPage};
use crate::ui;

const FRAME_TIME: Duration = Duration::from_millis(16); // ~60fps

#[derive(Clone, Copy)]
enum MenuItem {
    NewGame,
    Settings,
    Scoreboard,
    Exit,
}

impl MenuItem {
    const ALL: [MenuItem; 4] = [MenuItem::NewGame, MenuItem::Settings, MenuItem::Scoreboard, MenuItem::Exit];

    fn label(self) -> &'static str {
        match self {
            MenuItem::NewGame => "New Game",
            MenuItem::Settings => "Settings",
            MenuItem::Scoreboard => "Scoreboard",
            MenuItem::Exit => "Exit",
        }
    }
}

enum AppState {
    Menu,
    GameSelect,
    Game(GameMode),
    Scoreboard,
    Settings,
}

pub struct App {
    state: AppState,
    settings: Settings,
    settings_page: SettingsPage,
    game_select: GameSelectPage,
    selected: usize,
    should_quit: bool,
}

impl App {
    pub fn new() -> Self {
        Self {
            state: AppState::Menu,
            settings: Settings::load(),
            settings_page: SettingsPage::default(),
            game_select: GameSelectPage::default(),
            selected: 0,
            should_quit: false,
        }
    }

    pub fn run(mut self, terminal: &mut DefaultTerminal) -> std::io::Result<()> {
        let mut last_frame = Instant::now();

        while !self.should_quit {
            self.handle_events()?;

            let dt = last_frame.elapsed();
            last_frame = Instant::now();
            self.update(dt);

            terminal.draw(|frame| self.render(frame))?;
        }
        Ok(())
    }

    fn handle_events(&mut self) -> std::io::Result<()> {
        if event::poll(FRAME_TIME)? {
            if let Event::Key(key) = event::read()? {
                if key.kind == KeyEventKind::Press {
                    self.on_key(key)?;
                }
            }
        }

        Ok(())
    }

    fn on_key(&mut self, key: KeyEvent) -> std::io::Result<()> {
        if key.code == KeyCode::Char('c') && key.modifiers == KeyModifiers::CONTROL {
            self.should_quit = true;
            return Ok(());
        }

        match self.state {
            AppState::Menu => self.on_menu_key(key),
            AppState::GameSelect => {
                if key.code == KeyCode::Char('b') {
                    self.state = AppState::Menu;
                } else if let Some(mode) = self.game_select.on_key(key) {
                    self.state = AppState::Game(mode);
                }
            }
            AppState::Game(_) => {
                if key.code == KeyCode::Char('b') {
                    self.state = AppState::GameSelect;
                }
            }
            AppState::Scoreboard => {
                if key.code == KeyCode::Char('b') {
                    self.state = AppState::Menu;
                }
            }
            AppState::Settings => {
                if key.code == KeyCode::Char('b') {
                    self.settings.save()?;
                    self.state = AppState::Menu;
                } else {
                    self.settings_page.on_key(key, &mut self.settings);
                }
            }
        }
        Ok(())
    }

    fn on_menu_key(&mut self, key: KeyEvent) {
        let count = MenuItem::ALL.len();
        match key.code {
            KeyCode::Up => self.selected = (self.selected + count - 1) % count,
            KeyCode::Down => self.selected = (self.selected + 1) % count,
            KeyCode::Enter => match MenuItem::ALL[self.selected] {
                MenuItem::NewGame => self.state = AppState::GameSelect,
                MenuItem::Settings => self.state = AppState::Settings,
                MenuItem::Scoreboard => self.state = AppState::Scoreboard,
                MenuItem::Exit => self.should_quit = true,
            },
            KeyCode::Char('q') => self.should_quit = true,
            _ => {}
        }
    }

    fn update(&mut self, _dt: Duration) {
        // Gravity will go here once there is a game to update.
    }

    fn render(&self, frame: &mut Frame) {
        match self.state {
            AppState::Menu => {
                let labels = MenuItem::ALL.map(MenuItem::label);
                ui::render_list(frame, "T E T R U X", &labels, self.selected, None);
            }
            AppState::GameSelect => self.game_select.render(frame),
            AppState::Game(mode) => ui::render_placeholder(frame, mode.label()),
            AppState::Scoreboard => ui::render_placeholder(frame, "Scoreboard goes here"),
            AppState::Settings => self.settings_page.render(frame, &self.settings),
        }
    }
}
