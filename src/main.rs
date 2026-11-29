use std::io;

#[derive(Clone, Debug)]
enum Tile {
    Wall,
    Floor,
}

#[derive(Debug)]
enum Cell {
    Wall,
    Floor,
    Player,
}

enum Direction {
    Up,
    Down,
    Left,
    Right,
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

    fn is_walkable(&self, x: i32, y: i32) -> bool {
        let tile = self.tile_at_index(x, y);
        match tile {
            Tile::Wall => false,
            Tile::Floor => true,
        }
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

    fn player_is_at(&self, x: i32, y: i32) -> bool {
        x == self.x && y == self.y
    }

    fn move_to(&mut self, x: i32, y: i32) {
        self.x = x;
        self.y = y;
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

    fn move_player_to(&mut self, x: i32, y: i32) {
        if self.map.is_walkable(x, y) {
            self.player.move_to(x, y);
        }
    }

    fn cell_at(&self, x: i32, y: i32) -> Cell {
        if self.player.player_is_at(x, y) {
            return Cell::Player;
        }

        match self.map.tile_at_index(x, y) {
            Tile::Floor => Cell::Floor,
            Tile::Wall => Cell::Wall,
        }
    }

    fn draw(&self) -> String {
        let mut buffer = String::new();

        for y in 0..self.map.height {
            for x in 0..self.map.width {
                let cell = self.cell_at(x, y);
                match cell {
                    Cell::Player => buffer.push('@'),
                    Cell::Wall => buffer.push('#'),
                    Cell::Floor => buffer.push('.'),
                }
            }

            buffer.push('\n');
        }

        buffer
    }

    fn move_player(&mut self, direction: Direction) {
        match direction {
            Direction::Up => self.move_player_to(self.player.x, self.player.y - 1),
            Direction::Down => self.move_player_to(self.player.x, self.player.y + 1),
            Direction::Left => self.move_player_to(self.player.x - 1, self.player.y),
            Direction::Right => self.move_player_to(self.player.x + 1, self.player.y),
        }
    }
}

fn main() {
    let mut game = Game::new();
    let stdin = io::stdin();
    loop {
        let screen = game.draw();
        print!("{screen}");

        let mut input_buffer = String::new();
        let read_result = stdin.read_line(&mut input_buffer);

        match read_result {
            Ok(0) => break,
            Ok(_) => (),
            Err(e) => {
                eprintln!("{e}");
                break;
            }
        }

        let trimmed_input = input_buffer.trim();

        match trimmed_input {
            "w" => game.move_player(Direction::Up),
            "s" => game.move_player(Direction::Down),
            "a" => game.move_player(Direction::Left),
            "d" => game.move_player(Direction::Right),
            "q" => break,
            _ => println!("Failed to parse character {trimmed_input}"),
        }
    }
}

#[cfg(test)]
mod tests {
    use std::assert_matches;

    use super::*;

    #[test]
    fn player_can_not_move_into_wall() {
        // Arrange
        let mut game = Game::new();
        game.move_player_to(1, 1);

        // Act
        game.move_player(Direction::Left);
        game.move_player(Direction::Up);

        // Assert
        assert_matches!(game.cell_at(1, 1), Cell::Player);
    }

    #[test]
    fn move_player_from_default_location_reveals_floor() {
        // Arrange
        let mut game = Game::new();
        game.move_player_to(4, 4);

        // Act

        // Assert
        assert_matches!(game.cell_at(3, 3), Cell::Floor);
        assert_matches!(game.cell_at(4, 4), Cell::Player);
    }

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
