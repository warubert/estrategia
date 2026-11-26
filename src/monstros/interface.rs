use crate::mapas::{GameMap, Position};
use crate::movement::Movement;

#[derive(Debug, PartialEq, Eq)]
pub enum MonsterAction {
    Attack(i32),
    Move,
    Pass,
}

pub trait MonsterBehavior {
    fn position(&self) -> Position;
    fn movement_range(&self) -> usize;
    fn health(&self) -> i32;
    fn take_damage(&mut self, damage: i32);
    fn act(&mut self, map: &impl GameMap, player: Position, occupied: &[Position])
    -> MonsterAction;
    fn advance_movement(&mut self, dt: f32, map: &impl GameMap, occupied: &[Position]) -> Movement;
}
