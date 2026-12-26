use rand::{Rng, RngExt, SeedableRng, rng, rngs::ChaCha8Rng};

use crate::game::{
    generation::room::Room,
    map::Map,
    position::{self, Position},
};

const MAX_ATTEMPTS: i32 = 20;
pub struct MapGenerator {
    rooms: Vec<Room>,
    width: i32,
    height: i32,
    rng: ChaCha8Rng,
}

impl MapGenerator {
    pub fn new(width: i32, height: i32, seed: u64) -> Self {
        Self {
            rooms: vec![],
            width,
            height,
            rng: ChaCha8Rng::seed_from_u64(seed),
        }
    }

    pub fn generate(&mut self) -> (Map, Position) {
        let mut map = Map::new(self.width, self.height);

        for _ in 0..MAX_ATTEMPTS {
            self.try_add_room();
        }

        for room in self.rooms.iter() {
            map.carve_room(room);
        }

        for room in self.rooms.windows(2) {
            let room_0 = room.get(0);
            let room_1 = room.get(1);

            if room_0.is_none() || room_1.is_none() {
                continue;
            }

            self.connect_rooms(
                &mut map,
                room_0.expect("Should not be empty"),
                room_1.expect("Should not be empty"),
            );
        }
        let start_room_center = self.rooms.get(0).expect("Should create one room").center();
        (map, start_room_center)
    }

    fn connect_rooms(&self, map: &mut Map, room_0: &Room, room_1: &Room) {
        let center_0 = room_0.center();
        let center_1 = room_1.center();

        map.careve_corridor(center_0, center_1);
    }

    fn try_add_room(&mut self) -> bool {
        let x = self.rng.random_range(1..(self.width - 1));
        let y = self.rng.random_range(1..(self.height - 1));
        let width = self.rng.random_range(5..10);
        let height = self.rng.random_range(5..10);
        let top_left = Position::new(x, y);
        let bottom_right = Position::new(x + width, y + height);

        if bottom_right.x() > self.width - 1 || bottom_right.y() > self.height - 1 {
            return false;
        }

        let room = Room::new(top_left, bottom_right);

        // Check for overlap with other rooms
        let mut overlaps = false;
        for existing in self.rooms.iter() {
            if existing.intersects(&room) {
                overlaps = true;
                break;
            }
        }

        if !overlaps {
            self.rooms.push(room);
            return true;
        }

        return false;
    }
}

#[cfg(test)]
mod tests {
    use std::{assert_matches, collections::HashSet};

    use crate::game::{
        Direction,
        generation::{self, map_generator::MapGenerator},
        map::Tile,
        position::{self, Position},
    };

    #[test]
    fn the_border_is_all_wall() {
        // Arrange
        const WIDTH: i32 = 200;
        const HEIGHT: i32 = 200;
        for seed in 0..500 {
            let mut generator = MapGenerator::new(WIDTH, HEIGHT, seed);

            // Act
            let (map, _start_position) = generator.generate();

            // Assert
            // Upper wall from left -> right
            for x in 0..WIDTH {
                assert_matches!(map.tile_at_position(Position::new(x, 0)), Some(Tile::Wall));
            }

            // Lower wall from left -> right
            for x in 0..WIDTH {
                assert_matches!(
                    map.tile_at_position(Position::new(x, HEIGHT - 1)),
                    Some(Tile::Wall)
                );
            }

            // Left wall from top -> bottom
            for y in 0..HEIGHT {
                assert_matches!(map.tile_at_position(Position::new(0, y)), Some(Tile::Wall));
            }

            // Right wall from top -> bottom
            for y in 0..HEIGHT {
                assert_matches!(
                    map.tile_at_position(Position::new(WIDTH - 1, y)),
                    Some(Tile::Wall)
                );
            }
        }
    }

    #[test]
    fn start_position_is_walkable() {
        // Arrange
        const WIDTH: i32 = 200;
        const HEIGHT: i32 = 200;

        // Act
        for seed in 0..500 {
            let mut generator = MapGenerator::new(WIDTH, HEIGHT, seed);

            let (map, start_position) = generator.generate();

            assert!(map.is_walkable(start_position));
        }
    }

    #[test]
    fn rooms_do_not_overlap() {
        // Arrange
        const WIDTH: i32 = 200;
        const HEIGHT: i32 = 200;

        // Act
        for seed in 0..500 {
            let mut generator = MapGenerator::new(WIDTH, HEIGHT, seed);

            let (_map, _start_position) = generator.generate();

            for room_id in 0..generator.rooms.len() {
                for other_room_id in 0..generator.rooms.len() {
                    if room_id == other_room_id {
                        continue;
                    }

                    let room = generator.rooms.get(room_id).expect("Should exist");
                    let other_room = generator.rooms.get(other_room_id).expect("Should exist");

                    assert!(!room.intersects(other_room));
                }
            }
        }
    }

    #[test]
    fn one_room_is_always_created() {
        // Arrange
        const WIDTH: i32 = 200;
        const HEIGHT: i32 = 200;

        // Act
        for seed in 0..500 {
            let mut generator = MapGenerator::new(WIDTH, HEIGHT, seed);

            let (_map, _start_position) = generator.generate();

            assert_matches!(generator.rooms.len(), n if n >= 1)
        }
    }

    #[test]
    fn all_rooms_are_reachable() {
        // Arrange
        const WIDTH: i32 = 200;
        const HEIGHT: i32 = 200;

        // Act
        for seed in 0..500 {
            let mut generator = MapGenerator::new(WIDTH, HEIGHT, seed);

            let mut visited: HashSet<Position> = HashSet::new();
            let mut to_visit: Vec<Position> = vec![];
            let (map, start_position) = generator.generate();

            to_visit.push(start_position);

            while let Some(visited_position) = to_visit.pop() {
                // If it already exists insert returns true, this has already been processed
                // so skip this one
                if !visited.insert(visited_position) {
                    continue;
                }

                let up = Position::new(visited_position.x(), visited_position.y() - 1);
                let down = Position::new(visited_position.x(), visited_position.y() + 1);
                let left = Position::new(visited_position.x() - 1, visited_position.y());
                let right = Position::new(visited_position.x() + 1, visited_position.y());

                if map.is_walkable(up) && !visited.contains(&up) {
                    to_visit.push(up);
                }

                if map.is_walkable(down) && !visited.contains(&down) {
                    to_visit.push(down);
                }

                if map.is_walkable(left) && !visited.contains(&left) {
                    to_visit.push(left);
                }

                if map.is_walkable(right) && !visited.contains(&right) {
                    to_visit.push(right);
                }
            }

            for room in generator.rooms {
                let contains_center = visited.contains(&room.center());

                assert!(contains_center);
            }
        }
    }
}
