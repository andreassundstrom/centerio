use crate::game::{
    map::{Map, Tile},
    player::Player,
};

pub mod map;
pub mod player;

pub struct Game {
    map: Map,
    player: Player,
}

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
            map: Map::new(10, 10),
            player: Player::new(3, 3),
        }
    }

    pub fn move_player_to(&mut self, x: i32, y: i32) {
        if self.map.is_walkable(x, y) {
            self.player.move_to(x, y);
        }
    }

    pub fn cell_at(&self, x: i32, y: i32) -> Cell {
        if self.player.player_is_at(x, y) {
            return Cell::Player;
        }

        match self.map.tile_at_index(x, y) {
            Tile::Floor => Cell::Floor,
            Tile::Wall => Cell::Wall,
        }
    }

    pub fn draw(&self) -> String {
        let mut buffer = String::new();

        for y in 0..self.map.height {
            for x in 0..self.map.width {
                let cell = self.cell_at(x, y);
                match cell {
                    Cell::Player => buffer.push('@'),
                    Cell::Wall => buffer.push('#'),
                    Cell::Floor => buffer.push('.'),
                }
            }

            buffer.push('\n');
        }

        buffer
    }

    pub fn move_player(&mut self, direction: Direction) {
        match direction {
            Direction::Up => self.move_player_to(self.player.x, self.player.y - 1),
            Direction::Down => self.move_player_to(self.player.x, self.player.y + 1),
            Direction::Left => self.move_player_to(self.player.x - 1, self.player.y),
            Direction::Right => self.move_player_to(self.player.x + 1, self.player.y),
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

    use crate::game::Cell;

    use super::*;

    #[test]
    fn player_can_not_move_into_wall() {
        // Arrange
        let mut game = Game::new();
        game.move_player_to(1, 1);

        // Act
        game.move_player(Direction::Left);
        game.move_player(Direction::Up);

        // Assert
        assert_matches!(game.cell_at(1, 1), Cell::Player);
    }

    #[test]
    fn move_player_from_default_location_reveals_floor() {
        // Arrange
        let mut game = Game::new();
        game.move_player_to(4, 4);

        // Act

        // Assert
        assert_matches!(game.cell_at(3, 3), Cell::Floor);
        assert_matches!(game.cell_at(4, 4), Cell::Player);
    }
}
