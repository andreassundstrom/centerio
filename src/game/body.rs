use crate::game::{Direction, position::Position};
use std::cmp::max;

pub struct Body {
    position: Position,
    health_points: i32,
    attack: i32,
}
impl Body {
    pub fn new(health_points: i32, attack: i32, position: Position) -> Self {
        Self {
            position,
            health_points,
            attack,
        }
    }

    pub fn attack(&self, body_to_attack: &mut Body) {
        body_to_attack.take_damage(self.attack);
    }

    pub fn is_dead(&self) -> bool {
        self.health_points == 0
    }

    pub fn take_damage(&mut self, amount: i32) {
        self.health_points = max(self.health_points - amount, 0);
    }

    pub fn health_points(&self) -> i32 {
        self.health_points
    }

    pub fn position(&self) -> Position {
        self.position
    }

    pub fn set_position(&mut self, position: Position) {
        self.position.move_to_position(position);
    }

    pub fn move_in_direction(&mut self, direction: Direction) {
        self.position.move_in_direction(direction);
    }

    #[cfg(test)]
    pub fn set_health(&mut self, health: i32) {
        self.health_points = health;
    }
}

#[cfg(test)]
mod test {
    use crate::game::{body::Body, position::Position};

    #[test]
    fn take_damage_caps_to_zero() {
        // Arrange
        let mut body = Body::new(10, 2, Position::new(0, 0));

        // Act
        body.take_damage(25);

        // Assert
        assert_eq!(0, body.health_points())
    }

    #[test]
    fn is_dead_when_hp_is_at_zero() {
        // Arrange
        let body = Body::new(0, 2, Position::new(0, 0));

        // Act

        // Assert
        assert!(body.is_dead())
    }
}
