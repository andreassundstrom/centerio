use std::cmp::min;

use crate::game::{generation::room::Room, position::Position};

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
            tiles: vec![Tile::Wall; (width * height) as usize],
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

    /*
    x: 1, y: 1, width: 4, height: 3

      0 1 2 3 4 5 6
    0 . . . . . . .
    1 . x x x x . .
    2 . x x x x . .
    3 . x x x x . .
    4 . . . . . . .

     */
    pub fn carve_room(&mut self, room: &Room) {
        for y in room.top()..=room.bottom() {
            for x in room.left()..=room.right() {
                self.set_tile_at_position(Position::new(x, y), Tile::Floor);
            }
        }
    }

    pub fn careve_corridor(&mut self, a: Position, b: Position) {
        // a.x, a.y --> b.x, a.y
        let x0 = a.x().min(b.x());
        let x1 = a.x().max(b.x());

        let y0 = a.y().min(b.y());
        let y1 = a.y().max(b.y());

        for x in x0..=x1 {
            self.set_tile_at_position(Position::new(x, a.y()), Tile::Floor);
        }

        // b.x, a.y --> b.x, b.y
        for y in y0..=y1 {
            self.set_tile_at_position(Position::new(b.x(), y), Tile::Floor);
        }
    }

    fn index(&self, position: Position) -> Option<usize> {
        if position.x() >= self.width()
            || position.x() < 0
            || position.y() >= self.height()
            || position.y() < 0
        {
            return None;
        };

        Some((position.y() * self.width + position.x()) as usize)
    }

    pub fn tile_at_position(&self, position: Position) -> Option<&Tile> {
        let position_option = self.index(position);
        match position_option {
            Some(position) => Some(&self.tiles[position]),
            None => None,
        }
    }

    fn set_tile_at_position(&mut self, position: Position, tile_type: Tile) {
        let i = self.index(position);
        if let Some(i) = i
            && let Some(tile) = self.tiles.get_mut(i)
        {
            *tile = tile_type;
        }
    }

    pub fn is_walkable(&self, position: Position) -> bool {
        let tile_option = self.tile_at_position(position);
        match tile_option {
            Some(tile) => match tile {
                Tile::Wall => false,
                Tile::Floor => true,
            },
            None => false,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::assert_matches;

    fn given_a_map_with_a_room_exists(w: i32, h: i32) -> Map {
        let mut map = Map::new(w, h);
        let room = Room::new(Position::new(1, 1), Position::new(w - 2, h - 2));
        map.carve_room(&room);
        map
    }
    #[test]
    fn tile_at_position_returns_none_outside_bounds() {
        // Arrange
        let w = 20;
        let h = 10;
        let map = given_a_map_with_a_room_exists(w, h);

        // Assert
        // Inside bounds
        assert!(map.tile_at_position(Position::new(0, 0)).is_some());
        assert!(map.tile_at_position(Position::new(w - 1, 0)).is_some());
        assert!(map.tile_at_position(Position::new(w - 1, h - 1)).is_some());
        assert!(map.tile_at_position(Position::new(0, h - 1)).is_some());

        // Outside bounds
        assert!(map.tile_at_position(Position::new(5, h)).is_none());
        assert!(map.tile_at_position(Position::new(w, 5)).is_none());
        assert!(map.tile_at_position(Position::new(-1, 5)).is_none());
        assert!(map.tile_at_position(Position::new(5, -1)).is_none());
    }

    #[test]
    fn x_and_y_is_translated_to_correct_index_position() {
        // arrange
        let map = given_a_map_with_a_room_exists(5, 4);

        // act

        // assert
        for x in 0..5 {
            for y in 0..4 {
                assert_eq!(
                    (x + (y * 5)) as usize,
                    map.index(Position::new(x, y)).expect("Should not be None")
                );
            }
        }
    }

    #[test]
    fn new_map_has_walls_as_borders_and_floors_inside() {
        // arrange
        /*
          0 1 2 3 4
         (5 6 7 8 9)
        0 W W W W W
        1 W . . . W
        2 W . . . W
        3 W W W W W


         */
        let map = given_a_map_with_a_room_exists(5, 4);

        // act

        // assert
        for x in 0..5 {
            for y in 0..4 {
                let position = Position::new(x, y);
                if y == 0 || y == 3 || x == 0 || x == 4 {
                    assert_matches!(
                        map.tile_at_position(position).expect("Should not be None"),
                        Tile::Wall
                    );
                } else {
                    assert_matches!(
                        map.tile_at_position(position).expect("Should not be None"),
                        Tile::Floor
                    );
                }
            }
        }
    }

    #[test]
    fn setting_tiles_for_map_updates_the_tile() {
        // arrange
        let mut map = given_a_map_with_a_room_exists(3, 4);

        // act
        map.set_tile_at_position(Position::new(0, 0), Tile::Floor);
        map.set_tile_at_position(Position::new(1, 0), Tile::Floor);
        map.set_tile_at_position(Position::new(2, 2), Tile::Floor);

        // assert
        assert_matches!(
            map.tile_at_position(Position::new(0, 0))
                .expect("Should not be None"),
            Tile::Floor
        );
        assert_matches!(
            map.tile_at_position(Position::new(1, 0))
                .expect("Should not be None"),
            Tile::Floor
        );
        assert_matches!(
            map.tile_at_position(Position::new(2, 0))
                .expect("Should not be None"),
            Tile::Wall
        );

        assert_matches!(
            map.tile_at_position(Position::new(0, 1))
                .expect("Should not be None"),
            Tile::Wall
        );
        assert_matches!(
            map.tile_at_position(Position::new(1, 1))
                .expect("Should not be None"),
            Tile::Floor
        );
        assert_matches!(
            map.tile_at_position(Position::new(2, 1))
                .expect("Should not be None"),
            Tile::Wall
        );

        assert_matches!(
            map.tile_at_position(Position::new(0, 2))
                .expect("Should not be None"),
            Tile::Wall
        );
        assert_matches!(
            map.tile_at_position(Position::new(1, 2))
                .expect("Should not be None"),
            Tile::Floor
        );
        assert_matches!(
            map.tile_at_position(Position::new(2, 2))
                .expect("Should not be None"),
            Tile::Floor
        );

        assert_matches!(
            map.tile_at_position(Position::new(0, 3))
                .expect("Should not be None"),
            Tile::Wall
        );
        assert_matches!(
            map.tile_at_position(Position::new(1, 3))
                .expect("Should not be None"),
            Tile::Wall
        );
        assert_matches!(
            map.tile_at_position(Position::new(2, 3))
                .expect("Should not be None"),
            Tile::Wall
        );
    }
}
