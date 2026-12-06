pub struct Offset {
    dx: i32,
    dy: i32,
    is_adjacent: bool,
}

impl Offset {
    pub fn new(dx: i32, dy: i32) -> Self {
        Self {
            dx,
            dy,
            is_adjacent: (dx.abs() == 1 && dy == 0) || (dy.abs() == 1 && dx == 0),
        }
    }

    pub fn dx(&self) -> i32 {
        self.dx
    }

    pub fn dy(&self) -> i32 {
        self.dy
    }

    pub fn is_adjacent(&self) -> bool {
        self.is_adjacent
    }
}

#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn adjacent_offsets() {
        /*
          - - -
        - - + - -
        - + x + -
        - - + - -
          - - -
         */
        // Diagoly but not directly adjacent
        assert!(!Offset::new(-1, 1).is_adjacent());
        assert!(!Offset::new(1, 1).is_adjacent());
        assert!(!Offset::new(-1, -1).is_adjacent());
        assert!(!Offset::new(1, -1).is_adjacent());

        // On top
        assert!(!Offset::new(0, 0).is_adjacent());

        // Adjacent in one axis but not the other
        assert!(!Offset::new(1, 5).is_adjacent());
        assert!(!Offset::new(5, 1).is_adjacent());

        assert!(Offset::new(0, 1).is_adjacent());
        assert!(Offset::new(-1, 0).is_adjacent());
        assert!(Offset::new(1, 0).is_adjacent());
        assert!(Offset::new(0, -1).is_adjacent());
    }
}
