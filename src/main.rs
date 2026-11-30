use std::io::Error;

use crossterm::{
    event::{Event, KeyCode, read},
    terminal::{self, disable_raw_mode},
};

use crate::game::{Direction, Game};
mod game;

struct TerminalGuard;

impl TerminalGuard {
    fn new() -> Result<Self, Error> {
        terminal::enable_raw_mode()?;
        Ok(Self)
    }
}

impl Drop for TerminalGuard {
    fn drop(&mut self) {
        let _ = disable_raw_mode();
    }
}

fn main() -> Result<(), Error> {
    let mut game = Game::new();
    let _guard = TerminalGuard::new()?;
    loop {
        let screen = game.draw();
        print!("{screen}");

        if let Event::Key(event) = read()? {
            match event.code {
                KeyCode::Char('w') => game.move_player(Direction::Up),
                KeyCode::Char('s') => game.move_player(Direction::Down),
                KeyCode::Char('a') => game.move_player(Direction::Left),
                KeyCode::Char('d') => game.move_player(Direction::Right),
                KeyCode::Char('q') => break,
                _ => (),
            }
        }
    }

    Ok(())
}
