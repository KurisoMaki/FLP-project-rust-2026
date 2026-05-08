// ============================================================
// dungeon-scribe — DungeonMap and Position
//
// The struct definition and all method signatures are provided.
// You must implement every method body that contains `todo!()`.
//
// You may add private helper methods freely.
// Do not change any public signature.
// ============================================================

use std::collections::HashMap;

use crate::error::{ParseError, ValidationError};
use crate::tile::Tile;

/// A position in the dungeon map, represented as `(row, col)`.
///
/// Both `row` and `col` are 0-based.
pub type Position = (usize, usize);

/// A successfully parsed dungeon map.
///
/// The grid is stored as a `Vec` of rows, each row being a `Vec<Tile>`.
/// `width` is the number of columns; `height` is the number of rows.
#[derive(Debug, PartialEq)]
pub struct DungeonMap {
    tiles: Vec<Vec<Tile>>,
    width: usize,
    height: usize,
}

impl DungeonMap {
    // ── Parsing ──────────────────────────────────────────────────────────────

    /// Parse a multi-line `&str` into a `DungeonMap`.
    ///
    /// Each line of the input corresponds to one row of the map.
    /// Lines are split on `'\n'`; any trailing `'\r'` is stripped first so
    /// that both Unix (`\n`) and Windows (`\r\n`) files are accepted.
    ///
    /// # Errors
    ///
    /// - `ParseError::EmptyInput` — input has no non-empty lines.
    ///   Lines that contain only whitespace also count as empty.
    /// - `ParseError::JaggedMap` — a row has a different width from row 0.
    ///   The error carries the 0-based index of the offending row, the
    ///   expected width (from row 0), and the actual width found.
    /// - `ParseError::UnknownTile` — a character is not recognised.
    ///   The error carries the character and its `(row, col)` position.
    ///
    /// # Hint
    ///
    /// The idiomatic Rust approach is to use `lines().enumerate()` and then
    /// `chars().enumerate()` with `map` and `collect::<Result<Vec<_>, _>>()`.
    /// This pattern propagates errors naturally while building the
    /// `Vec<Vec<Tile>>`.
    pub fn parse(input: &str) -> Result<DungeonMap, ParseError> {
        // 1. Input empty check
        if input.trim().is_empty() {
            return Err(ParseError::EmptyInput);
        }

        let trimmed_input = input.trim();

        // 2. Parse characters into tiles
        let tiles: Vec<Vec<Tile>> = trimmed_input
            .lines()
            .enumerate()
            .map(|(row_idx, line)| {
                // Method .lines() automatically handles both \n and \r\n line endings

                line.chars()
                    .enumerate()
                    .map(|(col_idx, c)| {
                        Tile::from_char(c).map_err(|_| ParseError::UnknownTile {
                            c,
                            row: row_idx,
                            col: col_idx,
                        })
                    })
                    // Collect chars
                    .collect::<Result<Vec<_>, _>>()
            })
            // Collect lines
            .collect::<Result<Vec<_>, _>>()?;

        // 3. Jagged map check (unequal row widths)
        let expected_width = tiles[0].len();
        for (idx, row) in tiles.iter().enumerate() {
            if row.len() != expected_width {
                return Err(ParseError::JaggedMap {
                    row: idx,
                    expected: expected_width,
                    found: row.len(),
                });
            }
        }

        // 4. Construct and return the DungeonMap
        Ok(DungeonMap {
            width: expected_width,
            height: tiles.len(),
            tiles,
        })
    }

    // ── Accessors ─────────────────────────────────────────────────────────────

    /// Returns a reference to the tile at `pos = (row, col)`.
    ///
    /// Returns `None` if the position is out of bounds.
    /// The returned reference has the same lifetime as `&self`.
    pub fn get(&self, pos: Position) -> Option<&Tile> {
        let (row, col) = pos;
        self.tiles.get(row).and_then(|r| r.get(col))
    }

    /// Returns the width of the map (number of columns).
    pub fn width(&self) -> usize {
        self.width
    }

    /// Returns the height of the map (number of rows).
    pub fn height(&self) -> usize {
        self.height
    }

    /// Returns an iterator over the rows of the map.
    ///
    /// Each item is a reference to one row (`&Vec<Tile>`).
    ///
    /// Note: returning `impl Iterator` from a method requires understanding
    /// that the iterator borrows from `&self`.
    pub fn rows(&self) -> impl Iterator<Item = &Vec<Tile>> {
        self.tiles.iter()
    }

    // ── Analysis ──────────────────────────────────────────────────────────────

    /// Returns a `HashMap` mapping each `Tile` variant to its count.
    ///
    /// Only tile types that appear at least once are included as keys.
    /// Absent tile types must **not** appear with a count of `0`.
    ///
    /// # Hint
    ///
    /// `self.rows().flat_map(|row| row.iter())` gives you a flat iterator
    /// over every tile in the map.
    pub fn count_tiles(&self) -> HashMap<Tile, usize> {
        self.rows()
            .flat_map(|row| row.iter())
            .fold(HashMap::new(), |mut acc, &tile| {
                *acc.entry(tile).or_insert(0) += 1;
                acc
            })
    }

    /// Returns all positions where `tile` appears, sorted row-first then
    /// column (i.e. in reading order).
    ///
    /// Returns an empty `Vec` if the tile does not appear in the map.
    pub fn find_all(&self, tile: Tile) -> Vec<Position> {
        let mut positions = Vec::new();
        for (row_idx, row) in self.rows().enumerate() {
            for (col_idx, &t) in row.iter().enumerate() {
                if t == tile {
                    positions.push((row_idx, col_idx));
                }
            }
        }
        positions
    }

    // ── Validation ────────────────────────────────────────────────────────────

    /// Validates the structural integrity of the map.
    ///
    /// Returns `Ok(())` if and only if all of the following hold:
    /// - Exactly one `PlayerStart` tile exists.
    /// - At least one `Exit` tile exists.
    /// - At least one `Floor` tile exists.
    ///
    /// Otherwise returns `Err(errors)` where `errors` is a `Vec` containing
    /// **every** applicable `ValidationError`.
    ///
    /// # Important
    ///
    /// Unlike most `Result`-returning functions, this one must **accumulate
    /// all errors** before returning. Do not use `?` for early return here.
    /// Build a `Vec<ValidationError>`, push to it for each failing condition,
    /// and return `Err(errors)` at the end if it is non-empty.
    pub fn validate(&self) -> Result<(), Vec<ValidationError>> {
        let mut errors = Vec::new();

        // 1. Check for PlayerStart
        let player_starts = self.find_all(Tile::PlayerStart);
        if player_starts.is_empty() {
            errors.push(ValidationError::MissingPlayerStart);
        } else if player_starts.len() > 1 {
            errors.push(ValidationError::MultiplePlayerStarts(player_starts));
        }

        // 2. Check for Exit
        if self.find_all(Tile::Exit).is_empty() {
            errors.push(ValidationError::NoExit);
        }

        // 3. Check for Floor
        if self.find_all(Tile::Floor).is_empty() {
            errors.push(ValidationError::NoFloor);
        }

        // If the vector contains errors, return Err. Otherwise, everything is Ok.
        if errors.is_empty() {
            Ok(())
        } else {
            Err(errors)
        }
    }
}

// ── Unit tests ────────────────────────────────────────────────────────────────

#[cfg(test)]
mod tests {
    use super::*;

    // Add your own tests here.

    #[test]
    fn parse_empty_input_returns_error() {
        assert!(DungeonMap::parse("").is_err());
    }

    #[test]
    fn parse_single_row_map() {
        let map = DungeonMap::parse("###").unwrap();
        assert_eq!(map.width(), 3);
        assert_eq!(map.height(), 1);
    }

    #[test]
    fn parse_whitespace_only_returns_empty_input_error() {
        assert_eq!(
            DungeonMap::parse("   \n \t \n  "),
            Err(ParseError::EmptyInput)
        );
    }

    #[test]
    fn parse_jagged_map_returns_error() {
        let input = "###\n##";
        assert_eq!(
            DungeonMap::parse(input),
            Err(ParseError::JaggedMap {
                row: 1,
                expected: 3,
                found: 2
            })
        );
    }

    #[test]
    fn parse_unknown_tile_returns_correct_position() {
        let input = "###\n#?#\n###";
        assert_eq!(
            DungeonMap::parse(input),
            Err(ParseError::UnknownTile {
                c: '?',
                row: 1,
                col: 1
            })
        );
    }

    #[test]
    fn parse_handles_windows_line_endings_crlf() {
        let input = "###\r\n#.#\r\n###";
        let map = DungeonMap::parse(input).unwrap();
        assert_eq!(map.width(), 3);
        assert_eq!(map.height(), 3);
    }

    #[test]
    fn get_returns_correct_tile_in_bounds() {
        // Map 3x2
        let input = "###\n#.#";
        let map = DungeonMap::parse(input).unwrap();

        assert_eq!(map.get((0, 0)), Some(&Tile::Wall));
        assert_eq!(map.get((1, 1)), Some(&Tile::Floor));
        assert_eq!(map.get((0, 2)), Some(&Tile::Wall));
    }

    #[test]
    fn get_returns_none_out_of_bounds() {
        let map = DungeonMap::parse("###\n#.#").unwrap();

        assert_eq!(map.get((2, 0)), None);
        assert_eq!(map.get((0, 3)), None);
        assert_eq!(map.get((99, 99)), None);
    }

    #[test]
    fn count_tiles_returns_correct_counts_and_omits_missing() {
        // 7 Walls, 1 Floor, 1 Enemy
        let input = "###\n#.#\n#E#";
        let map = DungeonMap::parse(input).unwrap();
        let counts = map.count_tiles();

        assert_eq!(counts.get(&Tile::Wall), Some(&7));
        assert_eq!(counts.get(&Tile::Floor), Some(&1));
        assert_eq!(counts.get(&Tile::Enemy), Some(&1));

        // Missing tile must not be in the map
        assert_eq!(counts.get(&Tile::PlayerStart), None);
        assert_eq!(counts.get(&Tile::Exit), None);
    }

    #[test]
    fn find_all_returns_sorted_positions() {
        let input = "###\n#.#\n#E#";
        let map = DungeonMap::parse(input).unwrap();

        let walls = map.find_all(Tile::Wall);
        let expected_walls = vec![(0, 0), (0, 1), (0, 2), (1, 0), (1, 2), (2, 0), (2, 2)];

        assert_eq!(walls, expected_walls);

        let enemies = map.find_all(Tile::Enemy);
        assert_eq!(enemies, vec![(2, 1)]);
    }

    #[test]
    fn find_all_returns_empty_when_not_found() {
        let input = "###\n#.#\n###";
        let map = DungeonMap::parse(input).unwrap();

        assert!(map.find_all(Tile::Enemy).is_empty());
        assert!(map.find_all(Tile::PlayerStart).is_empty());
    }

    #[test]
    fn validate_valid_map_returns_ok() {
        // One floor (.), one player (@), one exit (X)
        let map = DungeonMap::parse("#.@.X#").unwrap();
        assert!(map.validate().is_ok());
    }

    #[test]
    fn validate_accumulates_all_errors() {
        // Map contains only walls and an enemy (E). Missing player, floor, and exit.
        let map = DungeonMap::parse("###\n#E#").unwrap();
        let errors = map.validate().unwrap_err();

        // We must get exactly 3 different errors at once
        assert_eq!(errors.len(), 3);
        assert!(errors
            .iter()
            .any(|e| matches!(e, ValidationError::MissingPlayerStart)));
        assert!(errors.iter().any(|e| matches!(e, ValidationError::NoExit)));
        assert!(errors.iter().any(|e| matches!(e, ValidationError::NoFloor)));
    }

    #[test]
    fn validate_multiple_players_returns_positions() {
        // 3 players on the map
        let map = DungeonMap::parse("#@.@.X@#").unwrap();
        let errors = map.validate().unwrap_err();

        assert_eq!(errors.len(), 1);
        if let ValidationError::MultiplePlayerStarts(positions) = &errors[0] {
            assert_eq!(positions, &vec![(0, 1), (0, 3), (0, 6)]);
        } else {
            panic!("Expected MultiplePlayerStarts error");
        }
    }
}
