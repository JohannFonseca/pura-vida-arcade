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

#[test]
fn falling_ends_the_expedition_and_counts_a_fall() {
    let (env, client) = setup();
    // Buscamos un jugador que caiga en su primer paso.
    for _ in 0..200 {
        let p = Address::generate(&env);
        let r = client.climb(&p, &1);
        if r.outcome == 0 {
            assert_eq!(r.camp, 0);
            assert_eq!(client.get_expedition(&p).expires_at, 0);
            let s = client.get_stats(&p);
            assert_eq!(s.falls, 1);
            assert_eq!(s.points, 0);
            assert_eq!(s.expeditions, 1);
            return;
        }
    }
    panic!("nadie cayo");
}

#[test]
fn advancing_keeps_a_live_expedition() {
    let (env, client) = setup();
    let p = Address::generate(&env);
    let r = climb_until_advance(&client, &p);
    let e = client.get_expedition(&p);
    assert_eq!(e.camp, r.camp);
    assert_eq!(e.expires_at, r.expires_at);
    assert!(client.get_stats(&p).best_camp >= 1);
}

#[test]
fn cash_out_requires_an_expedition() {
    let (env, client) = setup();
    let p = Address::generate(&env);
    assert_eq!(client.try_cash_out(&p), Err(Ok(Error::NothingToCashOut)));
}

#[test]
fn cash_out_banks_points_and_ends_expedition() {
    let (env, client) = setup();
    let p = Address::generate(&env);
    let r = climb_until_advance(&client, &p);
    let banked = client.cash_out(&p);
    assert_eq!(banked, score_for_camp(r.camp));
    assert_eq!(client.get_stats(&p).points, banked);
    assert_eq!(client.get_expedition(&p).camp, 0);
    assert_eq!(client.try_cash_out(&p), Err(Ok(Error::NothingToCashOut)));
    assert_eq!(client.leaderboard().get(0).unwrap().points, banked);
}

#[test]
fn reaching_the_summit_banks_score_plus_bonus() {
    let (env, client) = setup();
    for _ in 0..400 {
        let p = Address::generate(&env);
        loop {
            let r = client.climb(&p, &0);
            if r.outcome == 2 {
                assert_eq!(r.camp, TOP_CAMP);
                assert_eq!(r.points_banked, score_for_camp(TOP_CAMP) + SUMMIT_BONUS);
                let s = client.get_stats(&p);
                assert_eq!(s.summits, 1);
                assert_eq!(s.points, r.points_banked);
                assert_eq!(client.get_expedition(&p).expires_at, 0);
                return;
            }
            if r.outcome == 0 {
                break;
            }
        }
    }
    panic!("nadie llego a la cumbre");
}

#[test]
#[should_panic]
fn climb_requires_player_auth() {
    let env = Env::default();
    let id = env.register(ArcadeDice, ());
    let client = ArcadeDiceClient::new(&env, &id);
    client.climb(&Address::generate(&env), &0);
}
