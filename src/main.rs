use std::io::{Error, Write, stdout};

use crossterm::{
    cursor, event,
    event::Event,
    execute, queue,
    style::Print,
    terminal::{self, disable_raw_mode},
};

use crate::game::{Action, Game};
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
fn render(game: &Game) -> Result<(), Error> {
    execute!(
        stdout(),
        terminal::Clear(terminal::ClearType::All),
        cursor::MoveTo(0, 0)
    )?;

    let screen = game.draw();
    queue!(stdout(), Print(screen))?;
    stdout().flush()?;

    Ok(())
}

fn read(game: &Game) -> Result<Option<Action>, Error> {
    if let Event::Key(event) = event::read()? {
        Ok(game.key_to_action(event.code))
    } else {
        Ok(None)
    }
}

fn update(game: &mut Game, read_result: Action) {
    game.update(read_result);
}

fn main() -> Result<(), Error> {
    let mut game = Game::new();
    game.initialize();
    let _guard = TerminalGuard::new()?;
    loop {
        render(&game)?;
        let read_result = read(&game)?;

        if let Some(action) = read_result {
            match action {
                Action::Quit => break,
                Action::Retry => {
                    game = Game::new();
                    game.initialize();
                }
                action => update(&mut game, action),
            }
        }
    }

    Ok(())
}
