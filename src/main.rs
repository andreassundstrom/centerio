use std::io;

use crate::game::{Direction, Game};
pub mod game;

fn main() {
    let mut game = Game::new();
    let stdin = io::stdin();
    loop {
        let screen = game.draw();
        print!("{screen}");

        let mut input_buffer = String::new();
        let read_result = stdin.read_line(&mut input_buffer);

        match read_result {
            Ok(0) => break,
            Ok(_) => (),
            Err(e) => {
                eprintln!("{e}");
                break;
            }
        }

        let trimmed_input = input_buffer.trim();

        match trimmed_input {
            "w" => game.move_player(Direction::Up),
            "s" => game.move_player(Direction::Down),
            "a" => game.move_player(Direction::Left),
            "d" => game.move_player(Direction::Right),
            "q" => break,
            _ => println!("Failed to parse character {trimmed_input}"),
        }
    }
}
