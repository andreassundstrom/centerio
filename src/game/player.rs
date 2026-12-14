use crate::game::{Direction, body::Body, position::Position};

pub struct Player {
    body: Body,
}

impl Player {
    #[cfg(test)]
    pub fn x(&self) -> i32 {
        self.position().x()
    }

    #[cfg(test)]
    pub fn y(&self) -> i32 {
        self.position().y()
    }

    pub fn position(&self) -> Position {
        self.body.position()
    }

    fn set_position(&mut self, position: Position) {
        self.body.set_position(position)
    }

    pub fn new(x: i32, y: i32) -> Self {
        Self {
            body: Body::new(20, 2, Position::new(x, y)),
        }
    }

    pub fn player_is_at(&self, position: Position) -> bool {
        self.position() == position
    }

    pub fn move_to(&mut self, position: Position) {
        self.set_position(position);
    }

    pub fn position_in_direction(&self, direction: Direction) -> Position {
        self.position().position_in_direction(direction)
    }

    #[expect(dead_code)]
    pub fn move_in_direction(&mut self, direction: Direction) {
        self.body.move_in_direction(direction);
    }

    pub fn attack(&self, to_attack: &mut Body) {
        self.body.attack(to_attack);
    }

    pub fn body_mut(&mut self) -> &mut Body {
        &mut self.body
    }

    pub fn is_dead(&self) -> bool {
        self.body.is_dead()
    }

    pub fn health_points(&self) -> i32 {
        self.body.health_points()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn move_player_changes_x_and_y() {
        // Arrange
        let mut player = Player::new(5, 5);

        // Act
        player.move_to(Position::new(3, 6));

        // Assert
        assert_eq!(3, player.x());
        assert_eq!(6, player.y());
    }

    #[test]
    fn only_returns_true_when_player_is_at_position() {
        // Arrange
        let player = Player::new(5, 5);

        // Act

        // Assert
        assert!(player.player_is_at(Position::new(5, 5)));
        assert!(!player.player_is_at(Position::new(5, 4)));
        assert!(!player.player_is_at(Position::new(4, 5)));
        assert!(!player.player_is_at(Position::new(4, 4)));
        assert!(!player.player_is_at(Position::new(6, 6)));
    }
}
