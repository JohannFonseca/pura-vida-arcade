#![cfg(test)]
use super::*;
use soroban_sdk::{testutils::Address as _, Address, Env};

fn setup() -> (Env, ArcadeDiceClient<'static>) {
    let env = Env::default();
    env.mock_all_auths();
    let id = env.register(ArcadeDice, ());
    let client = ArcadeDiceClient::new(&env, &id);
    (env, client)
}

#[test]
fn version_is_one() {
    let (_env, client) = setup();
    assert_eq!(client.version(), 1);
}

#[test]
fn invalid_guess_is_rejected() {
    let (env, client) = setup();
    let p = Address::generate(&env);
    assert_eq!(client.try_play(&p, &0), Err(Ok(Error::InvalidGuess)));
    assert_eq!(client.try_play(&p, &7), Err(Ok(Error::InvalidGuess)));
}

#[test]
fn roll_is_always_between_one_and_six() {
    let (env, client) = setup();
    let p = Address::generate(&env);
    for i in 0..40u32 {
        let r = client.play(&p, &(i % 6 + 1));
        assert!(r.roll >= 1 && r.roll <= 6);
    }
}
