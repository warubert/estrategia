use super::*;
use crate::mapas::{Mapa1, Tile};
use crate::movement::MOVEMENT_STEP_DELAY;

#[test]
fn monster_attacks_or_moves_or_passes_once() {
    let map = Mapa1::new();
    let mut monster = Goblin::new((4, 2), 30);
    assert_eq!(monster.act(&map, (3, 2), &[]), MonsterAction::Attack(5));
    assert_eq!(monster.position(), (4, 2));
    assert_eq!(monster.movement_range(), 3);
    assert_eq!(monster.act(&map, (2, 2), &[(3, 2)]), MonsterAction::Move);
    assert_eq!(monster.position(), (4, 2));
    assert_eq!(
        monster.advance_movement(0.0, &map, &[]),
        Movement::Stepped {
            position: (4, 1),
            finished: false
        }
    );
    assert_eq!(
        monster.advance_movement(MOVEMENT_STEP_DELAY, &map, &[]),
        Movement::Stepped {
            position: (3, 1),
            finished: false
        }
    );
    assert_eq!(
        monster.advance_movement(MOVEMENT_STEP_DELAY, &map, &[]),
        Movement::Stepped {
            position: (2, 1),
            finished: true
        }
    );
    assert_eq!(dist(monster.position(), (2, 2)), 1);
    assert_eq!(monster.act(&map, (2, 2), &[]), MonsterAction::Attack(5));
    assert_eq!(dist(monster.position(), (2, 2)), 1);
}

#[test]
fn goblin_moves_up_to_three_tiles_toward_the_player() {
    let map = Mapa1::new();
    let mut goblin = Goblin::new((8, 2), 30);

    assert_eq!(goblin.act(&map, (2, 2), &[]), MonsterAction::Move);
    assert_eq!(goblin.position(), (8, 2));
    assert_eq!(
        goblin.advance_movement(0.0, &map, &[]),
        Movement::Stepped {
            position: (7, 2),
            finished: false
        }
    );
    assert_eq!(
        goblin.advance_movement(MOVEMENT_STEP_DELAY, &map, &[]),
        Movement::Stepped {
            position: (6, 2),
            finished: false
        }
    );
    assert_eq!(
        goblin.advance_movement(MOVEMENT_STEP_DELAY, &map, &[]),
        Movement::Stepped {
            position: (5, 2),
            finished: true
        }
    );
    assert_eq!(goblin.position(), (5, 2));
}

#[test]
fn goblin_only_attacks_orthogonally_adjacent_player() {
    let map = Mapa1::new();
    for player in [(3, 2), (5, 2), (4, 1), (4, 3)] {
        let mut goblin = Goblin::new((4, 2), 30);
        assert_eq!(goblin.act(&map, player, &[]), MonsterAction::Attack(5));
        assert_eq!(goblin.position(), (4, 2));
    }

    let mut goblin = Goblin::new((4, 2), 30);
    assert_eq!(goblin.act(&map, (3, 3), &[]), MonsterAction::Move);
    assert_eq!(goblin.position(), (4, 2));
    goblin.advance_movement(0.0, &map, &[]);
    assert_eq!(dist(goblin.position(), (3, 3)), 1);
}

#[test]
fn enclosed_goblin_passes_and_damage_accumulates() {
    let mut map = Mapa1::new();
    for position in [(3, 2), (5, 2), (4, 1), (4, 3)] {
        map.set_tile(position, Tile::Wall);
    }
    let mut goblin = Goblin::new((4, 2), 30);
    goblin.take_damage(10);
    goblin.take_damage(15);
    assert_eq!(goblin.health(), 5);
    assert_eq!(goblin.act(&map, (2, 2), &[]), MonsterAction::Pass);
    assert_eq!(goblin.position(), (4, 2));
}
