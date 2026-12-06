use crate::game::position::Position;

#[derive(Clone, Copy, PartialEq)]
pub enum EntityType {
    Goblin,
    Zombie,
}

pub struct Entity {
    position: Position,
    entity_type: EntityType,
    action_points: i32,
}

impl Entity {
    pub fn new(position: Position, entity_type: EntityType) -> Self {
        Self {
            position,
            entity_type,
            action_points: 10,
        }
    }

    pub fn is_at(&self, position: Position) -> bool {
        position == self.position
    }

    pub fn position(&self) -> Position {
        self.position
    }

    pub fn try_move_to(&mut self, position: Position) {
        if self.can_move() {
            self.position = position;
            self.action_points -= 10;
        }
    }

    pub fn sleep(&mut self) {
        match self.entity_type {
            EntityType::Goblin => self.action_points += 10,
            EntityType::Zombie => self.action_points += 5,
        }
    }

    pub fn glyph(&self) -> char {
        match self.entity_type {
            EntityType::Goblin => 'g',
            EntityType::Zombie => 'z',
        }
    }

    fn can_move(&self) -> bool {
        self.action_points() >= 10
    }

    pub fn action_points(&self) -> i32 {
        self.action_points
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn is_at_is_true_when_x_and_y_match() {
        // Arrange
        let entity = Entity::new(Position::new(1, 2), EntityType::Goblin);

        // Arrange

        // Assert
        assert!(entity.is_at(Position::new(1, 2)));
        assert!(!entity.is_at(Position::new(1, 1)));
        assert!(!entity.is_at(Position::new(2, 1)));
        assert!(!entity.is_at(Position::new(1, 1)));
    }

    #[test]
    fn entity_type_returns_glyph() {
        let position = Position::new(1, 1);
        assert_eq!('g', Entity::new(position, EntityType::Goblin).glyph())
    }
}
