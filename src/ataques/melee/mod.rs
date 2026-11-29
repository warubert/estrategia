use super::{Attack, geometry::straight_tiles};
use crate::mapas::{GameMap, Position};

pub struct MeleeAttack;

impl Attack for MeleeAttack {
    fn label(&self) -> &str {
        "Corpo a corpo"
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
        straight_tiles(map, origin, monsters, 1)
    }
}
