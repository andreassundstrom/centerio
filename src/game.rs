mod map;
mod player;
mod position;

use crossterm::event::KeyCode;
use map::{Map, Tile};
use player::Player;

use crate::game::position::Position;

pub struct Game {
    map: Map,
    player: Player,
    turn_count: i32,
}

#[derive(Debug)]
pub enum Action {
    Quit,
    Movement(Direction),
}

#[derive(Copy, Debug, Clone)]
pub enum Direction {
    Up,
    Down,
    Left,
    Right,
}

#[derive(Debug)]
pub enum Cell {
    Wall,
    Floor,
    Player,
}

impl Game {
    pub fn new() -> Self {
        Self {
            map: Map::new(20, 10),
            player: Player::new(3, 3),
            turn_count: 0,
        }
    }

    pub fn draw(&self) -> String {
        let mut buffer = String::new();

        for y in 0..self.map.height() {
            for x in 0..self.map.width() {
                let cell = self.cell_at(Position::new(x, y));
                match cell {
                    Cell::Player => buffer.push('@'),
                    Cell::Wall => buffer.push('▓'),
                    Cell::Floor => buffer.push('·'),
                }
            }

            buffer.push('\n');
            buffer.push('\r');
        }

        buffer.push('\n');
        buffer.push('\r');

        buffer += &format!("Turn: {}", self.turn_count);

        buffer.push('\n');
        buffer.push('\r');

        buffer
    }

    pub fn update(&mut self, action: Action) {
        match action {
            Action::Movement(direction) => {
                let could_move = self.move_player(direction);
                if could_move {
                    self.turn_count += 1;
                }
            }
            Action::Quit => (),
        }
    }

    pub fn key_to_action(&self, key: KeyCode) -> Option<Action> {
        match key {
            KeyCode::Char('w') => Some(Action::Movement(Direction::Up)),
            KeyCode::Char('s') => Some(Action::Movement(Direction::Down)),
            KeyCode::Char('a') => Some(Action::Movement(Direction::Left)),
            KeyCode::Char('d') => Some(Action::Movement(Direction::Right)),
            KeyCode::Char('q') => Some(Action::Quit),
            _ => None,
        }
    }

    #[cfg(test)]
    fn move_player_to(&mut self, position: Position) -> bool {
        if self.map.is_walkable(position) {
            self.player.move_to(position);
            return true;
        }
        false
    }

    fn move_player(&mut self, direction: Direction) -> bool {
        let next_position = self.player.position_in_direction(direction);
        if self.map.is_walkable(next_position) {
            self.player.move_to(next_position);
            return true;
        }
        false
    }

    fn cell_at(&self, position: Position) -> Cell {
        if self.player.player_is_at(position) {
            return Cell::Player;
        }

        match self.map.tile_at_position(position) {
            Tile::Floor => Cell::Floor,
            Tile::Wall => Cell::Wall,
        }
    }
}

impl Default for Game {
    fn default() -> Self {
        Game::new()
    }
}

#[cfg(test)]
mod tests {
    use std::assert_matches;

    use super::*;

    #[test]
    fn player_can_not_move_into_wall() {
        // Arrange
        let mut game = Game::new();
        game.move_player_to(Position::new(1, 1));

        // Act
        game.move_player(Direction::Left);
        game.move_player(Direction::Up);

        // Assert
        assert_matches!(game.cell_at(Position::new(1, 1)), Cell::Player);
    }

    #[test]
    fn move_player_from_default_location_reveals_floor() {
        // Arrange
        let mut game = Game::new();
        game.move_player_to(Position::new(4, 4));

        // Act

        // Assert
        assert_matches!(game.cell_at(Position::new(3, 3)), Cell::Floor);
        assert_matches!(game.cell_at(Position::new(4, 4)), Cell::Player);
    }

    #[test]
    fn key_w_returns_action_move_up() {
        let game = Game::new();

        let action = game.key_to_action(KeyCode::Char('w'));

        assert_matches!(action, Some(Action::Movement(Direction::Up)));
    }
}
