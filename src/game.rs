use crate::entities::DmgText;
#[cfg(test)]
use crate::mapas::Tile;
use crate::mapas::{GameMap, MAP, Mapa1, Position, to_screen, to_tile};
use crate::monstros::{Goblin, GoblinArcher, Monster, MonsterAction, MonsterBehavior};
use crate::personagens::{Movement, PlayerActions, Warrior};
use std::collections::VecDeque;

const MONSTER_TURN_DELAY: f32 = 0.3;
const DEFAULT_CAMERA: (f32, f32) = (640.0, 50.0);

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Turn {
    Player,
    PlayerMoving,
    Monster(usize),
    MonsterMoving(usize),
}

pub struct Game<M: GameMap = Mapa1, P: PlayerActions = Warrior, N: MonsterBehavior = Monster> {
    map: M,
    cam: (f32, f32),
    player: P,
    turn: Turn,
    monster_turn_timer: f32,
    movement_used: bool,
    attack_used: bool,
    monsters: Vec<N>,
    texts: Vec<DmgText>,
    next_text_id: u64,
    gold: Vec<(usize, usize)>,
}

impl Game {
    pub fn new() -> Self {
        Self::with_camera(DEFAULT_CAMERA)
    }

    fn with_camera(cam: (f32, f32)) -> Self {
        Game {
            map: Mapa1::new(),
            cam,
            player: Warrior::new((2, 2)),
            turn: Turn::Player,
            monster_turn_timer: 0.0,
            movement_used: false,
            attack_used: false,
            monsters: vec![
                Goblin::new((8, 8), 30).into(),
                GoblinArcher::new((12, 4), 30).into(),
                Goblin::new((15, 12), 30).into(),
            ],
            texts: vec![],
            next_text_id: 0,
            gold: vec![(3, 3), (10, 2), (16, 5), (6, 14), (17, 17)],
        }
    }
}

impl<M: GameMap, P: PlayerActions, N: MonsterBehavior> Game<M, P, N> {
    pub fn player(&self) -> &P {
        &self.player
    }

    pub fn map(&self) -> &M {
        &self.map
    }

    pub fn monsters(&self) -> &[N] {
        &self.monsters
    }

    pub fn gold(&self) -> &[(usize, usize)] {
        &self.gold
    }

    pub fn floating_texts(&self) -> &[DmgText] {
        &self.texts
    }

    pub fn camera(&self) -> (f32, f32) {
        self.cam
    }

    pub fn is_over(&self) -> bool {
        self.player.health() <= 0 || self.monsters.is_empty()
    }

    pub fn is_player_action_turn(&self) -> bool {
        self.turn == Turn::Player && !self.is_over()
    }

    pub fn can_move(&self) -> bool {
        self.is_player_action_turn() && !self.movement_used
    }

    pub fn is_player_moving(&self) -> bool {
        self.turn == Turn::PlayerMoving
    }

    pub fn can_attack(&self, attack_index: usize) -> bool {
        let tiles = self.attackable_player_tiles(attack_index);
        self.monsters
            .iter()
            .any(|monster| tiles.contains(&monster.position()))
    }

    pub fn attackable_player_tiles(&self, attack_index: usize) -> Vec<Position> {
        if !self.is_player_action_turn() || self.attack_used {
            return vec![];
        }

        let Some(attack) = self.player.attacks().get(attack_index) else {
            return vec![];
        };
        let monsters: Vec<_> = self
            .monsters
            .iter()
            .map(|monster| monster.position())
            .collect();
        attack.target_tiles(&self.map, self.player.position(), &monsters)
    }

    pub fn end_player_turn(&mut self) {
        if self.is_player_action_turn() {
            self.start_monster_turns();
        }
    }

    pub fn hovered_tile(&self, mouse: (f32, f32)) -> Option<Position> {
        let tile = to_tile(mouse.0, mouse.1, self.cam);
        (tile.0 >= 0 && tile.1 >= 0 && tile.0 < MAP as isize && tile.1 < MAP as isize)
            .then_some((tile.0 as usize, tile.1 as usize))
    }

    pub fn preview_path(&self, mouse: (f32, f32)) -> Vec<Position> {
        if self.turn == Turn::PlayerMoving {
            return self.player.remaining_path().iter().copied().collect();
        }

        if self.can_move()
            && let Some(tile) = self.hovered_tile(mouse)
        {
            return self.player_path(tile);
        }

        vec![]
    }

    pub fn reachable_player_tiles(&self) -> Vec<(Position, usize)> {
        if !self.can_move() {
            return vec![];
        }

        let start = self.player.position();
        let blocked: Vec<_> = self
            .monsters
            .iter()
            .map(|monster| monster.position())
            .collect();
        let mut distances = [[None; MAP]; MAP];
        let mut queue = VecDeque::from([start]);
        distances[start.1][start.0] = Some(0);

        while let Some((x, y)) = queue.pop_front() {
            let distance = distances[y][x].expect("queued tiles must have a distance");
            if distance == self.player.movement_range() {
                continue;
            }

            for (dx, dy) in [(0, -1), (0, 1), (-1, 0), (1, 0)] {
                let next_x = x as isize + dx;
                let next_y = y as isize + dy;
                if next_x < 0 || next_y < 0 || next_x >= MAP as isize || next_y >= MAP as isize {
                    continue;
                }
                let next = (next_x as usize, next_y as usize);
                if distances[next.1][next.0].is_none()
                    && !blocked.contains(&next)
                    && self.map.is_walkable(next)
                {
                    distances[next.1][next.0] = Some(distance + 1);
                    queue.push_back(next);
                }
            }
        }

        distances
            .iter()
            .enumerate()
            .flat_map(|(y, row)| {
                row.iter().enumerate().filter_map(move |(x, distance)| {
                    distance
                        .filter(|&distance| distance > 0)
                        .map(|distance| ((x, y), distance))
                })
            })
            .collect()
    }

    pub fn turn_text(&self) -> String {
        match self.turn {
            Turn::Player => "Turno: jogador".to_owned(),
            Turn::PlayerMoving => "Turno: jogador (movendo)".to_owned(),
            Turn::Monster(i) => format!("Turno: monstro {}/{}", i + 1, self.monsters.len()),
            Turn::MonsterMoving(i) => {
                format!("Turno: monstro {}/{} (movendo)", i + 1, self.monsters.len())
            }
        }
    }

    pub fn update(&mut self, dt: f32) -> bool {
        //victory/loss logic
        if self.is_over() {
            return true;
        }

        //update text animations
        self.texts.retain_mut(|t| {
            t.life -= dt;
            t.y -= 20. * dt;
            t.life > 0.
        });

        match self.turn {
            Turn::Player => {}
            Turn::PlayerMoving => self.advance_player_movement(dt),
            Turn::Monster(_) => self.advance_monster_turn(dt),
            Turn::MonsterMoving(_) => self.advance_monster_movement(dt),
        }

        self.is_over()
    }

    fn player_path(&self, target: (usize, usize)) -> Vec<(usize, usize)> {
        if !self.map.is_walkable(target) {
            return vec![];
        }
        let blocked: Vec<Position> = self
            .monsters
            .iter()
            .map(|m| m.position())
            .filter(|&position| position != target)
            .collect();
        let mut path = self.map.path(self.player.position(), target, &blocked);
        if path.len() > 1 && self.monsters.iter().any(|m| m.position() == target) {
            path.pop();
        }
        if path.len() > self.player.movement_range() {
            return vec![];
        }
        path
    }

    pub fn move_player_to(&mut self, target: Position) -> bool {
        if !self.can_move() {
            return false;
        }
        let path = self.player_path(target);
        if path.is_empty() {
            return false;
        }
        self.movement_used = true;
        self.player.start_movement(path);
        self.turn = Turn::PlayerMoving;
        self.advance_player_movement(0.0);
        true
    }

    pub fn attack_monster_at(&mut self, attack_index: usize, target: Position) -> bool {
        if !self.is_player_action_turn() || self.attack_used {
            return false;
        }
        if !self.attackable_player_tiles(attack_index).contains(&target) {
            return false;
        }
        let Some(i) = self
            .monsters
            .iter()
            .position(|monster| monster.position() == target)
        else {
            return false;
        };
        let damage = self.player.attacks()[attack_index].damage();
        self.attack_used = true;
        self.damage_monster(i, damage);
        if !self.is_over() {
            self.finish_player_action();
        }
        true
    }

    fn advance_player_movement(&mut self, dt: f32) {
        if self.turn != Turn::PlayerMoving || self.is_over() {
            return;
        }
        let occupied: Vec<_> = self.monsters.iter().map(|m| m.position()).collect();
        match self.player.advance_movement(dt, &self.map, &occupied) {
            Movement::Waiting => {}
            Movement::Blocked => self.finish_player_action(),
            Movement::Stepped {
                position: (nx, ny),
                finished,
            } => {
                if let Some(i) = self.gold.iter().position(|&g| g == (nx, ny)) {
                    self.gold.remove(i);
                    self.player.add_score(100);
                    let (sx, sy) = to_screen(nx, ny, self.cam);
                    self.add_floating_text(sx, sy - 40.0, -100);
                }
                if finished {
                    self.finish_player_action();
                }
            }
        }
    }

    fn start_monster_turns(&mut self) {
        self.turn = Turn::Monster(0);
        self.monster_turn_timer = MONSTER_TURN_DELAY;
    }

    fn finish_player_action(&mut self) {
        if self.movement_used && self.attack_used {
            self.start_monster_turns();
        } else {
            self.turn = Turn::Player;
        }
    }

    fn advance_monster_turn(&mut self, dt: f32) {
        if self.is_over() {
            return;
        }
        let Turn::Monster(i) = self.turn else {
            return;
        };
        self.monster_turn_timer -= dt;
        if self.monster_turn_timer > 0.0 {
            return;
        }

        let occupied: Vec<_> = self.monsters.iter().map(|m| m.position()).collect();
        match self.monsters[i].act(&self.map, self.player.position(), &occupied) {
            MonsterAction::Attack(damage) => {
                self.player.take_damage(damage);
                let (px, py) = self.player.position();
                let (sx, sy) = to_screen(px, py, self.cam);
                self.add_floating_text(sx, sy - 40.0, damage);
            }
            MonsterAction::Move => {
                self.turn = Turn::MonsterMoving(i);
                self.advance_monster_movement(0.0);
                return;
            }
            MonsterAction::Pass => {}
        }
        self.finish_monster_turn(i);
    }

    fn advance_monster_movement(&mut self, dt: f32) {
        let Turn::MonsterMoving(i) = self.turn else {
            return;
        };
        let mut occupied: Vec<_> = self
            .monsters
            .iter()
            .enumerate()
            .filter_map(|(index, monster)| (index != i).then_some(monster.position()))
            .collect();
        occupied.push(self.player.position());
        match self.monsters[i].advance_movement(dt, &self.map, &occupied) {
            Movement::Waiting => {}
            Movement::Blocked | Movement::Stepped { finished: true, .. } => {
                self.finish_monster_turn(i);
            }
            Movement::Stepped {
                finished: false, ..
            } => {}
        }
    }

    fn finish_monster_turn(&mut self, i: usize) {
        if self.is_over() {
            return;
        }
        if i + 1 < self.monsters.len() {
            self.turn = Turn::Monster(i + 1);
            self.monster_turn_timer = MONSTER_TURN_DELAY;
        } else {
            self.turn = Turn::Player;
            self.movement_used = false;
            self.attack_used = false;
        }
    }

    //helper function to damage a monster
    fn damage_monster(&mut self, idx: usize, dmg: i32) {
        self.monsters[idx].take_damage(dmg);

        //spawn text
        let (x, y) = self.monsters[idx].position();
        let (sx, sy) = to_screen(x, y, self.cam);
        self.add_floating_text(sx, sy, dmg);

        //kill logic
        if self.monsters[idx].health() <= 0 {
            self.monsters.remove(idx);
            self.player.add_score(50);
        }
    }

    fn add_floating_text(&mut self, x: f32, y: f32, dmg: i32) {
        let id = self.next_text_id;
        self.next_text_id = self.next_text_id.wrapping_add(1);
        self.texts.push(DmgText {
            id,
            x,
            y,
            dmg,
            life: 1.0,
        });
    }
}

#[cfg(test)]
#[path = "../tests/unit/game.rs"]
mod tests;
