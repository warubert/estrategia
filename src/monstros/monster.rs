use super::{Goblin, GoblinArcher, MonsterAction, MonsterAppearance, MonsterBehavior};
use crate::mapas::{GameMap, Position};
use crate::movement::Movement;

pub enum Monster {
    Goblin(Goblin),
    GoblinArcher(GoblinArcher),
}

impl MonsterBehavior for Monster {
    fn position(&self) -> Position {
        match self {
            Self::Goblin(monster) => monster.position(),
            Self::GoblinArcher(monster) => monster.position(),
        }
    }

    fn appearance(&self) -> MonsterAppearance {
        match self {
            Self::Goblin(monster) => monster.appearance(),
            Self::GoblinArcher(monster) => monster.appearance(),
        }
    }

    fn movement_range(&self) -> usize {
        match self {
            Self::Goblin(monster) => monster.movement_range(),
            Self::GoblinArcher(monster) => monster.movement_range(),
        }
    }

    fn health(&self) -> i32 {
        match self {
            Self::Goblin(monster) => monster.health(),
            Self::GoblinArcher(monster) => monster.health(),
        }
    }

    fn take_damage(&mut self, damage: i32) {
        match self {
            Self::Goblin(monster) => monster.take_damage(damage),
            Self::GoblinArcher(monster) => monster.take_damage(damage),
        }
    }

    fn act(
        &mut self,
        map: &impl GameMap,
        player: Position,
        occupied: &[Position],
    ) -> MonsterAction {
        match self {
            Self::Goblin(monster) => monster.act(map, player, occupied),
            Self::GoblinArcher(monster) => monster.act(map, player, occupied),
        }
    }

    fn advance_movement(&mut self, dt: f32, map: &impl GameMap, occupied: &[Position]) -> Movement {
        match self {
            Self::Goblin(monster) => monster.advance_movement(dt, map, occupied),
            Self::GoblinArcher(monster) => monster.advance_movement(dt, map, occupied),
        }
    }
}

impl From<Goblin> for Monster {
    fn from(monster: Goblin) -> Self {
        Self::Goblin(monster)
    }
}

impl From<GoblinArcher> for Monster {
    fn from(monster: GoblinArcher) -> Self {
        Self::GoblinArcher(monster)
    }
}
