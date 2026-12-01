use std::io::{Error, Write, stdout};

use crossterm::{
    cursor,
    event::{Event, KeyCode, read},
    execute, queue,
    style::Print,
    terminal::{self, disable_raw_mode},
};

use crate::game::{Direction, Game};
mod game;

struct TerminalGuard;

impl TerminalGuard {
    fn new() -> Result<Self, Error> {
        terminal::enable_raw_mode()?;
        execute!(stdout(), terminal::EnterAlternateScreen, cursor::Hide)?;
        Ok(Self)
    }
}

impl Drop for TerminalGuard {
    fn drop(&mut self) {
        let _ = execute!(stdout(), terminal::LeaveAlternateScreen, cursor::Show);
        let _ = disable_raw_mode();
    }
}

fn main() -> Result<(), Error> {
    let mut game = Game::new();
    let _guard = TerminalGuard::new()?;
    loop {
        execute!(
            stdout(),
            terminal::Clear(terminal::ClearType::All),
            cursor::MoveTo(0, 0)
        )?;

        let screen = game.draw();
        queue!(stdout(), Print(screen))?;
        stdout().flush()?;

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
