#![cfg(test)]
use super::*;
use soroban_sdk::{
    testutils::{storage::Persistent as _, Address as _, Ledger},
    Address, Env,
};

fn setup() -> (Env, ArcadeDiceClient<'static>) {
    let env = Env::default();
    env.mock_all_auths();
    let id = env.register(ArcadeDice, ());
    let client = ArcadeDiceClient::new(&env, &id);
    (env, client)
}

/// Da pasos por el sendero hasta lograr un avance que NO sea la cumbre. Devuelve el resultado.
fn climb_until_advance(client: &ArcadeDiceClient, p: &Address) -> ClimbResult {
    for _ in 0..500 {
        let r = client.climb(p, &0);
        if r.outcome == 1 {
            return r;
        }
    }
    panic!("sin avance en 500 intentos");
}

#[test]
fn version_is_two() {
    let (_e, client) = setup();
    assert_eq!(client.version(), 2);
}

#[test]
fn invalid_route_is_rejected() {
    let (env, client) = setup();
    let p = Address::generate(&env);
    assert_eq!(client.try_climb(&p, &2), Err(Ok(Error::InvalidRoute)));
}

#[test]
fn altitudes_match_the_bootcamp_camps() {
    assert_eq!(ALTITUDES, [1350, 2500, 3000, 3300, 3400, 3500, 3821]);
    assert_eq!(score_for_camp(0), 0);
    assert_eq!(score_for_camp(1), 115);
    assert_eq!(score_for_camp(6), 247);
}

#[test]
fn climb_results_are_consistent() {
    let (env, client) = setup();
    for i in 0..60u32 {
        let p = Address::generate(&env);
        let r = client.climb(&p, &(i % 2));
        assert!(r.roll < 100);
        assert_eq!(r.altitude, ALTITUDES[r.camp as usize]);
        assert_eq!(r.outcome == 0, r.roll >= r.chance);
    }
}
