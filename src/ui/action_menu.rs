use super::window::{self, WindowParts};
use bevy::{picking::hover::Hovered, prelude::*, ui::InteractionDisabled};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ActionOption {
    Move,
    Attack,
    AttackType(usize),
    EndTurn,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ActionMode {
    Menu,
    MoveTarget,
    AttackMenu,
    AttackTarget(usize),
}

#[derive(Resource)]
pub struct ActionMenuState {
    selected: ActionOption,
    selected_attack: usize,
    mode: ActionMode,
}

impl Default for ActionMenuState {
    fn default() -> Self {
        Self {
            selected: ActionOption::Move,
            selected_attack: 0,
            mode: ActionMode::Menu,
        }
    }
}

impl ActionMenuState {
    pub fn selected(&self) -> ActionOption {
        match self.mode {
            ActionMode::AttackMenu | ActionMode::AttackTarget(_) => {
                ActionOption::AttackType(self.selected_attack)
            }
            _ => self.selected,
        }
    }

    pub fn mode(&self) -> ActionMode {
        self.mode
    }

    pub fn navigate(&mut self, direction: isize, available: &[bool], can_move: bool) {
        if direction == 0 {
            return;
        }

        if self.mode == ActionMode::AttackMenu {
            if available.is_empty() {
                return;
            }
            for offset in 1..=available.len() {
                let index = (self.selected_attack as isize + direction.signum() * offset as isize)
                    .rem_euclid(available.len() as isize) as usize;
                if available[index] {
                    self.selected_attack = index;
                    return;
                }
            }
            return;
        }
        if self.mode != ActionMode::Menu {
            return;
        }
        let options = [
            ActionOption::Move,
            ActionOption::Attack,
            ActionOption::EndTurn,
        ];
        let current = options
            .iter()
            .position(|option| *option == self.selected)
            .expect("selected action must be present in the action menu");

        for offset in 1..=options.len() {
            let index = (current as isize + direction.signum() * offset as isize)
                .rem_euclid(options.len() as isize) as usize;
            let option = options[index];
            let enabled = match option {
                ActionOption::Move => can_move,
                ActionOption::Attack => available.iter().any(|enabled| *enabled),
                ActionOption::EndTurn => true,
                ActionOption::AttackType(_) => false,
            };
            if enabled {
                self.selected = option;
                return;
            }
        }
    }

    pub fn activate_selected(
        &mut self,
        available: &[bool],
        can_move: bool,
    ) -> Option<ActionOption> {
        self.activate(self.selected(), available, can_move)
    }

    pub fn activate(
        &mut self,
        option: ActionOption,
        available: &[bool],
        can_move: bool,
    ) -> Option<ActionOption> {
        match (self.mode, option) {
            (ActionMode::Menu, ActionOption::Move) if can_move => {
                self.selected = option;
                self.mode = ActionMode::MoveTarget;
            }
            (ActionMode::Menu, ActionOption::Attack) => {
                self.selected_attack = available.iter().position(|enabled| *enabled)?;
                self.selected = option;
                self.mode = ActionMode::AttackMenu;
            }
            (ActionMode::Menu, ActionOption::EndTurn) => self.selected = option,
            (ActionMode::AttackMenu, ActionOption::AttackType(index))
                if available.get(index) == Some(&true) =>
            {
                self.selected_attack = index;
                self.mode = ActionMode::AttackTarget(index);
            }
            _ => return None,
        }
        Some(option)
    }

    pub fn back(&mut self) -> bool {
        self.mode = match self.mode {
            ActionMode::Menu => return false,
            ActionMode::AttackTarget(_) => ActionMode::AttackMenu,
            ActionMode::MoveTarget | ActionMode::AttackMenu => ActionMode::Menu,
        };
        true
    }

    pub fn shows_button(&self, option: ActionOption) -> bool {
        match self.mode {
            ActionMode::Menu | ActionMode::MoveTarget => {
                !matches!(option, ActionOption::AttackType(_))
            }
            ActionMode::AttackMenu | ActionMode::AttackTarget(_) => {
                matches!(option, ActionOption::AttackType(_))
            }
        }
    }

    pub fn finish_action(&mut self, available: &[bool], can_move: bool) {
        self.mode = ActionMode::Menu;
        match self.selected {
            ActionOption::Move if !can_move => self.selected = ActionOption::Attack,
            ActionOption::Attack if !available.iter().any(|enabled| *enabled) => {
                self.selected = if can_move {
                    ActionOption::Move
                } else {
                    ActionOption::EndTurn
                };
            }
            ActionOption::AttackType(_) => {
                self.selected = if can_move {
                    ActionOption::Move
                } else {
                    ActionOption::EndTurn
                };
            }
            _ => {}
        }
    }

    pub fn reset(&mut self) {
        *self = Self::default();
    }
}

#[derive(Component)]
pub struct ActionMenuWindow;

#[derive(Component)]
pub struct ActionMenuButton(pub ActionOption);

pub fn spawn_action_menu(commands: &mut Commands, font: &Handle<Font>, attack_labels: &[&str]) {
    let WindowParts { panel, content } = window::spawn_window(
        commands,
        font,
        "Ações do jogador",
        Node {
            position_type: PositionType::Absolute,
            right: px(16),
            bottom: px(16),
            width: px(320),
            ..default()
        },
        Visibility::Hidden,
    );
    commands.entity(panel).insert(ActionMenuWindow);

    let move_button = window::spawn_button(commands, content, font, "Mover", true);
    commands
        .entity(move_button)
        .insert(ActionMenuButton(ActionOption::Move));

    let attack_button = window::spawn_button(commands, content, font, "Atacar", false);
    commands
        .entity(attack_button)
        .insert(ActionMenuButton(ActionOption::Attack));

    let end_turn_button = window::spawn_button(commands, content, font, "Encerrar turno", true);
    commands
        .entity(end_turn_button)
        .insert(ActionMenuButton(ActionOption::EndTurn));

    for (index, label) in attack_labels.iter().enumerate() {
        let button = window::spawn_button(commands, content, font, label, false);
        commands
            .entity(button)
            .insert(ActionMenuButton(ActionOption::AttackType(index)));
    }
}

pub fn hovered_action(
    buttons: &Query<(&ActionMenuButton, &Hovered, Has<InteractionDisabled>)>,
    menu: &ActionMenuState,
) -> Option<ActionOption> {
    buttons.iter().find_map(|(button, hovered, disabled)| {
        (hovered.get() && !disabled && menu.shows_button(button.0)).then_some(button.0)
    })
}

#[cfg(test)]
#[path = "../../tests/unit/action_menu.rs"]
mod tests;
