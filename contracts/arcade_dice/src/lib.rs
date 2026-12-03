#![no_std]
//! Escalada al Chirripo - Pura Vida Arcade.
//! Juego de "arriesgar o cobrar": subes por los campamentos reales del bootcamp.
//! Cada paso puede ser un sendero seguro o un atajo peligroso. Si caes, pierdes la expedicion.
//! Si cobras, guardas los puntos de la altura alcanzada.
//!
//! Estrategia de TTL (ver README):
//! - `Expedition(player)` -> storage TEMPORARY: si te quedas dormido en la montana (~1 h), cae la noche y la expedicion se pierde.
//! - `Stats(player)`      -> storage PERSISTENT: historial, ~30 dias, se renueva al jugar.
//! - `Board`              -> storage PERSISTENT: salon de la fama, se renueva al jugar.
//! - `Climbs`/`Falls`/`Summits` -> storage INSTANCE: contadores globales.

use soroban_sdk::{
    contract, contracterror, contractimpl, contracttype, symbol_short, Address, Env, Vec,
};

/// Altitud (m) de cada campamento: base + Campamentos 01 a 05 + Cumbre.
pub const ALTITUDES: [u32; 7] = [1350, 2500, 3000, 3300, 3400, 3500, 3821];
pub const TOP_CAMP: u32 = 6;
pub const SUMMIT_BONUS: u32 = 100;

/// Probabilidades de exito (%) por ruta.
pub const SAFE_CHANCE: u32 = 75; // Sendero: +1 campamento
pub const SHORTCUT_CHANCE: u32 = 45; // Atajo: +2 campamentos

pub const DAY_LEDGERS: u32 = 17_280;
/// La expedicion vive ~1 hora (720 ledgers de ~5 s) desde tu ultimo paso.
pub const EXPEDITION_TTL: u32 = 720;
pub const STATS_TTL: u32 = 30 * DAY_LEDGERS;
pub const STATS_THRESHOLD: u32 = 29 * DAY_LEDGERS;
pub const BOARD_TTL: u32 = 30 * DAY_LEDGERS;
pub const BOARD_THRESHOLD: u32 = 29 * DAY_LEDGERS;
pub const BOARD_SIZE: u32 = 5;

#[contracterror]
#[derive(Copy, Clone, Debug, Eq, PartialEq, PartialOrd, Ord)]
#[repr(u32)]
pub enum Error {
    InvalidRoute = 1,
    NothingToCashOut = 2,
}

#[contracttype]
#[derive(Clone)]
pub enum DataKey {
    Stats(Address),
    Expedition(Address),
    Board,
    Climbs,
    Falls,
    Summits,
}

#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct PlayerStats {
    pub expeditions: u32,
    pub summits: u32,
    pub falls: u32,
    pub best_camp: u32,
    pub points: u32,
}

#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Expedition {
    pub camp: u32,
    pub steps: u32,
    pub expires_at: u32,
}

#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct BoardEntry {
    pub player: Address,
    pub points: u32,
}

/// outcome: 0 = caiste, 1 = avanzaste, 2 = cumbre.
#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ClimbResult {
    pub outcome: u32,
    pub camp: u32,
    pub altitude: u32,
    pub roll: u32,
    pub chance: u32,
    pub expires_at: u32,
    pub points_banked: u32,
}

/// Puntos por haber llegado al campamento `camp`: 1 punto por cada 10 m sobre la base.
pub fn score_for_camp(camp: u32) -> u32 {
    (ALTITUDES[camp as usize] - ALTITUDES[0]) / 10
}

#[contract]
pub struct ArcadeDice;

#[contractimpl]
impl ArcadeDice {
    pub fn version(_env: Env) -> u32 {
        2
    }
}

#[cfg(test)]
mod test;
