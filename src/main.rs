#[derive(Clone)]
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

fn main() {
    let map = Map::new(10, 10);

    for y in 0..map.height {
        for x in 0..map.width {
            match map.tile_at_index(x, y) {
                Tile::Floor => print!("."),
                Tile::Wall => print!("#"),
            }
        }

        println!();
    }
}
