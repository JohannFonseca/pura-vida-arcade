#![no_std]
//! Dado del Chirripo - Pura Vida Arcade.
//! Minijuego: adivina la cara del dado (1-6). Cada acierto sube tu racha.
//!
//! Estrategia de TTL (ver README):
//! - `Streak(player)`   -> storage TEMPORARY: la racha caliente expira sola (~1 hora).
//! - `Stats(player)`    -> storage PERSISTENT: historial del jugador, ~30 dias, se renueva al jugar.
//! - `Board`            -> storage PERSISTENT: salon de la fama, se renueva al jugar.
//! - `Games` / `Wins`   -> storage INSTANCE: contadores globales, viven con el contrato.

use soroban_sdk::{
    contract, contracterror, contractimpl, contracttype, symbol_short, Address, Env, Vec,
};

/// Ledgers por dia (~5 segundos por ledger).
pub const DAY_LEDGERS: u32 = 17_280;
/// La racha caliente dura ~1 hora (720 ledgers) si no vuelves a jugar.
pub const STREAK_TTL: u32 = 720;
/// Estadisticas del jugador: ~30 dias.
pub const STATS_TTL: u32 = 30 * DAY_LEDGERS;
/// Renovamos cuando queden menos de ~29 dias.
pub const STATS_THRESHOLD: u32 = 29 * DAY_LEDGERS;
/// Salon de la fama y contrato (instance): ~30 dias.
pub const BOARD_TTL: u32 = 30 * DAY_LEDGERS;
pub const BOARD_THRESHOLD: u32 = 29 * DAY_LEDGERS;
/// Maximo de entradas en el salon de la fama.
pub const BOARD_SIZE: u32 = 5;
/// Tope del multiplicador de racha.
pub const MAX_MULTIPLIER: u32 = 5;

#[contracterror]
#[derive(Copy, Clone, Debug, Eq, PartialEq, PartialOrd, Ord)]
#[repr(u32)]
pub enum Error {
    InvalidGuess = 1,
}

#[contracttype]
#[derive(Clone)]
pub enum DataKey {
    Stats(Address),
    Streak(Address),
    Board,
    Games,
    Wins,
}

#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct PlayerStats {
    pub games: u32,
    pub wins: u32,
    pub best_streak: u32,
    pub points: u32,
}

#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Streak {
    pub count: u32,
    pub expires_at: u32,
}

#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct BoardEntry {
    pub player: Address,
    pub points: u32,
}

#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct RollResult {
    pub roll: u32,
    pub won: bool,
    pub streak: u32,
    pub points_earned: u32,
    pub streak_expires_at: u32,
}

#[contract]
pub struct ArcadeDice;

#[contractimpl]
impl ArcadeDice {
    /// Version del contrato (util para verificar el despliegue).
    pub fn version(_env: Env) -> u32 {
        1
    }
}
