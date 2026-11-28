#[derive(Clone)]
enum Tile {
    Wall,
    Floor
}

struct Map {
    width: i32,
    height: i32,
    tiles: Vec<Tile>
}

fn main() {
    let mut map = Map { 
        width: (10), 
        height: (10),
        tiles: vec![Tile::Floor; 100]
    };

    for y in 0..map.height {
        for x in 0..map.width{
            if y == 0 || y == map.height - 1 || x == 0 || x == map.width -1 {
                map.tiles[(y * map.width + x) as usize] = Tile::Wall;
            }
        }
    }

    for y in 0..map.height {
        for x in 0..map.width {
            match map.tiles[(y * map.width + x) as usize] {
                Tile::Floor => print!("."),
                Tile::Wall => print!("#"),
            }
        }
        
        println!();

    }
}