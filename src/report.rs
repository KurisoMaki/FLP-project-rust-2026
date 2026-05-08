// ============================================================
// dungeon-scribe — report generation
//
// You must implement the function body below.
// ============================================================

use crate::analysis::reachable_floor_size;
use crate::model::DungeonMap;
use crate::tile::Tile;

/// Generates a human-readable summary report for the given map.
///
/// # Required output format
///
/// ```text
/// === Dungeon Report ===
/// Dimensions: 10 x 8
/// Tiles:
///   Wall:          26
///   Floor:         38
///   PlayerStart:    1
///   Enemy:          3
///   Treasure:       2
///   Exit:           1
/// Validation: OK
/// Reachable floor from player: 42
/// ```
///
/// If validation fails:
///
/// ```text
/// Validation: FAILED
///   - Missing PlayerStart
///   - No Exit found
/// ```
///
/// # Rules
///
/// - **Dimensions** — `width x height` (columns × rows).
/// - **Tiles section** — list only tile types present in the map (count ≥ 1),
///   in this canonical order:
///   `Wall`, `Floor`, `PlayerStart`, `Enemy`, `Treasure`, `Exit`, `Door`, `Trap`.
/// - **Tile count alignment** — right-align the count in a field of width 4.
///   Use the format string `{:>4}` (see the Tips section of the assignment).
/// - **Validation** — call `self.validate()`. Print `OK` on success, or
///   `FAILED` followed by one line per error (two-space indent, dash prefix).
/// - **Reachable floor** — call `reachable_floor_size` with the `PlayerStart`
///   position as `start`. If there is no `PlayerStart`, write `0`.
/// - **Line endings** — every line ends with exactly one `\n`. There is no
///   trailing blank line after the last line.
///
/// # Hint
///
/// `format!()` supports alignment: `format!("  {:14}{:>4}", label, count)`.
/// The tile label widths in the example above are not a coincidence —
/// `"PlayerStart:"` is the longest label (12 chars + `:`). Pad all labels
/// to the same width for alignment.
pub fn generate_report(map: &DungeonMap) -> String {
    let mut report = String::new();

    // 1. Header
    report.push_str("=== Dungeon Report ===\n");

    // 2. Dimensions
    report.push_str(&format!("Dimensions: {} x {}\n", map.width(), map.height()));

    // 3. Tiles section
    report.push_str("Tiles:\n");
    let tile_counts = map.count_tiles();
    let canonical_order = [
        Tile::Wall,
        Tile::Floor,
        Tile::PlayerStart,
        Tile::Enemy,
        Tile::Treasure,
        Tile::Exit,
        Tile::Door,
        Tile::Trap,
    ];

    for tile in canonical_order {
        if let Some(&count) = tile_counts.get(&tile) {
            let label = format!("{:?}:", tile);
            // Right-align count in a width of 4, left-align label in a width of 14
            report.push_str(&format!("  {:14}{:>4}\n", label, count));
        }
    }

    // 4. Validation
    match map.validate() {
        Ok(_) => report.push_str("Validation: OK\n"),
        Err(errors) => {
            report.push_str("Validation: FAILED\n");
            for error in errors {
                report.push_str(&format!("  - {}\n", error));
            }
        }
    }

    // 5. Reachable floor
    let reachable_floor = map
        .find_all(Tile::PlayerStart)
        .first()
        .map(|&start_pos| reachable_floor_size(map, start_pos))
        .unwrap_or(0);

    report.push_str(&format!("Reachable floor from player: {}", reachable_floor));

    // The string naturally ends without an extra blank line
    report
}

// ── Unit tests ────────────────────────────────────────────────────────────────

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::DungeonMap;

    // Add your own tests here.

    #[test]
    fn report_starts_with_header() {
        let map = DungeonMap::parse("##\n#@\n##").unwrap();
        let report = generate_report(&map);
        assert!(report.starts_with("=== Dungeon Report ===\n"));
    }

    #[test]
    fn report_formats_valid_map_correctly() {
        let map = DungeonMap::parse("####\n#@.X").unwrap();
        let report = generate_report(&map);

        let expected = "\
=== Dungeon Report ===
Dimensions: 4 x 2
Tiles:
  Wall:            5
  Floor:           1
  PlayerStart:     1
  Exit:            1
Validation: OK
Reachable floor from player: 3";
        assert_eq!(report, expected);
    }

    #[test]
    fn report_formats_invalid_map_correctly() {
        let map = DungeonMap::parse("###\n#E#").unwrap();
        let report = generate_report(&map);

        assert!(report.contains("Validation: FAILED\n"));
        assert!(report.contains("  - "));

        assert!(report.ends_with("Reachable floor from player: 0"));
    }
}
