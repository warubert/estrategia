use super::*;

#[test]
fn keyboard_navigation_skips_disabled_attack_and_wraps() {
    let mut menu = ActionMenuState::default();
    menu.navigate(1, &[false, false], true);
    assert_eq!(menu.selected(), ActionOption::EndTurn);
    menu.navigate(1, &[false, false], true);
    assert_eq!(menu.selected(), ActionOption::Move);
    menu.navigate(1, &[false, true], true);
    assert_eq!(menu.selected(), ActionOption::Attack);
}

#[test]
fn attack_submenu_navigates_enabled_types_and_backtracks_without_action() {
    let mut menu = ActionMenuState::default();
    let available = [true, false, true];
    assert_eq!(
        menu.activate(ActionOption::Attack, &available, true),
        Some(ActionOption::Attack)
    );
    assert_eq!(menu.mode(), ActionMode::AttackMenu);
    assert_eq!(menu.selected(), ActionOption::AttackType(0));
    menu.navigate(1, &available, true);
    assert_eq!(menu.selected(), ActionOption::AttackType(2));
    assert_eq!(
        menu.activate(ActionOption::AttackType(1), &available, true),
        None
    );
    assert_eq!(
        menu.activate_selected(&available, true),
        Some(ActionOption::AttackType(2))
    );
    assert_eq!(menu.mode(), ActionMode::AttackTarget(2));
    assert!(menu.back());
    assert_eq!(menu.mode(), ActionMode::AttackMenu);
    assert!(menu.back());
    assert_eq!(menu.mode(), ActionMode::Menu);
}

#[test]
fn disabled_attack_cannot_be_activated_and_end_turn_is_a_command() {
    let mut menu = ActionMenuState::default();
    assert_eq!(
        menu.activate(ActionOption::Attack, &[false, false], true),
        None
    );
    assert_eq!(menu.mode(), ActionMode::Menu);
    assert_eq!(
        menu.activate(ActionOption::EndTurn, &[], true),
        Some(ActionOption::EndTurn)
    );
    assert_eq!(menu.mode(), ActionMode::Menu);
}

#[test]
fn move_target_can_be_cancelled() {
    let mut menu = ActionMenuState::default();
    assert_eq!(menu.activate_selected(&[], true), Some(ActionOption::Move));
    assert_eq!(menu.mode(), ActionMode::MoveTarget);
    assert!(menu.back());
    assert_eq!(menu.mode(), ActionMode::Menu);
}

#[test]
fn spent_movement_is_skipped_and_cannot_be_activated() {
    let mut menu = ActionMenuState::default();
    assert_eq!(menu.activate(ActionOption::Move, &[], false), None);
    menu.navigate(1, &[true, false], false);
    assert_eq!(menu.selected(), ActionOption::Attack);

    menu.finish_action(&[true, false], false);
    assert_eq!(menu.selected(), ActionOption::Attack);
}
