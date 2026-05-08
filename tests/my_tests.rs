// =============================================================================
// Integration tests — My Custom Tests
// =============================================================================

use dungeon_scribe::{generate_report, reachable_floor_size, DungeonMap};

// ── Custom Integration Tests ──────────────────────────────────────────────────

#[test]
fn test_wide_map_dimensions_and_reachability() {
    // 1x9 map to test width/height and flood fill
    let input = "#@.X+^TE#";
    let map = DungeonMap::parse(input).unwrap();

    assert_eq!(map.width(), 9);
    assert_eq!(map.height(), 1);

    // 7 tiles between the walls
    assert_eq!(reachable_floor_size(&map, (0, 1)), 7);
}

#[test]
fn test_multiple_validation_errors_reflected_in_report() {
    // Map with multiple errors (No Floor, No Exit, Multiple Players)
    let input = "####\n#@@#\n####";
    let map = DungeonMap::parse(input).unwrap();

    // Validate catches all 3 errors
    let errors = map.validate().unwrap_err();
    assert_eq!(errors.len(), 3);

    // Report shows failure
    let report = generate_report(&map);
    assert!(report.contains("Validation: FAILED\n"));
}

#[test]
fn test_complex_map_exact_report_and_all_tiles() {
    // Map with all 8 tiles to check exact report format
    let input = "#@\n.+\nET\nX^";
    let map = DungeonMap::parse(input).unwrap();

    // All 8 tiles present
    assert_eq!(map.count_tiles().len(), 8);

    let report = generate_report(&map);
    let expected_report = "\
=== Dungeon Report ===
Dimensions: 2 x 4
Tiles:
  Wall:            1
  Floor:           1
  PlayerStart:     1
  Enemy:           1
  Treasure:        1
  Exit:            1
  Door:            1
  Trap:            1
Validation: OK
Reachable floor from player: 7";

    assert_eq!(report, expected_report);
}

#[test]
fn test_player_in_corner() {
    // Top-left player start
    let input = "@.\n.X";
    let map = DungeonMap::parse(input).unwrap();

    assert!(map.validate().is_ok());
    assert_eq!(reachable_floor_size(&map, (0, 0)), 4);
}

#[test]
fn test_disconnected_regions() {
    // Map split by walls
    let input = "\
@.X
###
...";
    let map = DungeonMap::parse(input).unwrap();

    assert!(map.validate().is_ok());

    // Only top 3 tiles are reachable
    assert_eq!(reachable_floor_size(&map, (0, 0)), 3);
}

#[test]
fn test_windows_crlf_integration() {
    // Map using Windows \r\n line endings
    let input = "####\r\n#@.X\r\n####";
    let map = DungeonMap::parse(input).unwrap();

    assert_eq!(map.width(), 4);
    assert_eq!(map.height(), 3);

    // Should be valid and reachable
    assert!(map.validate().is_ok());
    assert_eq!(reachable_floor_size(&map, (1, 1)), 3);
}

#[test]
fn test_report_no_player_start() {
    // Map without a player start
    let input = "###\n#.X\n###";
    let map = DungeonMap::parse(input).unwrap();

    let report = generate_report(&map);

    // Should mention missing player and 0 reachable tiles
    assert!(report.contains("Missing PlayerStart"));
    assert!(report.ends_with("Reachable floor from player: 0"));
}
