use super::*;
use crate::mapas::{GameMap, MAP, Position, Tile};

struct TestMap {
    walls: Vec<Position>,
}

impl GameMap for TestMap {
    fn tile(&self, position: Position) -> Option<Tile> {
        if position.0 >= MAP || position.1 >= MAP {
            None
        } else if self.walls.contains(&position) {
            Some(Tile::Wall)
        } else {
            Some(Tile::Floor)
        }
    }

    fn path(&self, _: Position, _: Position, _: &[Position]) -> Vec<Position> {
        vec![]
    }
}

#[test]
fn ranged_tiles_follow_four_straight_lines_and_stop_at_walls_and_monsters() {
    let map = TestMap {
        walls: vec![(5, 3)],
    };
    let tiles = RangedAttack::new(5).target_tiles(&map, (3, 3), &[(3, 5), (3, 6)]);
    for tile in [(3, 2), (3, 0), (3, 4), (3, 5), (4, 3), (2, 3), (0, 3)] {
        assert!(tiles.contains(&tile), "{tile:?}");
    }
    for tile in [(5, 3), (6, 3), (3, 6), (4, 4), (3, 3)] {
        assert!(!tiles.contains(&tile), "{tile:?}");
    }
}

#[test]
fn ranged_distance_is_configurable_and_inclusive() {
    let map = TestMap { walls: vec![] };
    for range in [0, 1, 2, 5, 8] {
        let tiles = RangedAttack::new(range).target_tiles(&map, (10, 10), &[]);
        assert_eq!(tiles.len(), range * 4);
        assert!(
            tiles
                .iter()
                .all(|&(x, y)| x.abs_diff(10) + y.abs_diff(10) <= range)
        );
        if range > 0 {
            assert!(tiles.contains(&(10 + range, 10)));
        }
        assert!(!tiles.contains(&(10 + range + 1, 10)));
    }
}

#[test]
fn melee_does_not_extend_beyond_adjacent_tiles() {
    let map = TestMap { walls: vec![] };
    let tiles = MeleeAttack.target_tiles(&map, (0, 0), &[]);
    assert_eq!(tiles.len(), 2);
    assert!(tiles.contains(&(1, 0)));
    assert!(tiles.contains(&(0, 1)));
}
