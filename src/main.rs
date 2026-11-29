#[derive(Clone, Debug)]
enum Tile {
    Wall,
    Floor,
}

struct Map {
    width: i32,
    height: i32,
    tiles: Vec<Tile>,
}

impl Map {
    fn new(width: i32, height: i32) -> Self {
        let mut map = Self {
            width,
            height,
            tiles: vec![Tile::Floor; (width * height) as usize],
        };

        for y in 0..height {
            for x in 0..width {
                if y == 0 || y == height - 1 || x == 0 || x == width - 1 {
                    map.set_tile_at_index(x, y, Tile::Wall);
                }
            }
        }

        map
    }

    fn index(&self, x: i32, y: i32) -> usize {
        (y * self.width + x) as usize
    }

    fn tile_at_index(&self, x: i32, y: i32) -> &Tile {
        &self.tiles[self.index(x, y)]
    }

    fn set_tile_at_index(&mut self, x: i32, y: i32, tile_type: Tile) {
        let i = self.index(x, y);
        self.tiles[i] = tile_type;
    }
}

struct Player {
    x: i32,
    y: i32,
}

impl Player {
    fn new(x: i32, y: i32) -> Self {
        Self { x, y }
    }

    fn play_is_at(&self, x: i32, y: i32) -> bool {
        x == self.x && y == self.y
    }
}

struct Game {
    map: Map,
    player: Player,
}

impl Game {
    fn new() -> Self {
        Self {
            map: Map::new(10, 10),
            player: Player::new(3, 3),
        }
    }

    fn draw(&self) {
        for y in 0..self.map.height {
            for x in 0..self.map.width {
                if self.player.play_is_at(x, y) {
                    print!("@");
                    continue;
                }

                match self.map.tile_at_index(x, y) {
                    Tile::Floor => print!("."),
                    Tile::Wall => print!("#"),
                }
            }

            println!();
        }
    }
}

fn main() {
    let game = Game::new();
    game.draw();
}

#[cfg(test)]
mod tests {
    use std::assert_matches;

    use super::*;

    #[test]
    fn x_and_y_is_translated_to_correct_index_position() {
        // arrange
        let map = Map::new(5, 4);

        // act

        // assert
        for x in 0..5 {
            for y in 0..4 {
                assert_eq!((x + (y * 5)) as usize, map.index(x, y));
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
                if y == 0 || y == 3 || x == 0 || x == 4 {
                    assert_matches!(map.tile_at_index(x, y), Tile::Wall);
                } else {
                    assert_matches!(map.tile_at_index(x, y), Tile::Floor);
                }
            }
        }
    }

    #[test]
    fn setting_tiles_for_map_updates_the_tile() {
        // arrange
        let mut map = Map::new(3, 4);

        // act
        map.set_tile_at_index(0, 0, Tile::Floor);
        map.set_tile_at_index(1, 0, Tile::Floor);
        map.set_tile_at_index(2, 2, Tile::Floor);

        // assert
        assert_matches!(map.tile_at_index(0, 0), Tile::Floor);
        assert_matches!(map.tile_at_index(1, 0), Tile::Floor);
        assert_matches!(map.tile_at_index(2, 0), Tile::Wall);

        assert_matches!(map.tile_at_index(0, 1), Tile::Wall);
        assert_matches!(map.tile_at_index(1, 1), Tile::Floor);
        assert_matches!(map.tile_at_index(2, 1), Tile::Wall);

        assert_matches!(map.tile_at_index(0, 2), Tile::Wall);
        assert_matches!(map.tile_at_index(1, 2), Tile::Floor);
        assert_matches!(map.tile_at_index(2, 2), Tile::Floor);

        assert_matches!(map.tile_at_index(0, 3), Tile::Wall);
        assert_matches!(map.tile_at_index(1, 3), Tile::Wall);
        assert_matches!(map.tile_at_index(2, 3), Tile::Wall);
    }
}
