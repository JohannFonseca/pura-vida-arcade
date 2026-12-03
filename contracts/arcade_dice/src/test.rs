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
