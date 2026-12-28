use std::ops::Sub;

use crate::game::{Direction, offset::Offset};

#[derive(PartialEq, Copy, Debug, Clone, Eq, Hash)]
pub struct Position {
    x: i32,
    y: i32,
}

impl std::fmt::Display for Position {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "({},{})", self.x(), self.y())
    }
}

impl Position {
    pub fn new(x: i32, y: i32) -> Self {
        Self { x, y }
    }

    pub fn move_to_position(&mut self, position: Position) {
        self.set_x(position.x());
        self.set_y(position.y());
    }

    pub fn move_in_direction(&mut self, direction: Direction) {
        self.move_to_position(self.position_in_direction(direction))
    }

    pub fn position_in_direction(self, direction: Direction) -> Position {
        match direction {
            Direction::Up => Position::new(self.x(), self.y() - 1),
            Direction::Down => Position::new(self.x(), self.y() + 1),
            Direction::Left => Position::new(self.x() - 1, self.y()),
            Direction::Right => Position::new(self.x() + 1, self.y()),
        }
    }

    pub fn x(&self) -> i32 {
        self.x
    }

    pub fn set_x(&mut self, x: i32) {
        self.x = x;
    }

    pub fn y(&self) -> i32 {
        self.y
    }

    pub fn set_y(&mut self, y: i32) {
        self.y = y;
    }
}

impl Sub for Position {
    type Output = Offset;

    fn sub(self, rhs: Self) -> Self::Output {
        Offset::new(self.x() - rhs.x(), self.y() - rhs.y())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn position_compares_by_x_and_y() {
        // Arrange
        let pos_a = Position::new(5, 5);
        let pos_b = Position::new(5, 5);
        let pos_c = Position::new(5, 2);
        let pos_d = Position::new(2, 5);

        // Act

        // Assert
        assert!(pos_a == pos_a);
        assert!(pos_a == pos_b);
        assert!(pos_a != pos_c);
        assert!(pos_a != pos_d);
    }

    #[test]
    fn copy_is_done_by_value() {
        // Arrange
        let pos_a = Position::new(5, 5);
        let mut pos_b = pos_a;
        let pos_c = pos_a;
        let pos_d = Position::new(5, 5);
        // Act
        pos_b.set_x(3);

        // Assert
        assert!(pos_a == pos_c);
        assert!(pos_a == pos_d);
        assert!(pos_a != pos_b);
    }

    #[test]
    fn subtraction_for_two_positions() {
        let position_a = Position::new(3, 5);
        let position_b = Position::new(7, 8);

        let offset_a_b = position_a - position_b;
        let offset_b_a = position_b - position_a;

        // Assert
        assert_eq!(-4, offset_a_b.dx());
        assert_eq!(-3, offset_a_b.dy());

        assert_eq!(4, offset_b_a.dx());
        assert_eq!(3, offset_b_a.dy());
    }
}
