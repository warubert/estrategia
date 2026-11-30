use super::*;
use crate::mapas::Mapa1;
use crate::movement::MOVEMENT_STEP_DELAY;

#[test]
fn archer_attacks_at_five_tiles_and_does_not_move() {
    let map = Mapa1::new();
    let mut archer = GoblinArcher::new((8, 2), 30);

    assert_eq!(archer.act(&map, (3, 2), &[]), MonsterAction::Attack(5));
    assert_eq!(archer.position(), (8, 2));
}

#[test]
fn archer_moves_toward_player_when_outside_five_tiles() {
    let map = Mapa1::new();
    let mut archer = GoblinArcher::new((9, 2), 30);

    assert_eq!(archer.act(&map, (3, 2), &[]), MonsterAction::Move);
    for (dt, expected) in [
        (0.0, (8, 2)),
        (MOVEMENT_STEP_DELAY, (7, 2)),
        (MOVEMENT_STEP_DELAY, (6, 2)),
    ] {
        archer.advance_movement(dt, &map, &[]);
        assert_eq!(archer.position(), expected);
    }
    assert_eq!(archer.act(&map, (3, 2), &[]), MonsterAction::Attack(5));
}

#[test]
fn archer_uses_its_distinct_appearance() {
    let archer = GoblinArcher::new((8, 2), 30);
    assert_eq!(archer.appearance(), MonsterAppearance::GoblinArcher);
}
