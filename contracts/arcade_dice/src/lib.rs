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

    /// Da un paso de la escalada. `route`: 0 = sendero seguro (+1 campamento, 75 %),
    /// 1 = atajo por la cresta (+2 campamentos, 45 %). Si no hay expedicion activa, empieza una.
    /// Si fallas, caes y pierdes la expedicion. Si llegas a la cumbre, cobras automaticamente.
    #[allow(deprecated)]
    pub fn climb(env: Env, player: Address, route: u32) -> Result<ClimbResult, Error> {
        player.require_auth();
        let (chance, jump) = match route {
            0 => (SAFE_CHANCE, 1u32),
            1 => (SHORTCUT_CHANCE, 2u32),
            _ => return Err(Error::InvalidRoute),
        };

        let exp_key = DataKey::Expedition(player.clone());
        let existing = env
            .storage()
            .temporary()
            .get::<_, Expedition>(&exp_key);
        let starting = existing.is_none();
        let current = existing.unwrap_or(Expedition {
            camp: 0,
            steps: 0,
            expires_at: 0,
        });

        let mut stats = Self::load_stats(&env, &player);
        if starting {
            stats.expeditions += 1;
        }

        // El contrato decide: tirada 0..99, exito si cae por debajo de la probabilidad.
        let roll: u32 = env.prng().gen_range::<u64>(0..100) as u32;
        let success = roll < chance;

        let result;
        if !success {
            // Caida: la expedicion se pierde.
            env.storage().temporary().remove(&exp_key);
            stats.falls += 1;
            Self::bump_counter(&env, DataKey::Falls);
            result = ClimbResult {
                outcome: 0,
                camp: current.camp,
                altitude: ALTITUDES[current.camp as usize],
                roll,
                chance,
                expires_at: 0,
                points_banked: 0,
            };
        } else {
            let camp = (current.camp + jump).min(TOP_CAMP);
            if camp > stats.best_camp {
                stats.best_camp = camp;
            }
            if camp == TOP_CAMP {
                // Cumbre: cobro automatico con bono.
                let banked = score_for_camp(camp) + SUMMIT_BONUS;
                stats.points += banked;
                stats.summits += 1;
                env.storage().temporary().remove(&exp_key);
                Self::bump_counter(&env, DataKey::Summits);
                Self::update_board(&env, &player, stats.points);
                result = ClimbResult {
                    outcome: 2,
                    camp,
                    altitude: ALTITUDES[camp as usize],
                    roll,
                    chance,
                    expires_at: 0,
                    points_banked: banked,
                };
            } else {
                let expires_at = env.ledger().sequence() + EXPEDITION_TTL;
                env.storage().temporary().set(
                    &exp_key,
                    &Expedition {
                        camp,
                        steps: current.steps + 1,
                        expires_at,
                    },
                );
                // TTL corto: si no das otro paso, cae la noche y la expedicion se borra sola.
                env.storage()
                    .temporary()
                    .extend_ttl(&exp_key, EXPEDITION_TTL, EXPEDITION_TTL);
                result = ClimbResult {
                    outcome: 1,
                    camp,
                    altitude: ALTITUDES[camp as usize],
                    roll,
                    chance,
                    expires_at,
                    points_banked: 0,
                };
            }
        }

        Self::save_stats(&env, &player, &stats);
        Self::bump_counter(&env, DataKey::Climbs);
        env.storage()
            .instance()
            .extend_ttl(BOARD_THRESHOLD, BOARD_TTL);
        env.events().publish(
            (symbol_short!("climb"), player),
            (result.outcome, result.camp, result.roll),
        );
        Ok(result)
    }

    /// Cobra: guarda los puntos del campamento actual y baja sano y salvo.
    #[allow(deprecated)]
    pub fn cash_out(env: Env, player: Address) -> Result<u32, Error> {
        player.require_auth();
        let exp_key = DataKey::Expedition(player.clone());
        let exp = env
            .storage()
            .temporary()
            .get::<_, Expedition>(&exp_key)
            .ok_or(Error::NothingToCashOut)?;
        if exp.camp == 0 {
            return Err(Error::NothingToCashOut);
        }
        let banked = score_for_camp(exp.camp);
        let mut stats = Self::load_stats(&env, &player);
        stats.points += banked;
        Self::save_stats(&env, &player, &stats);
        env.storage().temporary().remove(&exp_key);
        Self::update_board(&env, &player, stats.points);
        env.storage()
            .instance()
            .extend_ttl(BOARD_THRESHOLD, BOARD_TTL);
        env.events()
            .publish((symbol_short!("cashout"), player), (exp.camp, banked));
        Ok(banked)
    }

    /// Historial persistente del jugador.
    pub fn get_stats(env: Env, player: Address) -> PlayerStats {
        Self::load_stats(&env, &player)
    }

    /// Expedicion viva (camp = 0 y expires_at = 0 si no hay o ya cayo la noche).
    pub fn get_expedition(env: Env, player: Address) -> Expedition {
        env.storage()
            .temporary()
            .get(&DataKey::Expedition(player))
            .unwrap_or(Expedition {
                camp: 0,
                steps: 0,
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

    /// Contadores globales: (pasos dados, caidas, cumbres).
    pub fn global_stats(env: Env) -> (u32, u32, u32) {
        let g = |k: DataKey| -> u32 { env.storage().instance().get(&k).unwrap_or(0) };
        (g(DataKey::Climbs), g(DataKey::Falls), g(DataKey::Summits))
    }

    /// Cualquiera puede extender el TTL del historial y del salon de la fama.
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
    fn load_stats(env: &Env, player: &Address) -> PlayerStats {
        env.storage()
            .persistent()
            .get(&DataKey::Stats(player.clone()))
            .unwrap_or(PlayerStats {
                expeditions: 0,
                summits: 0,
                falls: 0,
                best_camp: 0,
                points: 0,
            })
    }

    fn save_stats(env: &Env, player: &Address, stats: &PlayerStats) {
        let key = DataKey::Stats(player.clone());
        env.storage().persistent().set(&key, stats);
        env.storage()
            .persistent()
            .extend_ttl(&key, STATS_THRESHOLD, STATS_TTL);
    }

    fn bump_counter(env: &Env, key: DataKey) {
        let n: u32 = env.storage().instance().get(&key).unwrap_or(0);
        env.storage().instance().set(&key, &(n + 1));
    }

    /// Inserta/actualiza al jugador en el top 5 (mayor a menor) y renueva el TTL.
    fn update_board(env: &Env, player: &Address, points: u32) {
        let old: Vec<BoardEntry> = env
            .storage()
            .persistent()
            .get(&DataKey::Board)
            .unwrap_or(Vec::new(env));
        let mut rest: Vec<BoardEntry> = Vec::new(env);
        for e in old.iter() {
            if e.player != *player {
                rest.push_back(e);
            }
        }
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
