use crate::mapas::{GameMap, MAP, Position};

pub(super) fn straight_tiles(
    map: &dyn GameMap,
    origin: Position,
    monsters: &[Position],
    range: usize,
) -> Vec<Position> {
    let mut tiles = Vec::new();
    for (dx, dy) in [(0, -1), (0, 1), (-1, 0), (1, 0)] {
        let mut current = origin;
        for _ in 0..range {
            let Some(x) = current.0.checked_add_signed(dx) else {
                break;
            };
            let Some(y) = current.1.checked_add_signed(dy) else {
                break;
            };
            current = (x, y);
            if x >= MAP || y >= MAP || !map.is_walkable(current) {
                break;
            }
            tiles.push(current);
            if monsters.contains(&current) {
                break;
            }
        }
    }
    tiles
}
