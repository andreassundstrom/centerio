# centerio roadmap

A turn-based terminal roguelike, built step by step to learn Rust.
Each milestone is small and runnable on its own.

Before each review: `cargo fmt`, `cargo clippy --all-targets`, `cargo test`.

## Milestones

- [x] **1. Map as data, printed with `println!`**
  `struct`, `enum`, `impl`, `match`, `Vec` with `y * width + x` indexing, `for` loops.
  Book ch. 4 (ownership), 5, 6, 8.1.

- [x] **Bonus: unit tests** (pulled forward from milestone 7)
  `#[cfg(test)]`, `mod tests`, `use super::*`, `assert_eq!`, `assert_matches!`, deriving `Debug`.
  Book ch. 11.

- [ ] **2. A player on the map, moved by typed commands**
  `Player` struct drawn as `@`. Read `w`/`a`/`s`/`d` + Enter, `q` quits. Walls block movement.
  `loop`/`break`, `stdin().read_line(&mut String)`, `String` vs `&str`, `trim`, `Result` and `?`, `&mut self`.
  Book ch. 2, 3.5, 8.2, 9.
  Think about: reusing the input buffer, and what `index` should do for positions outside the map (`Option<usize>`).

- [ ] **3. Real keypresses and screen redraw with `crossterm`**
  First dependency (`cargo add crossterm`). Raw mode, restoring the terminal on exit (RAII / `Drop`).
  Split code into modules: `map.rs`, `player.rs`, `main.rs`.
  Book ch. 7, 15.3.

- [ ] **4. Game state and turn loop**
  A `Game` struct owning the map, player and entities. Loop: input → update → render.
  Struct composition, borrowing separate fields of `self`, `Option<T>`.

- [ ] **5. Monsters that take a turn after the player**
  `Vec` of entities, traits vs enums (and their tradeoffs), iterators (`iter`, `iter_mut`, `filter`, `find`).
  The "change one entity while reading the others" borrow problem: indices, two-phase updates.
  Book ch. 10, 13.

- [ ] **6. Combat, HP, message log, game over**
  `derive` (`Debug`, `Clone`, `Copy`, `PartialEq`), `VecDeque`, implementing `Display`.

- [ ] **7. Procedural map generation (rooms and corridors)**
  The `rand` crate, seeded RNG for reproducible tests.

- [ ] **8. Polish and stretch goals**
  Field of view, items and inventory, multiple levels, saving with `serde`, optionally rendering with `ratatui`.

## Resources

- The Rust Book: https://doc.rust-lang.org/book/
- Standard library docs: https://doc.rust-lang.org/std/
- Explain a compiler error: `rustc --explain E0502`
