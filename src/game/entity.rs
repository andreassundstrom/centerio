use crate::game::position::Position;

pub enum EntityType {
    Goblin,
}

pub struct Entity {
    position: Position,
    #[expect(dead_code)]
    entity_type: EntityType,
}

impl Entity {
    pub fn new(position: Position, entity_type: EntityType) -> Self {
        Self {
            position,
            entity_type,
        }
    }

    pub fn is_at(&self, position: Position) -> bool {
        position == self.position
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
}
