use crate::ataques::Attack;
use crate::mapas::{GameMap, Position};
use crate::movement::Movement;
use std::collections::VecDeque;

pub trait PlayerActions {
    fn position(&self) -> Position;
    fn movement_range(&self) -> usize;
    fn attacks(&self) -> &[Box<dyn Attack>];
    fn health(&self) -> i32;
    fn score(&self) -> i32;
    fn take_damage(&mut self, damage: i32);
    fn add_score(&mut self, points: i32);
    fn start_movement(&mut self, path: Vec<Position>);
    fn advance_movement(&mut self, dt: f32, map: &impl GameMap, occupied: &[Position]) -> Movement;
    fn remaining_path(&self) -> &VecDeque<Position>;
}
