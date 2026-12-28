use crate::game::position::Position;

pub struct Room {
    top_left: Position,
    bottom_right: Position,
}

impl Room {
    pub fn new(top_left: Position, bottom_right: Position) -> Self {
        Room {
            top_left,
            bottom_right,
        }
    }

    pub fn width(&self) -> i32 {
        (self.bottom_right - self.top_left).dx() + 1
    }

    pub fn height(&self) -> i32 {
        (self.bottom_right - self.top_left).dy() + 1
    }

    pub fn left(&self) -> i32 {
        self.top_left.x()
    }

    pub fn right(&self) -> i32 {
        self.bottom_right.x()
    }

    pub fn top(&self) -> i32 {
        self.top_left.y()
    }

    pub fn bottom(&self) -> i32 {
        self.bottom_right.y()
    }

    pub fn center(&self) -> Position {
        let offset = self.bottom_right - self.top_left;
        let half_x = offset.dx() / 2;
        let half_y = offset.dy() / 2;

        Position::new(self.left() + half_x, self.top() + half_y)
    }

    pub fn intersects(&self, other: &Room) -> bool {
        if self.right() < other.left() || self.left() > other.right() {
            return false;
        } else if self.top() > other.bottom() || self.bottom() < other.top() {
            return false;
        } else {
            return true;
        }
    }
}

#[cfg(test)]
mod tests {
    use crate::game::{generation::room::Room, position::Position};

    #[test]
    fn square_room_has_correct_width_and_height() {
        // Arrange
        let room = Room::new(Position::new(1, 1), Position::new(5, 5));

        // Assert
        assert_eq!(5, room.width());
        assert_eq!(5, room.height());
    }

    #[test]
    fn rectangular_room_has_correct_width_and_height() {
        // Arrange
        let room = Room::new(Position::new(1, 1), Position::new(10, 5));

        // Assert
        assert_eq!(10, room.width());
        assert_eq!(5, room.height());
    }

    #[test]
    fn center_when_width_and_hight_is_uneven() {
        /*
          0 1 2 3 4 5 6 7 8 9
        0 ▓ ▓ ▓ ▓ ▓ ▓ ▓ ▓ ▓ ▓
        1 ▓ +-------+ . . . .
        2 ▓ | . c . | . . . .
        3 ▓ +-------+ . . . .
        4 ▓ . . . . . . . . .
        5 ▓ . . . . . . . . .
         */
        let room = Room::new(Position::new(1, 1), Position::new(5, 3));

        let center = room.center();

        assert_eq!(Position::new(3, 2), center);
    }

    #[test]
    fn center_when_width_and_hight_is_even() {
        /*
          0 1 2 3 4 5 6 7 8 9
        0 ▓ ▓ ▓ ▓ ▓ ▓ ▓ ▓ ▓ ▓
        1 ▓ +---------+ . . .
        2 ▓ | . c . . | . . .
        3 ▓ | . . . . | . . .
        4 ▓ +---------+ . . .
        5 ▓ . . . . . . . . .
         */
        let room = Room::new(Position::new(1, 1), Position::new(6, 4));

        let center = room.center();

        assert_eq!(Position::new(3, 2), center);
    }

    #[test]
    fn two_rooms_not_intersecting() {
        /*
          0 1 2 3 4 5 6 7 8 9
        0 ▓ ▓ ▓ ▓ ▓ ▓ ▓ ▓ ▓ ▓
        1 ▓ + - - + . + - - +
        2 ▓ | . . | . | . . |
        3 ▓ + - - + . | . . |
        4 ▓ . . . . . + - - +
        5 ▓ ▓ ▓ ▓ ▓ ▓ ▓ ▓ ▓ ▓
         */
        let room_a = Room::new(Position::new(1, 1), Position::new(4, 4));
        let room_b = Room::new(Position::new(6, 1), Position::new(9, 4));

        let intersects = room_a.intersects(&room_b);

        assert_eq!(false, intersects);
    }

    #[test]
    fn two_rooms_not_intersecting_top_bottom() {
        /*
          0 1 2 3 4 5 6 7 8 9
        0 ▓ ▓ ▓ ▓ ▓ ▓ ▓ ▓ ▓ ▓
        1 ▓ . . +---+ . . . .
        2 ▓ . . | . | . . . .
        3 ▓ . . +---+ . . . . .
        4 ▓ . . . . . . . . .
        5 ▓ . . +---+ . . . .
        6 ▓ . . | . | . . . .
        7 ▓ . . +---+ . . . .
         */
        let room_a = Room::new(Position::new(3, 1), Position::new(5, 3));
        let room_b = Room::new(Position::new(3, 5), Position::new(5, 7));

        let intersects = room_a.intersects(&room_b);

        assert_eq!(false, intersects);
    }

    #[test]
    fn two_rooms_intersecting_bottom_right_and_top_left() {
        /*
          0 1 2 3 4 5 6 7 8 9
        0 ▓ ▓ ▓ ▓ ▓ ▓ ▓ ▓ ▓ ▓
        1 ▓ +-----+-+-------+
        2 ▓ | . . | | . . . |
        3 ▓ +-----|-+ . . . |
        4 ▓ . . . +---------+
        5 ▓ ▓ ▓ ▓ ▓ ▓ ▓ ▓ ▓ ▓
         */
        let room_a = Room::new(Position::new(1, 1), Position::new(5, 3));
        let room_b = Room::new(Position::new(4, 1), Position::new(9, 4));

        let a_intersects_b = room_a.intersects(&room_b);
        let b_intersects_a = room_b.intersects(&room_a);

        assert_eq!(true, a_intersects_b);
        assert_eq!(true, b_intersects_a);
    }

    #[test]
    fn two_rooms_intersecting_top_right_and_bottom_left() {
        /*
          0 1 2 3 4 5 6 7 8 9
        0 ▓ ▓ ▓ ▓ ▓ ▓ ▓ ▓ ▓ ▓
        1 ▓ . . +-------+ . .
        2 ▓ . . | . . . | . .
        3 ▓ +---|-+ . . | . .
        4 ▓ | . +-|-----+ . .
        5 ▓ +-----+ . . . . .
         */
        let room_a = Room::new(Position::new(1, 3), Position::new(4, 5));
        let room_b = Room::new(Position::new(3, 1), Position::new(7, 4));

        let a_intersects_b = room_a.intersects(&room_b);
        let b_intersects_a = room_b.intersects(&room_a);

        assert_eq!(true, a_intersects_b);
        assert_eq!(true, b_intersects_a);
    }

    #[test]
    fn two_rooms_on_top_intersects() {
        let room_a = Room::new(Position::new(1, 3), Position::new(4, 7));
        let room_b = Room::new(Position::new(1, 3), Position::new(4, 7));

        let a_intersects_b = room_a.intersects(&room_b);
        let b_intersects_a = room_b.intersects(&room_a);

        assert_eq!(true, a_intersects_b);
        assert_eq!(true, b_intersects_a);
    }

    #[test]
    fn room_inside_another_intersects() {
        /*
          0 1 2 3 4 5 6 7 8 9
        0 ▓ ▓ ▓ ▓ ▓ ▓ ▓ ▓ ▓ ▓
        1 ▓ +-----------+ . .
        2 ▓ | . +---+ . | . .
        3 ▓ | . | . | . | . .
        4 ▓ | . +---+ . | . .
        5 ▓ +-----------+ . .
         */
        let room_a = Room::new(Position::new(1, 1), Position::new(7, 5));
        let room_b = Room::new(Position::new(3, 2), Position::new(5, 4));

        let a_intersects_b = room_a.intersects(&room_b);
        let b_intersects_a = room_b.intersects(&room_a);

        assert_eq!(true, a_intersects_b);
        assert_eq!(true, b_intersects_a);
    }

    #[test]
    fn rooms_sharing_a_column_intersect() {
        /*
        These rooms would both carve 4,1 -> 4,4
          0 1 2 3 4 5 6 7 8 9
        0 ▓ ▓ ▓ ▓ ▓ ▓ ▓ ▓ ▓ ▓
        1 ▓ +-----+-----+ . .
        2 ▓ | . . | . . | . .
        3 ▓ | . . | . . | . .
        4 ▓ +-----+-----+ . .
        5 ▓ . . . . . . . . .
         */
        let room_a = Room::new(Position::new(1, 1), Position::new(4, 4));
        let room_b = Room::new(Position::new(4, 1), Position::new(7, 4));

        let a_intersects_b = room_a.intersects(&room_b);
        let b_intersects_a = room_b.intersects(&room_a);

        assert_eq!(true, a_intersects_b);
        assert_eq!(true, b_intersects_a);
    }

    #[test]
    fn touching_rooms_does_intersect() {
        /*
          These rooms would carve 4,1 -> 4,4 and 5,1 -> 5,4
          creating a big room from 1,1 -> 7,4
          0 1 2 3 4 5 6 7 8 9
        0 ▓ ▓ ▓ ▓ ▓ ▓ ▓ ▓ ▓ ▓
        1 ▓ +-----+ +---+ . .
        2 ▓ | . . | | . | . .
        3 ▓ | . . | | . | . .
        4 ▓ +-----+ +---+ . .
        5 ▓ . . . . . . . . .
         */
        let room_a = Room::new(Position::new(1, 1), Position::new(4, 4));
        let room_b = Room::new(Position::new(5, 1), Position::new(7, 4));

        let a_intersects_b = room_a.intersects(&room_b);
        let b_intersects_a = room_b.intersects(&room_a);

        assert_eq!(false, a_intersects_b);
        assert_eq!(false, b_intersects_a);
    }
}
