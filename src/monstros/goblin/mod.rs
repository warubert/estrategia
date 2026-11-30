use super::{MonsterAction, MonsterAppearance, MonsterBehavior};
use crate::mapas::{GameMap, Position, dist};
use crate::movement::{Movement, TimedMovement};

pub struct Goblin {
    position: Position,
    health: i32,
    movement: TimedMovement,
}

impl Goblin {
    pub fn new(position: Position, health: i32) -> Self {
        Self {
            position,
            health,
            movement: TimedMovement::default(),
        }
    }
}

impl MonsterBehavior for Goblin {
    fn position(&self) -> Position {
        self.position
    }
    fn appearance(&self) -> MonsterAppearance {
        MonsterAppearance::Goblin
    }
    fn movement_range(&self) -> usize {
        3
    }
    fn health(&self) -> i32 {
        self.health
    }
    fn take_damage(&mut self, damage: i32) {
        self.health -= damage;
    }

    fn act(
        &mut self,
        map: &impl GameMap,
        player: Position,
        occupied: &[Position],
    ) -> MonsterAction {
        self.movement.start(vec![]);
        if dist(self.position, player) == 1 {
            return MonsterAction::Attack(5);
        }
        let blocked: Vec<_> = occupied
            .iter()
            .copied()
            .filter(|&position| position != self.position)
            .collect();
        let mut path = map.path(self.position, player, &blocked);
        path.truncate(self.movement_range());
        if path.last() == Some(&player) {
            path.pop();
        }
        if !path.is_empty() {
            self.movement.start(path);
            return MonsterAction::Move;
        }
        MonsterAction::Pass
    }

    fn advance_movement(&mut self, dt: f32, map: &impl GameMap, occupied: &[Position]) -> Movement {
        self.movement.advance(&mut self.position, dt, map, occupied)
    }
}

#[cfg(test)]
#[path = "../../../tests/unit/goblin.rs"]
mod tests;
