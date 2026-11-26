use super::PlayerActions;
use crate::mapas::{GameMap, Position};
use crate::movement::{Movement, TimedMovement};
use std::collections::VecDeque;

pub struct Warrior {
    position: Position,
    health: i32,
    score: i32,
    movement: TimedMovement,
}

impl Warrior {
    pub fn new(position: Position) -> Self {
        Self {
            position,
            health: 100,
            score: 0,
            movement: TimedMovement::default(),
        }
    }
}

impl PlayerActions for Warrior {
    fn position(&self) -> Position {
        self.position
    }
    fn movement_range(&self) -> usize {
        5
    }
    fn health(&self) -> i32 {
        self.health
    }
    fn score(&self) -> i32 {
        self.score
    }
    fn take_damage(&mut self, damage: i32) {
        self.health -= damage;
    }
    fn add_score(&mut self, points: i32) {
        self.score += points;
    }

    fn start_movement(&mut self, path: Vec<Position>) {
        self.movement.start(path);
    }

    fn advance_movement(&mut self, dt: f32, map: &impl GameMap, occupied: &[Position]) -> Movement {
        self.movement.advance(&mut self.position, dt, map, occupied)
    }

    fn remaining_path(&self) -> &VecDeque<Position> {
        self.movement.remaining_path()
    }
}

#[cfg(test)]
#[path = "../../../tests/unit/warrior.rs"]
mod tests;
