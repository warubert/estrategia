use crate::mapas::{GameMap, Position};
use std::collections::VecDeque;

pub const MOVEMENT_STEP_DELAY: f32 = 0.15;

#[derive(Debug, PartialEq, Eq)]
pub enum Movement {
    Waiting,
    Stepped { position: Position, finished: bool },
    Blocked,
}

#[derive(Default)]
pub(crate) struct TimedMovement {
    path: VecDeque<Position>,
    step_timer: f32,
}

impl TimedMovement {
    pub(crate) fn start(&mut self, path: Vec<Position>) {
        self.path = path.into();
        self.step_timer = 0.0;
    }

    pub(crate) fn advance(
        &mut self,
        position: &mut Position,
        dt: f32,
        map: &impl GameMap,
        occupied: &[Position],
    ) -> Movement {
        self.step_timer -= dt;
        if self.step_timer > 0.0 {
            return Movement::Waiting;
        }
        let Some(next) = self.path.pop_front() else {
            return Movement::Blocked;
        };
        if !map.is_walkable(next) || occupied.contains(&next) {
            self.path.clear();
            return Movement::Blocked;
        }
        *position = next;
        let finished = self.path.is_empty();
        if !finished {
            self.step_timer = MOVEMENT_STEP_DELAY;
        }
        Movement::Stepped {
            position: next,
            finished,
        }
    }

    pub(crate) fn remaining_path(&self) -> &VecDeque<Position> {
        &self.path
    }
}
