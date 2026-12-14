use std::{cmp::min, fmt};

use crate::game::{body::Body, position::Position};

#[derive(Clone, Copy, PartialEq)]
pub enum EntityType {
    Goblin,
    Zombie,
}

impl std::fmt::Display for EntityType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let name = match self {
            EntityType::Goblin => "Goblin",
            EntityType::Zombie => "Zombie",
        };

        write!(f, "{name}")
    }
}

const MAX_AP: i32 = 10;

pub struct Entity {
    body: Body,
    entity_type: EntityType,
    action_points: i32,
}

impl Entity {
    pub fn new(position: Position, entity_type: EntityType) -> Self {
        let body = match entity_type {
            EntityType::Goblin => Body::new(3, 2, position),
            EntityType::Zombie => Body::new(5, 2, position),
        };

        Self {
            body,
            entity_type,
            action_points: MAX_AP,
        }
    }

    pub fn entity_type(&self) -> EntityType {
        self.entity_type
    }

    pub fn is_at(&self, position: Position) -> bool {
        position == self.body.position()
    }

    pub fn position(&self) -> Position {
        self.body.position()
    }

    pub fn body_mut(&mut self) -> &mut Body {
        &mut self.body
    }

    pub fn try_move_to(&mut self, position: Position) -> bool {
        if self.can_move() {
            self.body.set_position(position);
            self.action_points -= 10;
            return true;
        }

        false
    }

    pub fn try_attack(&mut self, body_to_attack: &mut Body) -> bool {
        if self.can_attack() {
            self.body.attack(body_to_attack);
            self.action_points -= 10;
            return true;
        }

        false
    }

    pub fn sleep(&mut self) {
        match self.entity_type {
            EntityType::Goblin => self.restore_action_points(10),
            EntityType::Zombie => self.restore_action_points(5),
        }
    }

    pub fn glyph(&self) -> char {
        if self.body.is_dead() {
            return 'x';
        }

        match self.entity_type {
            EntityType::Goblin => 'g',
            EntityType::Zombie => 'z',
        }
    }

    fn restore_action_points(&mut self, action_points: i32) {
        self.action_points = min(self.action_points() + action_points, MAX_AP);
    }

    fn can_move(&self) -> bool {
        self.action_points() >= 10
    }

    fn can_attack(&self) -> bool {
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
    fn sleeping_does_not_restore_ap_above_max_ap() {
        let mut goblin = Entity::new(Position::new(1, 2), EntityType::Goblin);
        let mut zombie = Entity::new(Position::new(1, 2), EntityType::Zombie);

        goblin.action_points = 4;
        zombie.action_points = 9;

        // Act
        goblin.sleep();
        zombie.sleep();

        // Assert
        assert_eq!(10, goblin.action_points());
        assert_eq!(10, zombie.action_points());
    }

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
