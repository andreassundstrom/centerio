use crate::game::position::Position;

#[derive(Clone, Debug)]
pub enum Tile {
    Wall,
    Floor,
}

pub struct Map {
    width: i32,
    height: i32,
    tiles: Vec<Tile>,
}

impl Map {
    pub fn width(&self) -> i32 {
        self.width
    }

    pub fn height(&self) -> i32 {
        self.height
    }

    pub fn new(width: i32, height: i32) -> Self {
        let mut map = Self {
            width,
            height,
            tiles: vec![Tile::Floor; (width * height) as usize],
        };

        for y in 0..height {
            for x in 0..width {
                if y == 0 || y == height - 1 || x == 0 || x == width - 1 {
                    map.set_tile_at_position(Position::new(x, y), Tile::Wall);
                }
            }
        }

        map
    }

    fn index(&self, position: Position) -> usize {
        (position.y() * self.width + position.x()) as usize
    }

    pub fn tile_at_position(&self, position: Position) -> &Tile {
        &self.tiles[self.index(position)]
    }

    fn set_tile_at_position(&mut self, position: Position, tile_type: Tile) {
        let i = self.index(position);
        self.tiles[i] = tile_type;
    }

    pub fn is_walkable(&self, position: Position) -> bool {
        let tile = self.tile_at_position(position);
        match tile {
            Tile::Wall => false,
            Tile::Floor => true,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::assert_matches;

    #[test]
    fn x_and_y_is_translated_to_correct_index_position() {
        // arrange
        let map = Map::new(5, 4);

        // act

        // assert
        for x in 0..5 {
            for y in 0..4 {
                assert_eq!((x + (y * 5)) as usize, map.index(Position::new(x, y)));
            }
        }
    }

    #[test]
    fn new_map_has_walls_as_borders_and_floors_inside() {
        // arrange
        let map = Map::new(5, 4);

        // act

        // assert
        for x in 0..5 {
            for y in 0..4 {
                let position = Position::new(x, y);
                if y == 0 || y == 3 || x == 0 || x == 4 {
                    assert_matches!(map.tile_at_position(position), Tile::Wall);
                } else {
                    assert_matches!(map.tile_at_position(position), Tile::Floor);
                }
            }
        }
    }

    #[test]
    fn setting_tiles_for_map_updates_the_tile() {
        // arrange
        let mut map = Map::new(3, 4);

        // act
        map.set_tile_at_position(Position::new(0, 0), Tile::Floor);
        map.set_tile_at_position(Position::new(1, 0), Tile::Floor);
        map.set_tile_at_position(Position::new(2, 2), Tile::Floor);

        // assert
        assert_matches!(map.tile_at_position(Position::new(0, 0)), Tile::Floor);
        assert_matches!(map.tile_at_position(Position::new(1, 0)), Tile::Floor);
        assert_matches!(map.tile_at_position(Position::new(2, 0)), Tile::Wall);

        assert_matches!(map.tile_at_position(Position::new(0, 1)), Tile::Wall);
        assert_matches!(map.tile_at_position(Position::new(1, 1)), Tile::Floor);
        assert_matches!(map.tile_at_position(Position::new(2, 1)), Tile::Wall);

        assert_matches!(map.tile_at_position(Position::new(0, 2)), Tile::Wall);
        assert_matches!(map.tile_at_position(Position::new(1, 2)), Tile::Floor);
        assert_matches!(map.tile_at_position(Position::new(2, 2)), Tile::Floor);

        assert_matches!(map.tile_at_position(Position::new(0, 3)), Tile::Wall);
        assert_matches!(map.tile_at_position(Position::new(1, 3)), Tile::Wall);
        assert_matches!(map.tile_at_position(Position::new(2, 3)), Tile::Wall);
    }
}
