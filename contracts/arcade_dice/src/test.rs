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

#[test]
fn stats_track_games_wins_and_points() {
    let (env, client) = setup();
    let p = Address::generate(&env);
    let mut wins = 0u32;
    let mut points = 0u32;
    let mut streak = 0u32;
    for i in 0..30u32 {
        let r = client.play(&p, &(i % 6 + 1));
        streak = if r.won { streak + 1 } else { 0 };
        if r.won {
            wins += 1;
        }
        assert_eq!(r.streak, streak);
        points += r.points_earned;
    }
    let s = client.get_stats(&p);
    assert_eq!(s.games, 30);
    assert_eq!(s.wins, wins);
    assert_eq!(s.points, points);
    assert_eq!(client.global_stats(), (30, wins));
}

#[test]
fn points_follow_streak_multiplier_cap() {
    let (env, client) = setup();
    let p = Address::generate(&env);
    for i in 0..200u32 {
        let r = client.play(&p, &(i % 6 + 1));
        if r.won {
            assert_eq!(r.points_earned, 10 * r.streak.min(MAX_MULTIPLIER));
        } else {
            assert_eq!(r.points_earned, 0);
            assert_eq!(r.streak, 0);
        }
    }
}

#[test]
#[should_panic]
fn play_requires_player_auth() {
    let env = Env::default(); // sin mock_all_auths
    let id = env.register(ArcadeDice, ());
    let client = ArcadeDiceClient::new(&env, &id);
    let p = Address::generate(&env);
    client.play(&p, &3);
}

use soroban_sdk::testutils::{storage::Persistent as _, Ledger};

/// Juega hasta lograr un acierto y devuelve el resultado.
fn play_until_win(client: &ArcadeDiceClient, p: &Address) -> RollResult {
    for i in 0..500u32 {
        let r = client.play(p, &(i % 6 + 1));
        if r.won {
            return r;
        }
    }
    panic!("no hubo acierto en 500 intentos");
}

#[test]
fn temporary_streak_expires_but_persistent_stats_survive() {
    let (env, client) = setup();
    let p = Address::generate(&env);
    let r = play_until_win(&client, &p);
    assert!(client.get_streak(&p).count >= 1);
    assert_eq!(client.get_streak(&p).expires_at, r.streak_expires_at);

    // Pasa mas de ~1 hora sin jugar: la racha (TEMPORARY) desaparece sola.
    env.ledger().with_mut(|l| l.sequence_number += STREAK_TTL + 5);
    assert_eq!(client.get_streak(&p).count, 0);

    // El historial (PERSISTENT) sigue ahi.
    let s = client.get_stats(&p);
    assert!(s.wins >= 1 && s.games >= 1);
}

#[test]
fn playing_after_expiry_restarts_streak_from_one() {
    let (env, client) = setup();
    let p = Address::generate(&env);
    play_until_win(&client, &p);
    env.ledger().with_mut(|l| l.sequence_number += STREAK_TTL + 5);
    let r = play_until_win(&client, &p);
    assert_eq!(r.streak, 1);
}

#[test]
fn leaderboard_is_sorted_and_capped_at_five() {
    let (env, client) = setup();
    for _ in 0..8 {
        let p = Address::generate(&env);
        for i in 0..60u32 {
            client.play(&p, &(i % 6 + 1));
        }
    }
    let board = client.leaderboard();
    assert!(board.len() <= BOARD_SIZE);
    let mut prev = u32::MAX;
    for e in board.iter() {
        assert!(e.points <= prev);
        prev = e.points;
    }
}

#[test]
fn leaderboard_has_no_duplicate_players() {
    let (env, client) = setup();
    let p = Address::generate(&env);
    for i in 0..40u32 {
        client.play(&p, &(i % 6 + 1));
    }
    assert_eq!(client.leaderboard().len(), 1);
}

#[test]
fn stats_ttl_is_extended_on_play_and_keep_alive() {
    let (env, client) = setup();
    let p = Address::generate(&env);
    client.play(&p, &1);
    let id = client.address.clone();
    let key = DataKey::Stats(p.clone());
    let ttl1 = env.as_contract(&id, || env.storage().persistent().get_ttl(&key));
    assert!(ttl1 >= STATS_THRESHOLD);

    // Pasan 20 dias; el TTL baja pero keep_alive lo vuelve a subir.
    env.ledger().with_mut(|l| l.sequence_number += 20 * DAY_LEDGERS);
    let ttl2 = env.as_contract(&id, || env.storage().persistent().get_ttl(&key));
    assert!(ttl2 < ttl1);
    client.keep_alive(&p);
    let ttl3 = env.as_contract(&id, || env.storage().persistent().get_ttl(&key));
    assert!(ttl3 >= STATS_THRESHOLD);
}
