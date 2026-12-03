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

    /// Juega una ronda: adivina la cara del dado (1-6).
    /// Requiere la firma del jugador. El resultado lo decide el contrato (PRNG de Soroban).
    #[allow(deprecated)]
    pub fn play(env: Env, player: Address, guess: u32) -> Result<RollResult, Error> {
        player.require_auth();
        if guess < 1 || guess > 6 {
            return Err(Error::InvalidGuess);
        }

        let roll: u32 = env.prng().gen_range::<u64>(1..=6) as u32;
        let won = roll == guess;

        // --- Racha caliente (TEMPORARY): si expiro, empieza en 0.
        let streak_key = DataKey::Streak(player.clone());
        let previous: u32 = env
            .storage()
            .temporary()
            .get::<_, Streak>(&streak_key)
            .map(|s| s.count)
            .unwrap_or(0);
        let streak_count = if won { previous + 1 } else { 0 };
        let expires_at = env.ledger().sequence() + STREAK_TTL;
        env.storage().temporary().set(
            &streak_key,
            &Streak {
                count: streak_count,
                expires_at,
            },
        );
        env.storage()
            .temporary()
            .extend_ttl(&streak_key, STREAK_TTL, STREAK_TTL);

        // --- Puntos: 10 x multiplicador de racha (tope 5x).
        let points_earned = if won {
            10 * streak_count.min(MAX_MULTIPLIER)
        } else {
            0
        };

        // --- Estadisticas del jugador (PERSISTENT).
        let stats_key = DataKey::Stats(player.clone());
        let mut stats = env
            .storage()
            .persistent()
            .get::<_, PlayerStats>(&stats_key)
            .unwrap_or(PlayerStats {
                games: 0,
                wins: 0,
                best_streak: 0,
                points: 0,
            });
        stats.games += 1;
        if won {
            stats.wins += 1;
        }
        if streak_count > stats.best_streak {
            stats.best_streak = streak_count;
        }
        stats.points += points_earned;
        env.storage().persistent().set(&stats_key, &stats);
        env.storage()
            .persistent()
            .extend_ttl(&stats_key, STATS_THRESHOLD, STATS_TTL);

        // --- Salon de la fama (PERSISTENT, top 5 por puntos).
        Self::update_board(&env, &player, stats.points);

        // --- Contadores globales (INSTANCE).
        let games: u32 = env.storage().instance().get(&DataKey::Games).unwrap_or(0);
        let wins: u32 = env.storage().instance().get(&DataKey::Wins).unwrap_or(0);
        env.storage().instance().set(&DataKey::Games, &(games + 1));
        env.storage()
            .instance()
            .set(&DataKey::Wins, &(wins + if won { 1 } else { 0 }));
        env.storage()
            .instance()
            .extend_ttl(BOARD_THRESHOLD, BOARD_TTL);

        env.events()
            .publish((symbol_short!("played"), player), (roll, won, streak_count));

        Ok(RollResult {
            roll,
            won,
            streak: streak_count,
            points_earned,
            streak_expires_at: expires_at,
        })
    }

    /// Estadisticas persistentes del jugador.
    pub fn get_stats(env: Env, player: Address) -> PlayerStats {
        env.storage()
            .persistent()
            .get(&DataKey::Stats(player))
            .unwrap_or(PlayerStats {
                games: 0,
                wins: 0,
                best_streak: 0,
                points: 0,
            })
    }

    /// Racha caliente viva (0 si ya expiro: el storage TEMPORARY desaparece solo).
    pub fn get_streak(env: Env, player: Address) -> Streak {
        env.storage()
            .temporary()
            .get(&DataKey::Streak(player))
            .unwrap_or(Streak {
                count: 0,
                expires_at: 0,
            })
    }

    /// Top 5 del salon de la fama.
    pub fn leaderboard(env: Env) -> Vec<BoardEntry> {
        env.storage()
            .persistent()
            .get(&DataKey::Board)
            .unwrap_or(Vec::new(&env))
    }

    /// Contadores globales: (partidas, aciertos).
    pub fn global_stats(env: Env) -> (u32, u32) {
        let games: u32 = env.storage().instance().get(&DataKey::Games).unwrap_or(0);
        let wins: u32 = env.storage().instance().get(&DataKey::Wins).unwrap_or(0);
        (games, wins)
    }

    /// Cualquiera puede mantener vivo el historial de un jugador y el salon de la fama
    /// (no modifica datos, solo extiende el TTL persistente). Util antes de que expiren.
    pub fn keep_alive(env: Env, player: Address) {
        let stats_key = DataKey::Stats(player);
        if env.storage().persistent().has(&stats_key) {
            env.storage()
                .persistent()
                .extend_ttl(&stats_key, STATS_THRESHOLD, STATS_TTL);
        }
        if env.storage().persistent().has(&DataKey::Board) {
            env.storage()
                .persistent()
                .extend_ttl(&DataKey::Board, BOARD_THRESHOLD, BOARD_TTL);
        }
        env.storage()
            .instance()
            .extend_ttl(BOARD_THRESHOLD, BOARD_TTL);
    }
}

impl ArcadeDice {
    /// Inserta/actualiza al jugador en el top 5 (ordenado de mayor a menor) y renueva el TTL.
    fn update_board(env: &Env, player: &Address, points: u32) {
        let old: Vec<BoardEntry> = env
            .storage()
            .persistent()
            .get(&DataKey::Board)
            .unwrap_or(Vec::new(env));

        // Quitamos la entrada previa del jugador (si existia).
        let mut rest: Vec<BoardEntry> = Vec::new(env);
        for e in old.iter() {
            if e.player != *player {
                rest.push_back(e);
            }
        }

        // Insertamos en la posicion correcta.
        let mut board: Vec<BoardEntry> = Vec::new(env);
        let mut inserted = false;
        for e in rest.iter() {
            if !inserted && points > e.points {
                board.push_back(BoardEntry {
                    player: player.clone(),
                    points,
                });
                inserted = true;
            }
            board.push_back(e);
        }
        if !inserted {
            board.push_back(BoardEntry {
                player: player.clone(),
                points,
            });
        }
        while board.len() > BOARD_SIZE {
            board.pop_back();
        }

        env.storage().persistent().set(&DataKey::Board, &board);
        env.storage()
            .persistent()
            .extend_ttl(&DataKey::Board, BOARD_THRESHOLD, BOARD_TTL);
    }
}

#[cfg(test)]
mod test;
