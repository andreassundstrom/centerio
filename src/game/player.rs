pub struct Player {
    x: i32,
    y: i32,
}

impl Player {
    pub fn x(&self) -> i32 {
        self.x
    }

    pub fn y(&self) -> i32 {
        self.y
    }

    pub fn new(x: i32, y: i32) -> Self {
        Self { x, y }
    }

    pub fn player_is_at(&self, x: i32, y: i32) -> bool {
        x == self.x && y == self.y
    }

    pub fn move_to(&mut self, x: i32, y: i32) {
        self.x = x;
        self.y = y;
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
        player.move_to(3, 6);

        // Assert
        assert_eq!(3, player.x);
        assert_eq!(6, player.y);
    }

    #[test]
    fn only_returns_true_when_player_is_at_position() {
        // Arrange
        let player = Player::new(5, 5);

        // Act

        // Assert
        assert!(player.player_is_at(5, 5));
        assert!(!player.player_is_at(5, 4));
        assert!(!player.player_is_at(4, 5));
        assert!(!player.player_is_at(4, 4));
        assert!(!player.player_is_at(6, 6));
    }
}
