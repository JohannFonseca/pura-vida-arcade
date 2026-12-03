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

#[test]
fn expedition_is_temporary_night_falls_but_history_persists() {
    let (env, client) = setup();
    let p = Address::generate(&env);
    climb_until_advance(&client, &p);
    assert!(client.get_expedition(&p).camp >= 1);

    // Pasa mas de ~1 hora sin dar otro paso: cae la noche y el storage TEMPORARY desaparece.
    env.ledger()
        .with_mut(|l| l.sequence_number += EXPEDITION_TTL + 5);
    assert_eq!(client.get_expedition(&p).camp, 0);
    assert_eq!(client.try_cash_out(&p), Err(Ok(Error::NothingToCashOut)));

    // El historial PERSISTENT sigue ahi.
    assert!(client.get_stats(&p).best_camp >= 1);
}

#[test]
fn climbing_after_night_starts_a_new_expedition() {
    let (env, client) = setup();
    let p = Address::generate(&env);
    climb_until_advance(&client, &p);
    env.ledger()
        .with_mut(|l| l.sequence_number += EXPEDITION_TTL + 5);
    let before = client.get_stats(&p).expeditions;
    client.climb(&p, &0);
    assert_eq!(client.get_stats(&p).expeditions, before + 1);
}

#[test]
fn leaderboard_is_sorted_capped_and_unique() {
    let (env, client) = setup();
    for _ in 0..8 {
        let p = Address::generate(&env);
        for _ in 0..30 {
            let r = client.climb(&p, &0);
            if r.outcome == 1 {
                client.cash_out(&p);
            }
        }
    }
    let board = client.leaderboard();
    assert!(board.len() <= BOARD_SIZE);
    let mut prev = u32::MAX;
    let mut seen = soroban_sdk::Vec::<Address>::new(&env);
    for e in board.iter() {
        assert!(e.points <= prev);
        prev = e.points;
        assert!(!seen.contains(&e.player));
        seen.push_back(e.player);
    }
}

#[test]
fn stats_ttl_extends_on_play_and_keep_alive() {
    let (env, client) = setup();
    let p = Address::generate(&env);
    client.climb(&p, &0);
    let id = client.address.clone();
    let key = DataKey::Stats(p.clone());
    let ttl1 = env.as_contract(&id, || env.storage().persistent().get_ttl(&key));
    assert!(ttl1 >= STATS_THRESHOLD);
    env.ledger()
        .with_mut(|l| l.sequence_number += 20 * DAY_LEDGERS);
    let ttl2 = env.as_contract(&id, || env.storage().persistent().get_ttl(&key));
    assert!(ttl2 < ttl1);
    client.keep_alive(&p);
    let ttl3 = env.as_contract(&id, || env.storage().persistent().get_ttl(&key));
    assert!(ttl3 >= STATS_THRESHOLD);
}

#[test]
fn global_counters_add_up() {
    let (env, client) = setup();
    let mut climbs = 0;
    for i in 0..25u32 {
        let p = Address::generate(&env);
        client.climb(&p, &(i % 2));
        climbs += 1;
    }
    let (c, falls, summits) = client.global_stats();
    assert_eq!(c, climbs);
    assert!(falls <= c && summits <= c);
}
