mod action;
mod body;
mod entity;
mod generation;
mod map;
mod message_log;
mod offset;
mod player;
mod position;

use crossterm::event::KeyCode;
use map::{Map, Tile};
use player::Player;

use crate::game::{
    action::PlayerAction,
    entity::{Entity, EntityType},
    generation::{
        map_generator::{self, MapGenerator},
        room,
    },
    message_log::MessageLog,
    offset::Offset,
    position::Position,
};

pub struct Game {
    map: Map,
    player: Player,
    turn_count: i32,
    entities: Vec<Entity>,
    message_log: MessageLog,
    game_state: GameState,
}

#[derive(Copy, Clone, PartialEq, Debug)]
pub enum GameState {
    Playing,
    GameOver,
}

#[derive(Debug)]
pub enum Action {
    Quit,
    Movement(Direction),
    Retry,
}

#[derive(Copy, Debug, Clone)]
pub enum Direction {
    Up,
    Down,
    Left,
    Right,
}

#[derive(Debug)]
pub enum Cell {
    Wall,
    Floor,
    Player,
    Entity(char),
}

impl Game {
    pub fn new() -> Self {
        let mut map_generator = MapGenerator::new(100, 30, 135);
        let (map, start_position) = map_generator.generate();
        Self::with_map(map, start_position)
    }

    fn with_map(map: Map, start_position: Position) -> Self {
        Self {
            player: Player::new(start_position.x(), start_position.y()),
            map,
            turn_count: 0,
            entities: vec![],
            message_log: MessageLog::new(3),
            game_state: GameState::Playing,
        }
    }

    pub fn game_state_get(&self) -> GameState {
        self.game_state
    }

    pub fn game_state_set(&mut self, game_state: GameState) {
        self.game_state = game_state;
    }

    pub fn initialize(&mut self) {
        self.add_entity(Entity::new(Position::new(1, 1), EntityType::Zombie));
        self.add_entity(Entity::new(Position::new(4, 4), EntityType::Goblin));
    }

    fn add_entity(&mut self, entity: Entity) {
        self.entities.push(entity);
    }

    fn draw_status_bar(&self) -> String {
        let mut buffer = String::new();
        buffer += &format!("Turn: {}\n\r", self.turn_count);
        buffer += &format!("HP: {}\n\r", self.player.health_points());
        buffer += &format!("Adjacent monsters: {}\n\r", self.adjacent_monster_count());

        for (entity_id, entity) in self.entities.iter().enumerate() {
            buffer += &format!(
                "{} #{}: AP: {}\n\r",
                entity.glyph(),
                entity_id,
                entity.action_points()
            );
        }

        let msg = self.message_log.to_string();
        buffer += &format!("Log\n\r{msg}");

        buffer
    }

    fn draw_playing(&self) -> String {
        let mut buffer = String::new();

        for y in 0..self.map.height() {
            for x in 0..self.map.width() {
                let cell = self
                    .cell_at(Position::new(x, y))
                    .expect("Draw is indexing outside the map");
                match cell {
                    Cell::Player => buffer.push('@'),
                    Cell::Wall => buffer.push('▓'),
                    Cell::Floor => buffer.push('·'),
                    Cell::Entity(c) => buffer.push(c),
                }
            }

            buffer.push('\n');
            buffer.push('\r');
        }

        buffer.push('\n');
        buffer.push('\r');

        buffer += &self.draw_status_bar();

        buffer.push('\n');
        buffer.push('\r');

        buffer
    }

    fn draw_game_over(&self) -> String {
        let turns = self.turn_count;

        [
            "=====================",
            "      GAME OVER      ",
            "=====================",
            "",
            &format!("Turns survived: {turns}"),
            "",
            "[q] Quit    [r] Retry",
        ]
        .join("\n\r")
    }

    pub fn draw(&self) -> String {
        match self.game_state_get() {
            GameState::Playing => self.draw_playing(),
            GameState::GameOver => self.draw_game_over(),
        }
    }

    pub fn update(&mut self, action: Action) {
        let mut turn_increase = false;

        match action {
            Action::Movement(direction) => {
                if let Some((_, message)) = self.move_player(direction) {
                    turn_increase = true;

                    if let Some(message_text) = message {
                        self.message_log.add_message(message_text);
                    }
                }
            }
            Action::Quit => (),
            Action::Retry => (),
        }

        if turn_increase {
            self.turn_count += 1;
            self.update_entities();
        }

        if self.player.is_dead() {
            self.game_state_set(GameState::GameOver);
        }
    }

    fn update_entities(&mut self) {
        // Perform actions
        for index in 0..self.entities.len() {
            let entity = self.entities.get_mut(index).expect("Index out of range");

            let distance_to_player = self.player.position() - entity.position();

            if distance_to_player.is_adjacent() {
                let attacked = entity.try_attack(self.player.body_mut());
                if attacked {
                    self.message_log
                        .add_message(format!("{} attacked player", entity.entity_type()));
                }
            } else {
                // Not adjacent to player, move entity
                let _next_position = self.move_entity(index, distance_to_player);
                // TODO: Why do we capture this? Perhaps some monsters can do multiple actions in a turn?
            }
        }

        // Sleep monsters
        for index in self.entities.iter_mut() {
            index.sleep();
        }
    }

    pub fn key_to_action(&self, key: KeyCode) -> Option<Action> {
        match self.game_state_get() {
            GameState::GameOver => match key {
                KeyCode::Char('q') => Some(Action::Quit),
                KeyCode::Char('r') => Some(Action::Retry),
                _ => None,
            },
            GameState::Playing => match key {
                KeyCode::Char('w') => Some(Action::Movement(Direction::Up)),
                KeyCode::Char('s') => Some(Action::Movement(Direction::Down)),
                KeyCode::Char('a') => Some(Action::Movement(Direction::Left)),
                KeyCode::Char('d') => Some(Action::Movement(Direction::Right)),
                KeyCode::Char('q') => Some(Action::Quit),
                _ => None,
            },
        }
    }

    fn adjacent_monster_count(&self) -> usize {
        let player_position = self.player.position();

        self.entities
            .iter()
            .filter(|e| (player_position - e.position()).is_adjacent())
            .count()
    }

    #[cfg(test)]
    fn move_player_to(&mut self, position: Position) -> bool {
        if self.map.is_walkable(position) {
            self.player.move_to(position);
            return true;
        }
        false
    }

    fn entity_at(&self, position: Position) -> Option<&Entity> {
        self.entities.iter().find(|f| f.is_at(position))
    }

    fn entity_at_index(&self, position: Position) -> Option<usize> {
        self.entities
            .iter()
            .enumerate()
            .find(|f| f.1.is_at(position))
            .map(|f| f.0)
    }

    fn move_player(&mut self, direction: Direction) -> Option<(PlayerAction, Option<String>)> {
        let next_position = self.player.position_in_direction(direction);

        if let Some(index) = self.entity_at_index(next_position) {
            let entity_type = self
                .entities
                .get(index)
                .expect("Should exist")
                .entity_type();

            let body = self
                .entities
                .get_mut(index)
                .expect("Should exist")
                .body_mut();

            self.player.attack(body);

            if body.is_dead() {
                self.entities.remove(index);
                return Some((
                    PlayerAction::Attacked,
                    Some(format!("Player killed {entity_type}")),
                ));
            }
            return Some((
                PlayerAction::Attacked,
                Some(format!("Player attacked {entity_type}")),
            ));
        } else if self.map.is_walkable(next_position) {
            self.player.move_to(next_position);
            return Some((PlayerAction::Moved, None));
        }
        None
    }

    fn move_entity(&mut self, entity_index: usize, offset: Offset) -> Option<Position> {
        let entity = self.entities.get(entity_index)?;
        let position = entity.position();
        let player_position = self.player.position();

        let next_position = if offset.dy().signum() != 0 {
            Position::new(position.x(), position.y() + offset.dy().signum())
        } else if offset.dx().signum() != 0 {
            Position::new(position.x() + offset.dx().signum(), position.y())
        } else {
            return None;
        };

        if self.entity_at(next_position).is_none()
            && self.map.is_walkable(next_position)
            && player_position != next_position
        {
            let entity_to_update = self.entities.get_mut(entity_index)?;
            let could_move = entity_to_update.try_move_to(next_position);
            match could_move {
                true => return Some(next_position),
                false => return None,
            }
        }

        None
    }

    fn cell_at(&self, position: Position) -> Option<Cell> {
        if self.player.player_is_at(position) {
            return Some(Cell::Player);
        }

        if let Some(entity) = self.entity_at(position) {
            return Some(Cell::Entity(entity.glyph()));
        }

        match self.map.tile_at_position(position) {
            Some(tile) => match tile {
                Tile::Floor => Some(Cell::Floor),
                Tile::Wall => Some(Cell::Wall),
            },
            None => None,
        }
    }
}

impl Default for Game {
    fn default() -> Self {
        Game::new()
    }
}

#[cfg(test)]
mod tests {
    use std::assert_matches;

    use super::*;

    fn given_playing_a_game() -> Game {
        let mut map = Map::new(20, 10);
        let room = room::Room::new(Position::new(1, 1), Position::new(18, 8));
        map.carve_room(&room);
        let game = Game::with_map(map, Position::new(1, 1));
        game
    }

    fn given_goblin_exists_at(game: &mut Game, x: i32, y: i32) -> usize {
        let goblin = Entity::new(Position::new(x, y), EntityType::Goblin);
        let handle_id = game.entities.len();
        game.add_entity(goblin);
        handle_id
    }

    fn given_zombie_exists_at(game: &mut Game, x: i32, y: i32, health: Option<i32>) -> usize {
        let mut goblin = Entity::new(Position::new(x, y), EntityType::Zombie);

        if let Some(health) = health {
            goblin.body_mut().set_health(health);
        }

        let handle_id = game.entities.len();
        game.add_entity(goblin);
        handle_id
    }

    fn given_player_is_at(game: &mut Game, x: i32, y: i32) {
        assert!(game.move_player_to(Position::new(x, y)));
    }

    fn given_entities_are_updated(game: &mut Game) {
        game.update_entities();
    }

    fn given_players_health_is(game: &mut Game, health: i32) {
        game.player.body_mut().set_health(health);
    }

    fn given_game_state_is(game: &mut Game, game_state: GameState) {
        game.game_state_set(game_state);
    }

    fn when_entities_are_updated(game: &mut Game) {
        game.update_entities();
    }

    fn when_player_moves(game: &mut Game, direction: Direction) {
        game.update(Action::Movement(direction));
    }

    fn when_entity_moves(game: &mut Game, entity_handle: usize, offset: Offset) {
        game.move_entity(entity_handle, offset);
    }

    fn when_pressing_key(game: &Game, key: KeyCode) -> Option<Action> {
        game.key_to_action(key)
    }

    fn then_the_entity_is_at_position(game: &Game, entity_handle: usize, x: i32, y: i32) {
        let goblin = game
            .entities
            .get(entity_handle)
            .expect("Failed to get goblin");

        assert_eq!(Position::new(x, y), goblin.position());
    }

    fn then_the_player_is_at_position(game: &Game, x: i32, y: i32) {
        assert!(game.player.player_is_at(Position::new(x, y)));
    }

    fn then_no_entities_of_type_exists(game: &Game, entity_type: EntityType) {
        assert_eq!(
            0,
            game.entities
                .iter()
                .filter(|f| f.entity_type() == entity_type)
                .count()
        );
    }

    fn then_the_turn_counter_is_at(game: &Game, turn: i32) {
        assert_eq!(turn, game.turn_count);
    }

    fn then_player_has_health_point(game: &Game, health_points: i32) {
        assert_eq!(health_points, game.player.health_points());
    }

    fn then_the_message_log_contains_messages(game: &Game, expected_messages: Vec<&str>) {
        let message_log = game.message_log.get_messages();
        assert_eq!(expected_messages.len(), message_log.len());

        for (index, expected_message) in expected_messages.iter().enumerate() {
            assert_eq!(
                expected_message,
                message_log.get(index).expect("Should exist")
            );
        }
    }

    fn then_game_state_is(game: &Game, game_state: GameState) {
        assert_eq!(game_state, game.game_state_get());
    }
    fn then_nothing_happends(action: Option<Action>) {
        assert_matches!(action, None);
    }

    fn then_game_is_restarted(action: Option<Action>) {
        assert_matches!(action, Some(Action::Retry))
    }

    #[test]
    fn zero_health_points_means_game_over() {
        /*
          0 1 2
        0 ▓▓▓▓▓
        1 . . .
        2 . @ . 1. Moves, 3. Attacks monster, 5. Attacks monster
        3 . . .
        4 . g . 2. Attacks player 20 -> 18, 4. Waits, 6. Attacks player 18 -> 16
         */
        // Arrange
        let mut game = given_playing_a_game();
        given_player_is_at(&mut game, 1, 2);
        given_goblin_exists_at(&mut game, 1, 4);
        given_players_health_is(&mut game, 1);

        // Act -> Kills player
        when_player_moves(&mut game, Direction::Down);

        // Assert
        then_game_state_is(&game, GameState::GameOver);
    }

    #[test]
    fn attacks_are_added_to_message_log() {
        // Attack
        let mut game = given_playing_a_game();
        given_player_is_at(&mut game, 1, 2);
        given_zombie_exists_at(&mut game, 2, 2, None);

        // Act
        when_entities_are_updated(&mut game);

        // Assert
        then_the_message_log_contains_messages(&game, vec!["Zombie attacked player"]);
    }

    #[test]
    fn movement_disabled_when_game_over() {
        // Attack
        let mut game = given_playing_a_game();
        given_game_state_is(&mut game, GameState::GameOver);

        // Act
        let w_action = when_pressing_key(&game, KeyCode::Char('w'));
        let r_action = when_pressing_key(&game, KeyCode::Char('r'));

        // Assert
        then_nothing_happends(w_action);
        then_game_is_restarted(r_action);
    }

    #[test]
    fn adjacent_zombie_attacks_every_other_turn() {
        /*
          0 1 2
        0 ▓▓▓▓▓
        1 . . .
        2 . @ . 1. Moves, 3. Attacks monster, 5. Attacks monster
        3 . . .
        4 . g . 2. Attacks player 20 -> 18, 4. Waits, 6. Attacks player 18 -> 16

         */
        // Arrange
        let mut game = given_playing_a_game();
        given_player_is_at(&mut game, 1, 2);
        given_zombie_exists_at(&mut game, 1, 4, Some(30));

        // Act
        when_player_moves(&mut game, Direction::Down);
        when_player_moves(&mut game, Direction::Down);
        when_player_moves(&mut game, Direction::Down);

        // Assert
        then_player_has_health_point(&game, 16);
    }

    #[test]
    fn adjacent_goblin_attacks_player_and_lowers_hp() {
        /*
          0 1 2
        0 ▓▓▓▓▓
        1 . . .
        2 . @ .
        3 . g . Attacks player
         */
        // Arrange
        let mut game = given_playing_a_game();
        given_player_is_at(&mut game, 1, 2);
        given_goblin_exists_at(&mut game, 1, 3);

        // Act
        given_entities_are_updated(&mut game);

        // Assert
        then_player_has_health_point(&game, 18);
    }

    #[test]
    fn monster_does_not_walk_on_player() {
        /*
          0 1 2
        0 ▓▓▓▓▓
        1 . . .
        2 . @ .
        3 . g . Can't move onto player
         */
        // Arrange
        let mut game = given_playing_a_game();
        given_player_is_at(&mut game, 1, 2);
        let entity_handle = given_goblin_exists_at(&mut game, 1, 3);

        // Act
        when_entity_moves(&mut game, entity_handle, Offset::new(0, -1));

        // Assert
        then_the_entity_is_at_position(&game, entity_handle, 1, 3);
    }

    #[test]
    fn killing_monster_removes_it() {
        // Arrange
        let mut game = given_playing_a_game();
        given_player_is_at(&mut game, 2, 2);
        given_zombie_exists_at(&mut game, 2, 3, Some(1));
        given_goblin_exists_at(&mut game, 7, 7);

        // Act
        when_player_moves(&mut game, Direction::Down);

        // Then
        then_no_entities_of_type_exists(&game, EntityType::Zombie);
        then_the_turn_counter_is_at(&game, 1);
    }

    #[test]
    fn zombies_move_on_every_other_turn() {
        /*
        0 ▓▓▓▓▓
        1 . . .
        2 . . . moves up x 2
        3 . @ .
        4 . . .
        5 . g . moves up x 2
        6 . . .
        7 . z . moves up x 1
         */

        // Arrange
        let mut game = given_playing_a_game();
        given_player_is_at(&mut game, 3, 3);
        let goblin_handle = given_goblin_exists_at(&mut game, 3, 5);
        let zombie_handle = given_zombie_exists_at(&mut game, 3, 7, None);

        // Act
        game.update(Action::Movement(Direction::Up));
        game.update(Action::Movement(Direction::Up));

        // Assert
        then_the_player_is_at_position(&game, 3, 1);
        then_the_entity_is_at_position(&game, goblin_handle, 3, 3);
        then_the_entity_is_at_position(&game, zombie_handle, 3, 6);
    }

    #[test]
    fn adjacent_monsters_counted() {
        // Arrange
        let mut game = given_playing_a_game();
        given_goblin_exists_at(&mut game, 3, 3);
        given_goblin_exists_at(&mut game, 5, 3);
        given_goblin_exists_at(&mut game, 7, 4);

        given_player_is_at(&mut game, 4, 3);

        // Act
        let adjacent_monsters = game.adjacent_monster_count();

        // Assert
        assert_eq!(2, adjacent_monsters);
    }

    #[test]
    fn entity_follows_player_up() {
        // Arrange
        let mut game = given_playing_a_game();
        let goblin_handle = given_goblin_exists_at(&mut game, 5, 5);
        given_player_is_at(&mut game, 5, 4);

        // Act
        when_player_moves(&mut game, Direction::Up);

        // Assert
        then_the_entity_is_at_position(&game, goblin_handle, 5, 4);
    }

    #[test]
    fn entity_follows_player_right() {
        // Arrange
        let mut game = given_playing_a_game();
        let goblin_handle = given_goblin_exists_at(&mut game, 5, 5);
        given_player_is_at(&mut game, 6, 5);

        // Act
        when_player_moves(&mut game, Direction::Right);

        // Assert
        then_the_entity_is_at_position(&game, goblin_handle, 6, 5);
    }

    #[test]
    fn entity_does_not_move_when_adjacent() {
        // Arrange
        /*
        . . . .
        . g . .
        . . @ . Moves up
        . . . .
         */
        let mut game = given_playing_a_game();
        let goblin_handle = given_goblin_exists_at(&mut game, 4, 4);
        given_player_is_at(&mut game, 5, 5);

        // Act
        when_player_moves(&mut game, Direction::Up);

        // Assert
        then_the_entity_is_at_position(&game, goblin_handle, 4, 4);
    }

    #[test]
    fn entity_can_not_move_into_another_entity() {
        // Arrange
        /*
        . . . .
        b a . .
        . . @ . Moves up
        . . . .
         */
        let mut game = given_playing_a_game();
        let goblin_handle_a = given_goblin_exists_at(&mut game, 4, 4);
        let goblin_handle_b = given_goblin_exists_at(&mut game, 3, 4);

        given_player_is_at(&mut game, 5, 5);

        // Act
        when_player_moves(&mut game, Direction::Up);

        // Assert
        then_the_entity_is_at_position(&game, goblin_handle_a, 4, 4);
        then_the_entity_is_at_position(&game, goblin_handle_b, 3, 4);
    }

    #[test]
    fn entity_does_not_move_if_player_does_not_move() {
        // Arrange
        /*
        ▓ . . .
        ▓ . . .
        ▓ @ . g Tries move left, can't
        ▓ . . .
         */
        let mut game = given_playing_a_game();
        let goblin_handle_g = given_goblin_exists_at(&mut game, 3, 4);

        given_player_is_at(&mut game, 1, 4);

        // Act
        when_player_moves(&mut game, Direction::Left);

        // Assert
        then_the_entity_is_at_position(&game, goblin_handle_g, 3, 4);
    }

    #[test]
    fn player_can_not_move_into_wall() {
        // Arrange
        let mut game = given_playing_a_game();

        // Act
        game.move_player(Direction::Left);
        game.move_player(Direction::Up);

        // Assert
        assert_matches!(
            game.cell_at(Position::new(1, 1))
                .expect("Should not be none"),
            Cell::Player
        );
    }

    #[test]
    fn cell_at_returns_glyph() {
        let default_position = Position::new(2, 2);
        let mut game = given_playing_a_game();
        game.add_entity(Entity::new(default_position, EntityType::Goblin));

        // Act
        let cell_option = game.cell_at(default_position);

        // Assert
        match cell_option {
            Some(Cell::Entity(g)) => assert_eq!('g', g),
            _ => panic!(),
        }
    }

    #[test]
    fn moving_into_enemy_attacks_it() {
        // Arrange
        let mut game = given_playing_a_game();

        game.move_player_to(Position::new(2, 2));
        game.add_entity(Entity::new(Position::new(1, 2), EntityType::Goblin));
        game.add_entity(Entity::new(Position::new(2, 1), EntityType::Goblin));

        // Act
        let can_move_left = game.move_player(Direction::Left);
        let can_move_up = game.move_player(Direction::Up);

        // Assert
        assert_matches!(
            can_move_left.expect("Should not be None"),
            (PlayerAction::Attacked, _)
        );
        assert_matches!(
            can_move_up.expect("Should not be None"),
            (PlayerAction::Attacked, _)
        );
        assert_matches!(
            game.cell_at(Position::new(2, 2))
                .expect("Should not be None"),
            Cell::Player
        );
    }

    #[test]
    fn move_player_from_default_location_reveals_floor() {
        // Arrange
        let mut game = given_playing_a_game();
        game.move_player_to(Position::new(4, 4));

        // Act

        // Assert
        assert_matches!(
            game.cell_at(Position::new(3, 3))
                .expect("Should not be None"),
            Cell::Floor
        );
        assert_matches!(
            game.cell_at(Position::new(4, 4))
                .expect("Should not be None"),
            Cell::Player
        );
    }

    #[test]
    fn key_w_returns_action_move_up() {
        let game = Game::new();

        let action = game.key_to_action(KeyCode::Char('w'));

        assert_matches!(action, Some(Action::Movement(Direction::Up)));
    }
}
