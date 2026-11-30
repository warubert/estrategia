use super::*;
use crate::mapas::dist;
use crate::monstros::MonsterAppearance;

const PLAYER_STEP_DELAY: f32 = 0.15;

#[test]
fn default_game_replaces_one_goblin_with_an_archer() {
    let game = Game::with_camera((0.0, 0.0));

    assert_eq!(game.monsters().len(), 3);
    assert_eq!(
        game.monsters()
            .iter()
            .filter(|monster| monster.appearance() == MonsterAppearance::GoblinArcher)
            .count(),
        1
    );
}

struct TestMap;

impl GameMap for TestMap {
    fn tile(&self, (x, y): Position) -> Option<Tile> {
        (x < MAP && y < MAP).then_some(Tile::Floor)
    }

    fn path(&self, start: Position, goal: Position, _blocked: &[Position]) -> Vec<Position> {
        if start == (2, 2) && goal == (3, 2) {
            vec![goal]
        } else {
            vec![]
        }
    }
}

#[test]
fn game_can_use_an_alternative_map_implementation() {
    let mut game = Game::<TestMap, Warrior, Monster> {
        map: TestMap,
        cam: (0.0, 0.0),
        player: Warrior::new((2, 2)),
        turn: Turn::Player,
        monster_turn_timer: 0.0,
        movement_used: false,
        attack_used: false,
        monsters: vec![Monster::from(Goblin::new((8, 8), 30))],
        texts: vec![],
        next_text_id: 0,
        gold: vec![],
    };
    game.move_player_to((3, 2));
    assert_eq!(game.player.position(), (3, 2));
    assert_eq!(game.turn, Turn::Player);
    game.end_player_turn();
    assert_eq!(game.turn, Turn::Monster(0));
}

#[test]
fn player_can_move_then_attack_once_in_the_same_turn() {
    let mut game = Game::with_camera((0.0, 0.0));
    game.monsters = vec![monster(4, 2, 30)];

    assert!(game.move_player_to((3, 2)));
    assert_eq!(game.player.position(), (3, 2));
    assert!(!game.can_move());
    assert!(game.can_attack(0));
    assert!(!game.move_player_to((2, 3)));
    assert!(game.attack_monster_at(0, (4, 2)));

    assert_eq!(game.monsters[0].health(), 20);
    assert_eq!(game.turn, Turn::Monster(0));
    finish_monster_action(&mut game, 0);
    assert_eq!(game.turn, Turn::Player);
    assert!(game.can_move());
    assert!(game.can_attack(0));
}

#[test]
fn player_can_attack_then_move_once_in_the_same_turn() {
    let mut game = Game::with_camera((0.0, 0.0));
    game.monsters = vec![monster(3, 2, 30)];

    assert!(game.attack_monster_at(0, (3, 2)));
    assert!(!game.can_attack(0));
    assert!(game.can_move());
    assert!(!game.attack_monster_at(0, (3, 2)));
    assert!(game.move_player_to((2, 3)));

    assert_eq!(game.player.position(), (2, 3));
    assert_eq!(game.turn, Turn::Monster(0));
}

#[test]
fn screen_click_selects_the_isometric_tile_and_starts_its_path() {
    let mut game = Game::with_camera((0.0, 0.0));
    let (screen_x, screen_y) = to_screen(4, 2, game.camera());
    let cursor = (screen_x, screen_y - 24.0);

    assert_eq!(game.hovered_tile(cursor), Some((4, 2)));
    assert_eq!(game.preview_path(cursor).last(), Some(&(4, 2)));

    game.move_player_to(game.hovered_tile(cursor).unwrap());

    assert_eq!(game.turn, Turn::PlayerMoving);
    assert_eq!(game.player.position(), (3, 2));
}

#[test]
fn player_can_only_select_reachable_tiles_within_five_steps() {
    let mut game = Game::with_camera((0.0, 0.0));
    game.monsters = vec![monster(15, 15, 30)];

    let reachable = game.reachable_player_tiles();
    assert!(reachable.contains(&((7, 2), 5)));
    assert!(!reachable.iter().any(|&(_, distance)| distance > 5));
    assert!(!game.move_player_to((8, 2)));
    assert_eq!(game.player.position(), (2, 2));
    assert!(game.move_player_to((7, 2)));
    assert_eq!(game.player.position(), (3, 2));
}

#[test]
fn coordinates_outside_the_map_do_not_select_a_tile() {
    let game = Game::with_camera((0.0, 0.0));
    assert_eq!(game.hovered_tile((-1000.0, -1000.0)), None);
}

#[test]
fn movement_uses_one_action_and_preserves_the_attack_for_the_turn() {
    let mut game = Game::with_camera((0.0, 0.0));
    game.monsters = vec![monster(4, 2, 30)];
    assert!(!game.can_attack(0));

    game.move_player_to((3, 2));
    while game.turn == Turn::PlayerMoving {
        game.advance_player_movement(PLAYER_STEP_DELAY);
    }

    assert_eq!(game.player.position(), (3, 2));
    assert_eq!(game.monsters[0].health(), 30);
    assert_eq!(game.turn, Turn::Player);
    assert!(!game.can_move());
    assert!(game.can_attack(0));
}

#[test]
fn attack_action_only_damages_an_adjacent_monster() {
    let mut game = Game::with_camera((0.0, 0.0));
    game.monsters = vec![monster(3, 2, 30), monster(8, 8, 30)];
    assert!(game.can_attack(0));

    assert!(!game.attack_monster_at(0, (8, 8)));
    assert_eq!(game.monsters[0].health(), 30);
    assert_eq!(game.monsters[1].health(), 30);
    assert_eq!(game.turn, Turn::Player);

    assert!(game.attack_monster_at(0, (3, 2)));
    assert_eq!(game.monsters[0].health(), 20);
    assert_eq!(game.turn, Turn::Player);
    assert!(game.can_move());
    assert!(!game.can_attack(0));
    assert!(!game.attack_monster_at(0, (3, 2)));
}

#[test]
fn attackable_tiles_include_only_walkable_cardinal_neighbors_on_the_players_turn() {
    let mut game = Game::with_camera((0.0, 0.0));
    game.monsters = vec![monster(3, 2, 30)];
    game.map.set_tile((2, 1), Tile::Wall);

    let mut tiles = game.attackable_player_tiles(0);
    tiles.sort_unstable();
    assert_eq!(tiles, vec![(1, 2), (2, 3), (3, 2)]);
    game.end_player_turn();
    assert!(game.attackable_player_tiles(0).is_empty());
}

#[test]
fn attackable_tiles_are_bounded_at_map_edges() {
    let mut game = Game::<TestMap, Warrior, Monster> {
        map: TestMap,
        cam: (0.0, 0.0),
        player: Warrior::new((0, 0)),
        turn: Turn::Player,
        monster_turn_timer: 0.0,
        movement_used: false,
        attack_used: false,
        monsters: vec![monster(1, 0, 30)],
        texts: vec![],
        next_text_id: 0,
        gold: vec![],
    };
    let mut tiles = game.attackable_player_tiles(0);
    tiles.sort_unstable();
    assert_eq!(tiles, vec![(0, 1), (1, 0)]);
    assert!(!game.attack_monster_at(0, (MAP, 0)));
    assert_eq!(game.turn, Turn::Player);

    game.player = Warrior::new((MAP - 1, MAP - 1));
    game.monsters = vec![monster(MAP - 2, MAP - 1, 30)];
    let mut tiles = game.attackable_player_tiles(0);
    tiles.sort_unstable();
    assert_eq!(tiles, vec![(MAP - 2, MAP - 1), (MAP - 1, MAP - 2)]);
}

#[test]
fn attack_target_selection_remains_active_until_a_valid_monster_is_chosen() {
    use crate::ui::action_menu::{ActionMenuState, ActionMode, ActionOption};

    let mut game = Game::with_camera((0.0, 0.0));
    game.monsters = vec![monster(3, 2, 30), monster(2, 3, 30), monster(4, 2, 30)];
    let mut menu = ActionMenuState::default();
    assert_eq!(
        menu.activate(
            ActionOption::Attack,
            &crate::available_attacks(&game),
            game.can_move(),
        ),
        Some(ActionOption::Attack)
    );
    assert_eq!(
        menu.activate(
            ActionOption::AttackType(0),
            &crate::available_attacks(&game),
            game.can_move()
        ),
        Some(ActionOption::AttackType(0))
    );

    for target in [(1, 2), (4, 2), (3, 3), (0, 2), (MAP, 2)] {
        crate::apply_target_action(&mut game, &mut menu, target);
        assert_eq!(menu.mode(), ActionMode::AttackTarget(0));
        assert_eq!(game.turn, Turn::Player);
        assert!(game.monsters.iter().all(|monster| monster.health() == 30));
    }

    let (screen_x, screen_y) = to_screen(2, 3, game.camera());
    let selected = game.hovered_tile((screen_x, screen_y - 24.0)).unwrap();
    crate::apply_target_action(&mut game, &mut menu, selected);
    assert_eq!(menu.mode(), ActionMode::Menu);
    assert_eq!(game.monsters[0].health(), 30);
    assert_eq!(game.monsters[1].health(), 20);
    assert_eq!(game.monsters[2].health(), 30);
    assert_eq!(game.turn, Turn::Player);
    game.end_player_turn();
    assert_eq!(game.turn, Turn::Monster(0));
}

#[test]
fn wall_tiles_cannot_be_attacked_even_if_a_monster_is_there() {
    let mut game = Game::with_camera((0.0, 0.0));
    game.monsters = vec![monster(3, 2, 30)];
    game.map.set_tile((3, 2), Tile::Wall);
    assert!(!game.can_attack(0));
    assert!(!game.attackable_player_tiles(0).contains(&(3, 2)));
    assert!(!game.attack_monster_at(0, (3, 2)));
    assert_eq!(game.turn, Turn::Player);
}

#[test]
fn ranged_attack_selects_a_visible_monster_and_preserves_movement_action() {
    use crate::ui::action_menu::{ActionMenuState, ActionMode, ActionOption};

    let mut game = Game::with_camera((0.0, 0.0));
    game.monsters = vec![monster(7, 2, 30), monster(8, 2, 30), monster(3, 3, 30)];
    let mut menu = ActionMenuState::default();
    assert!(!game.can_attack(0));
    assert!(game.can_attack(1));
    assert_eq!(
        menu.activate(
            ActionOption::Attack,
            &crate::available_attacks(&game),
            game.can_move(),
        ),
        Some(ActionOption::Attack)
    );
    assert_eq!(menu.selected(), ActionOption::AttackType(1));
    assert_eq!(
        menu.activate_selected(&crate::available_attacks(&game), game.can_move()),
        Some(ActionOption::AttackType(1))
    );
    for target in [(5, 2), (8, 2), (3, 3)] {
        crate::apply_target_action(&mut game, &mut menu, target);
        assert_eq!(menu.mode(), ActionMode::AttackTarget(1));
        assert_eq!(game.turn, Turn::Player);
    }

    crate::apply_target_action(&mut game, &mut menu, (7, 2));
    assert_eq!(game.monsters[0].health(), 20);
    assert_eq!(game.monsters[1].health(), 30);
    assert_eq!(game.monsters[2].health(), 30);
    assert_eq!(menu.mode(), ActionMode::Menu);
    assert_eq!(game.turn, Turn::Player);
    assert!(game.can_move());
    assert!(!game.can_attack(1));
    assert!(!game.attack_monster_at(1, (7, 2)));
}

#[test]
fn ranged_attack_is_blocked_by_walls_and_the_first_monster() {
    let mut game = Game::with_camera((0.0, 0.0));
    game.monsters = vec![monster(4, 2, 30), monster(6, 2, 30), monster(2, 5, 30)];
    game.map.set_tile((2, 4), Tile::Wall);
    let tiles = game.attackable_player_tiles(1);
    assert!(tiles.contains(&(4, 2)));
    assert!(!tiles.contains(&(5, 2)));
    assert!(!tiles.contains(&(2, 4)));
    assert!(!tiles.contains(&(2, 5)));
    assert!(!game.attack_monster_at(1, (6, 2)));
    assert!(!game.attack_monster_at(1, (2, 5)));
    assert_eq!(game.turn, Turn::Player);
    assert!(game.attack_monster_at(1, (4, 2)));
}

#[test]
fn player_ranged_configuration_and_invalid_attack_index_apply_to_commands_and_preview() {
    let mut game = Game::with_camera((0.0, 0.0));
    game.player = Warrior::with_ranged_attack_range((2, 2), 2);
    game.monsters = vec![monster(4, 2, 30), monster(2, 5, 30)];
    assert!(game.attackable_player_tiles(1).contains(&(4, 2)));
    assert!(!game.attackable_player_tiles(1).contains(&(2, 5)));
    assert!(!game.can_attack(99));
    assert!(game.attackable_player_tiles(99).is_empty());
    assert!(!game.attack_monster_at(99, (4, 2)));
    assert!(!game.attack_monster_at(1, (2, 5)));
    assert!(game.attack_monster_at(1, (4, 2)));
}

#[test]
fn custom_attack_uses_its_own_tiles_and_damage() {
    struct DiagonalAttack;
    impl crate::ataques::Attack for DiagonalAttack {
        fn label(&self) -> &str {
            "Diagonal"
        }

        fn damage(&self) -> i32 {
            7
        }

        fn target_tiles(&self, _: &dyn GameMap, origin: Position, _: &[Position]) -> Vec<Position> {
            vec![(origin.0 + 1, origin.1 + 1)]
        }
    }

    let mut game = Game::with_camera((0.0, 0.0));
    game.player = Warrior::with_attacks((2, 2), vec![Box::new(DiagonalAttack)]);
    game.monsters = vec![monster(3, 3, 30), monster(3, 2, 30)];
    assert_eq!(game.player.attacks()[0].label(), "Diagonal");
    assert_eq!(game.attackable_player_tiles(0), vec![(3, 3)]);
    assert!(game.can_attack(0));
    assert!(!game.attack_monster_at(0, (3, 2)));
    assert!(game.attack_monster_at(0, (3, 3)));
    assert_eq!(game.monsters[0].health(), 23);
    assert_eq!(game.turn, Turn::Player);
    game.end_player_turn();
    assert_eq!(game.turn, Turn::Monster(0));
}

#[test]
fn ending_player_turn_runs_monsters_then_returns_to_action_menu() {
    let mut game = Game::with_camera((0.0, 0.0));
    game.monsters = vec![monster(15, 15, 30), monster(17, 17, 30)];
    game.end_player_turn();
    assert_eq!(game.turn, Turn::Monster(0));

    game.advance_monster_turn(MONSTER_TURN_DELAY);
    assert_eq!(game.turn, Turn::MonsterMoving(0));
    assert_eq!(dist((15, 15), game.monsters[0].position()), 1);
    finish_monster_action(&mut game, 0);
    assert_eq!(game.turn, Turn::Monster(1));
    finish_monster_actions(&mut game);
    assert_eq!(game.turn, Turn::Player);
}

#[test]
fn update_moves_monsters_one_timed_step_at_a_time() {
    let mut game = Game::with_camera((0.0, 0.0));
    game.monsters = vec![monster(8, 2, 30)];
    game.end_player_turn();

    game.update(MONSTER_TURN_DELAY);
    assert_eq!(game.turn, Turn::MonsterMoving(0));
    assert_eq!(game.monsters[0].position(), (7, 2));
    game.update(PLAYER_STEP_DELAY / 2.0);
    assert_eq!(game.monsters[0].position(), (7, 2));
    game.update(PLAYER_STEP_DELAY / 2.0);
    assert_eq!(game.monsters[0].position(), (6, 2));
    game.update(PLAYER_STEP_DELAY);
    assert_eq!(game.monsters[0].position(), (5, 2));
    assert_eq!(game.turn, Turn::Player);
}

fn monster(x: usize, y: usize, hp: i32) -> Monster {
    Goblin::new((x, y), hp).into()
}

fn act_at(game: &mut Game, target: Position) {
    let adjacent_monster = game
        .monsters()
        .iter()
        .any(|monster| monster.position() == target && dist(game.player().position(), target) == 1);
    if adjacent_monster {
        game.attack_monster_at(0, target);
    } else {
        game.move_player_to(target);
    }
}

fn finish_monster_actions(game: &mut Game) {
    loop {
        let index = match game.turn {
            Turn::Monster(index) | Turn::MonsterMoving(index) => index,
            Turn::Player => return,
            _ => panic!("unexpected turn while advancing monsters: {:?}", game.turn),
        };
        finish_monster_action(game, index);
    }
}

fn finish_monster_action(game: &mut Game, index: usize) {
    for _ in 0..100 {
        match game.turn {
            Turn::Monster(current) if current == index => {
                game.advance_monster_turn(MONSTER_TURN_DELAY)
            }
            Turn::MonsterMoving(current) if current == index => {
                game.advance_monster_movement(PLAYER_STEP_DELAY)
            }
            _ => return,
        }
    }
    panic!("monster action did not finish");
}

#[test]
fn player_reaches_destination_then_monsters_act_once_in_order() {
    let mut game = Game::with_camera((0.0, 0.0));
    game.monsters = vec![monster(8, 2, 30), monster(12, 4, 30)];
    act_at(&mut game, (4, 2));
    assert_eq!(game.player.position(), (3, 2));
    assert_eq!(game.turn, Turn::PlayerMoving);
    assert_eq!(game.player.score(), 0);

    act_at(&mut game, (2, 2));
    game.advance_monster_turn(MONSTER_TURN_DELAY);
    assert_eq!(game.player.position(), (3, 2));
    assert_eq!(game.monsters[0].position(), (8, 2));
    game.advance_player_movement(PLAYER_STEP_DELAY / 2.0);
    assert_eq!(game.player.position(), (3, 2));
    game.advance_player_movement(PLAYER_STEP_DELAY);
    assert_eq!(game.player.position(), (4, 2));
    game.end_player_turn();
    assert_eq!(game.turn, Turn::Monster(0));
    game.advance_monster_turn(MONSTER_TURN_DELAY / 2.0);
    assert_eq!(game.monsters[0].position(), (8, 2));
    game.advance_monster_turn(MONSTER_TURN_DELAY / 2.0);
    assert_eq!(game.turn, Turn::MonsterMoving(0));
    assert_eq!(game.monsters[0].position(), (7, 2));
    game.advance_monster_movement(PLAYER_STEP_DELAY / 2.0);
    assert_eq!(game.monsters[0].position(), (7, 2));
    game.advance_monster_movement(PLAYER_STEP_DELAY / 2.0);
    assert_eq!(game.monsters[0].position(), (6, 2));
    game.advance_monster_movement(PLAYER_STEP_DELAY);
    assert_eq!(game.monsters[0].position(), (5, 2));
    assert_eq!(game.monsters[1].position(), (12, 4));
    assert_eq!(game.turn, Turn::Monster(1));

    game.advance_monster_turn(MONSTER_TURN_DELAY / 2.0);
    assert_eq!(game.monsters[1].position(), (12, 4));
    game.advance_monster_turn(MONSTER_TURN_DELAY / 2.0);
    assert_eq!(game.turn, Turn::MonsterMoving(1));
    finish_monster_actions(&mut game);
    assert_eq!(dist((12, 4), game.monsters[1].position()), 3);
    assert_eq!(game.turn, Turn::Player);
    assert_eq!(game.player.position(), (4, 2));
}

#[test]
fn path_detours_around_monsters_and_collects_gold_on_the_way() {
    let mut game = Game::with_camera((0.0, 0.0));
    game.monsters = vec![monster(3, 2, 30)];
    let path = game.player_path((5, 2));
    assert!(!path.is_empty());
    assert!(!path.contains(&(3, 2)));
    game.gold = vec![path[0], *path.last().unwrap()];
    act_at(&mut game, (5, 2));
    while game.turn == Turn::PlayerMoving {
        game.advance_player_movement(PLAYER_STEP_DELAY);
    }
    assert_eq!(game.player.position(), (5, 2));
    assert!(game.gold.is_empty());
    assert_eq!(game.player.score(), 200);
    assert_eq!(game.monsters[0].position(), (3, 2));
    assert_eq!(game.turn, Turn::Player);
    assert!(!game.can_move());
}

#[test]
fn distant_monster_can_be_attacked_after_moving_adjacent_in_the_same_turn() {
    let mut game = Game::with_camera((0.0, 0.0));
    game.monsters = vec![monster(5, 2, 30)];
    act_at(&mut game, (5, 2));
    while game.turn == Turn::PlayerMoving {
        game.advance_player_movement(PLAYER_STEP_DELAY);
    }
    assert_eq!(game.player.position(), (4, 2));
    assert_eq!(game.monsters[0].health(), 30);
    assert_eq!(game.turn, Turn::Player);
    assert!(game.can_attack(0));
    assert!(game.attack_monster_at(0, (5, 2)));
    assert_eq!(game.monsters[0].health(), 20);
    assert_eq!(game.turn, Turn::Monster(0));
    game.advance_monster_turn(MONSTER_TURN_DELAY);
    assert_eq!(game.player.health(), 95);
    act_at(&mut game, (5, 2));
    assert_eq!(game.monsters[0].health(), 10);
    assert_eq!(game.player.position(), (4, 2));
    game.end_player_turn();
    assert_eq!(game.turn, Turn::Monster(0));
}

#[test]
fn path_is_cancelled_if_a_future_tile_becomes_blocked() {
    let mut game = Game::with_camera((0.0, 0.0));
    act_at(&mut game, (4, 2));
    game.map.set_tile((4, 2), Tile::Wall);
    game.advance_player_movement(PLAYER_STEP_DELAY);
    assert_eq!(game.player.position(), (3, 2));
    assert_eq!(game.turn, Turn::Player);
    assert!(!game.can_move());
    assert!(game.player.remaining_path().is_empty());
}

#[test]
fn invalid_clicks_do_not_consume_the_turn() {
    let mut game = Game::with_camera((0.0, 0.0));
    for target in [(2, 2), (0, 2), (MAP, 2), (5, 5)] {
        act_at(&mut game, target);
        assert_eq!(game.turn, Turn::Player);
        assert_eq!(game.player.position(), (2, 2));
    }
    for (x, y) in [(3, 2), (1, 2), (2, 1), (2, 3)] {
        game.map.set_tile((x, y), Tile::Wall);
    }
    act_at(&mut game, (4, 2));
    assert_eq!(game.turn, Turn::Player);
}

#[test]
fn player_collects_gold_and_attack_consumes_a_turn() {
    let mut game = Game::with_camera((0.0, 0.0));
    game.gold = vec![(3, 2)];
    game.monsters = vec![monster(4, 2, 30)];
    act_at(&mut game, (3, 2));
    assert!(game.gold.is_empty());
    assert_eq!(game.player.score(), 100);
    assert_eq!(game.turn, Turn::Player);
    assert!(game.attack_monster_at(0, (4, 2)));
    assert_eq!(game.turn, Turn::Monster(0));
    game.advance_monster_turn(MONSTER_TURN_DELAY);
    assert_eq!(game.player.health(), 95);
    assert_eq!(game.turn, Turn::Player);

    act_at(&mut game, (4, 2));
    assert_eq!(game.player.position(), (3, 2));
    assert_eq!(game.monsters[0].health(), 10);
    assert_eq!(game.turn, Turn::Player);
    game.end_player_turn();
    assert_eq!(game.turn, Turn::Monster(0));
}

#[test]
fn defeated_monsters_do_not_take_a_turn_and_victory_is_immediate() {
    let mut game = Game::with_camera((0.0, 0.0));
    game.monsters = vec![monster(3, 2, 10), monster(2, 3, 10)];
    act_at(&mut game, (3, 2));
    assert_eq!(game.player.score(), 50);
    assert_eq!(game.monsters.len(), 1);
    game.end_player_turn();
    assert_eq!(game.turn, Turn::Monster(0));
    game.advance_monster_turn(MONSTER_TURN_DELAY);
    assert_eq!(game.player.health(), 95);
    assert_eq!(game.turn, Turn::Player);
    act_at(&mut game, (2, 3));
    assert!(game.is_over());
    assert_eq!(game.player.score(), 100);
    assert_eq!(game.player.health(), 95);
}

#[test]
fn defeat_stops_remaining_monster_turns() {
    let mut game = Game::with_camera((0.0, 0.0));
    game.player.take_damage(95);
    game.monsters = vec![monster(4, 2, 30), monster(3, 3, 30)];
    act_at(&mut game, (3, 2));
    game.end_player_turn();
    game.advance_monster_turn(MONSTER_TURN_DELAY);
    assert!(game.is_over());
    game.advance_monster_turn(MONSTER_TURN_DELAY);
    assert_eq!(game.player.health(), 0);
    assert_eq!(game.monsters[1].position(), (3, 3));
}

#[test]
fn blocked_monster_passes_without_overlapping_another() {
    let mut game = Game::with_camera((0.0, 0.0));
    game.monsters = vec![monster(4, 2, 30), monster(5, 2, 30)];
    act_at(&mut game, (3, 2));
    game.end_player_turn();
    game.advance_monster_turn(MONSTER_TURN_DELAY);
    assert_eq!(game.player.health(), 95);
    game.advance_monster_turn(MONSTER_TURN_DELAY);
    finish_monster_actions(&mut game);
    assert_eq!(game.monsters[1].position(), (3, 1));
    assert_eq!(game.turn, Turn::Player);
}

#[test]
fn three_attacks_take_three_turns_and_award_kill_points_once() {
    let mut game = Game::with_camera((0.0, 0.0));
    game.monsters = vec![monster(3, 2, 30)];

    for expected_health in [20, 10] {
        act_at(&mut game, (3, 2));
        assert_eq!(game.monsters[0].health(), expected_health);
        assert_eq!(game.player.position(), (2, 2));
        assert_eq!(game.turn, Turn::Player);
        game.end_player_turn();
        assert_eq!(game.turn, Turn::Monster(0));
        game.advance_monster_turn(MONSTER_TURN_DELAY);
        assert_eq!(game.turn, Turn::Player);
    }
    assert_eq!(game.player.health(), 90);
    act_at(&mut game, (3, 2));
    assert!(game.is_over());
    assert!(game.monsters.is_empty());
    assert_eq!(game.player.score(), 50);
    act_at(&mut game, (2, 3));
    game.advance_monster_turn(MONSTER_TURN_DELAY);
    assert_eq!(game.player.score(), 50);
    assert_eq!(game.player.health(), 90);
}

#[test]
fn revisiting_a_collected_coin_does_not_award_more_points() {
    let mut game = Game::with_camera((0.0, 0.0));
    game.monsters = vec![monster(15, 15, 30)];
    game.gold = vec![(3, 2)];
    act_at(&mut game, (3, 2));
    assert_eq!(game.player.score(), 100);
    assert_eq!(game.texts.len(), 1);
    assert_eq!(game.texts[0].dmg, -100);
    game.end_player_turn();
    finish_monster_actions(&mut game);
    assert_eq!(game.turn, Turn::Player);
    act_at(&mut game, (2, 2));
    game.end_player_turn();
    finish_monster_actions(&mut game);
    act_at(&mut game, (3, 2));
    assert_eq!(game.player.position(), (3, 2));
    assert_eq!(game.player.score(), 100);
    assert!(game.gold.is_empty());
    assert_eq!(game.texts.len(), 1);
}

#[test]
fn preview_and_movement_stop_before_distant_monster() {
    let mut game = Game::with_camera((0.0, 0.0));
    game.monsters = vec![monster(6, 2, 30)];
    let path = game.player_path((6, 2));
    assert_eq!(path, vec![(3, 2), (4, 2), (5, 2)]);
    act_at(&mut game, (6, 2));
    for _ in 0..path.len() - 1 {
        game.advance_player_movement(PLAYER_STEP_DELAY);
    }
    assert_eq!(game.player.position(), (5, 2));
    assert_eq!(game.monsters[0].health(), 30);
    assert_eq!(game.turn, Turn::Player);
    assert!(!game.can_move());
    assert!(game.player.remaining_path().is_empty());
}

#[test]
fn newly_occupied_next_step_cancels_movement_without_attacking() {
    let mut game = Game::with_camera((0.0, 0.0));
    game.monsters = vec![monster(8, 2, 30)];
    act_at(&mut game, (5, 2));
    assert_eq!(game.player.position(), (3, 2));
    game.monsters.push(monster(4, 2, 30));
    game.advance_player_movement(PLAYER_STEP_DELAY);
    assert_eq!(game.player.position(), (3, 2));
    assert_eq!(game.monsters[1].health(), 30);
    assert!(game.player.remaining_path().is_empty());
    assert_eq!(game.turn, Turn::Player);
    assert!(!game.can_move());
}

#[test]
fn dead_player_cannot_start_movement_or_attack() {
    let mut game = Game::with_camera((0.0, 0.0));
    game.monsters = vec![monster(3, 2, 30)];
    game.player.take_damage(100);
    act_at(&mut game, (3, 2));
    act_at(&mut game, (2, 3));
    assert_eq!(game.monsters[0].health(), 30);
    assert_eq!(game.player.position(), (2, 2));
    assert_eq!(game.turn, Turn::Player);
    assert!(game.is_over());
}
