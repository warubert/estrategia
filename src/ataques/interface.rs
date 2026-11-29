use crate::mapas::{GameMap, Position};

pub trait Attack: Send + Sync {
    fn label(&self) -> &str;
    fn damage(&self) -> i32;
    /// Retorna tiles selecionáveis dentro do mapa, incluindo tiles vazios.
    fn target_tiles(
        &self,
        map: &dyn GameMap,
        origin: Position,
        monsters: &[Position],
    ) -> Vec<Position>;
}
