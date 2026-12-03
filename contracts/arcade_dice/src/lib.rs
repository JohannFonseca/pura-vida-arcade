#![no_std]
//! Dado del Chirripo - Pura Vida Arcade.
//! Minijuego: adivina la cara del dado (1-6). Cada acierto sube tu racha.

use soroban_sdk::{contract, contracterror, contractimpl, Env};

#[contracterror]
#[derive(Copy, Clone, Debug, Eq, PartialEq, PartialOrd, Ord)]
#[repr(u32)]
pub enum Error {
    InvalidGuess = 1,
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
