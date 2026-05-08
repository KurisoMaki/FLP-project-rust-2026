// ============================================================
// dungeon-scribe — reachability analysis
//
// You must implement the function body below.
// You may add private helper functions.
// ============================================================

use crate::model::{DungeonMap, Position};
use std::collections::HashSet;

/// Returns the number of passable tiles reachable from `start` via
/// 4-directional movement (up, down, left, right), without crossing walls.
///
/// A tile is passable if `Tile::is_passable()` returns `true` for it.
/// The starting tile itself is counted if it is passable.
///
/// # Returns
///
/// - `0` if `start` is out of bounds.
/// - `0` if the tile at `start` is not passable (i.e. is a `Wall`).
/// - Otherwise, the total number of passable tiles in the connected region
///   that contains `start`, including `start` itself.
///
/// # Implementation notes
///
/// A standard BFS or DFS is the expected approach:
/// - Use a `VecDeque<Position>` (BFS) or `Vec<Position>` (DFS) as the frontier.
/// - Use a `HashSet<Position>` to track visited positions.
/// - `Position` is `(usize, usize)` which is `Copy`, so you can push positions
///   into the queue without lifetime issues.
///
/// # Warning — usize subtraction
///
/// `Position` uses `usize`. Subtracting from `0_usize` causes a panic.
/// When generating the four neighbours of a position, guard against
/// `row == 0` and `col == 0` **before** subtracting.
pub fn reachable_floor_size(map: &DungeonMap, start: Position) -> usize {
    // 1. Check if the start position is valid and passable
    let start_tile = match map.get(start) {
        Some(tile) => tile,
        None => return 0,
    };

    if !start_tile.is_passable() {
        return 0;
    }

    // 2. Initialize DFS frontier and visited set
    let mut frontier: Vec<Position> = Vec::new();
    let mut visited: HashSet<Position> = HashSet::new();

    frontier.push(start);
    visited.insert(start);

    let mut reachable_count = 0;

    // 3. Process the frontier
    while let Some(current) = frontier.pop() {
        reachable_count += 1;
        let (row, col) = current;

        let mut neighbors = Vec::new();

        // Safely generate 4-directional neighbors preventing usize panic

        // Up
        if row > 0 {
            neighbors.push((row - 1, col));
        }
        // Down
        if row + 1 < map.height() {
            neighbors.push((row + 1, col));
        }
        // Left
        if col > 0 {
            neighbors.push((row, col - 1));
        }
        // Right
        if col + 1 < map.width() {
            neighbors.push((row, col + 1));
        }

        // Check and enqueue valid unvisited passable neighbors
        for next_pos in neighbors {
            if !visited.contains(&next_pos) {
                if let Some(tile) = map.get(next_pos) {
                    if tile.is_passable() {
                        visited.insert(next_pos);
                        frontier.push(next_pos);
                    }
                }
            }
        }
    }

    reachable_count
}

// ── Unit tests ────────────────────────────────────────────────────────────────

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::DungeonMap;

    // Add your own tests here if needed.

    #[test]
    fn wall_start_returns_zero() {
        let map = DungeonMap::parse("###\n#@#\n###").unwrap();
        // (0, 0) is a Wall
        assert_eq!(reachable_floor_size(&map, (0, 0)), 0);
    }

    #[test]
    fn out_of_bounds_start_returns_zero() {
        let map = DungeonMap::parse("###\n#@#\n###").unwrap();
        assert_eq!(reachable_floor_size(&map, (99, 99)), 0);
    }

    #[test]
    fn reachable_floor_size_counts_connected_components_only() {
        // Map with two disconnected floor areas.
        // ###
        // #.#
        // ###
        // #@#
        // ###
        let input = "###\n#.#\n###\n#@#\n###";
        let map = DungeonMap::parse(input).unwrap();

        assert_eq!(reachable_floor_size(&map, (3, 1)), 1);
    }

    #[test]
    fn reachable_floor_size_finds_all_reachable_passable_tiles() {
        let input = "#####\n#.@.#\n#.E.#\n#####";
        let map = DungeonMap::parse(input).unwrap();

        assert_eq!(reachable_floor_size(&map, (1, 2)), 6);
    }

    #[test]
    fn reachable_floor_size_respects_walls_and_counts_other_entities() {
        // Start at (1, 1).
        let input = "#####\n#@.+#\n###T#\n#^#.#\n#####";
        let map = DungeonMap::parse(input).unwrap();

        // Reachable:
        // (1,1)[@]
        // (1,2)[.]
        // (1,3)[+]
        // (2,3)[T]
        // (3,3)[.]
        // The Trap (3,1) is completely blocked by the Wall at (2,1).
        assert_eq!(reachable_floor_size(&map, (1, 1)), 5);
    }
}
