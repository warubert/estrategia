mod geometry;
mod interface;
mod melee;
mod ranged;

pub use interface::Attack;
pub use melee::MeleeAttack;
pub use ranged::RangedAttack;

#[cfg(test)]
#[path = "../../tests/unit/attacks.rs"]
mod tests;
