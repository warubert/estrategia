use super::{Attack, geometry::straight_tiles};
use crate::mapas::{GameMap, Position};

pub struct RangedAttack {
    range: usize,
}

impl RangedAttack {
    pub fn new(range: usize) -> Self {
        Self { range }
    }
}

impl Attack for RangedAttack {
    fn label(&self) -> &str {
        "À distância"
    }

    fn damage(&self) -> i32 {
        10
    }

    fn target_tiles(
        &self,
        map: &dyn GameMap,
        origin: Position,
        monsters: &[Position],
    ) -> Vec<Position> {
        straight_tiles(map, origin, monsters, self.range)
    }
}
