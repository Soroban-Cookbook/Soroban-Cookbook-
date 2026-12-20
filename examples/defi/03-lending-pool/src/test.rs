#![allow(deprecated)]
use super::*;
use soroban_sdk::{
    testutils::{Address as _, Ledger as _},
    token, Address, Env,
};

fn create_token(env: &Env) -> Address {
    env.register_stellar_asset_contract_v2(Address::generate(env))
        .address()
}

#[test]
fn test_initialize() {
    let env = Env::default();
    env.mock_all_auths();
    let contract_id = env.register(LendingPool, ());
    let client = LendingPoolClient::new(&env, &contract_id);
    let token = create_token(&env);
    client.initialize(&token, &5, &10, &80);
}

#[test]
#[should_panic(expected = "already initialized")]
fn test_initialize_twice() {
    let env = Env::default();
    env.mock_all_auths();
    let contract_id = env.register(LendingPool, ());
    let client = LendingPoolClient::new(&env, &contract_id);
    let token = create_token(&env);
    client.initialize(&token, &5, &10, &80);
    client.initialize(&token, &5, &10, &80);
}

#[test]
fn test_deposit() {
    let env = Env::default();
    env.mock_all_auths();
    let contract_id = env.register(LendingPool, ());
    let client = LendingPoolClient::new(&env, &contract_id);
    let token = create_token(&env);
    let user = Address::generate(&env);
    token::StellarAssetClient::new(&env, &token).mint(&user, &1000);
    client.initialize(&token, &5, &10, &80);
    client.deposit(&user, &1000);
    let position = client.get_user_position(&user);
    assert_eq!(position.deposit, 1000);
    let token_client = token::Client::new(&env, &token);
    assert_eq!(token_client.balance(&user), 0);
    assert_eq!(token_client.balance(&contract_id), 1000);
}

#[test]
#[should_panic(expected = "amount must be positive")]
fn test_deposit_zero() {
    let env = Env::default();
    env.mock_all_auths();
    let contract_id = env.register(LendingPool, ());
    let client = LendingPoolClient::new(&env, &contract_id);
    let token = create_token(&env);
    let user = Address::generate(&env);
    token::StellarAssetClient::new(&env, &token).mint(&user, &1000);
    client.initialize(&token, &5, &10, &80);
    client.deposit(&user, &0);
}

#[test]
#[should_panic(expected = "amount must be positive")]
fn test_deposit_negative() {
    let env = Env::default();
    env.mock_all_auths();
    let contract_id = env.register(LendingPool, ());
    let client = LendingPoolClient::new(&env, &contract_id);
    let token = create_token(&env);
    let user = Address::generate(&env);
    token::StellarAssetClient::new(&env, &token).mint(&user, &1000);
    client.initialize(&token, &5, &10, &80);
    client.deposit(&user, &-100);
}

#[test]
fn test_withdraw() {
    let env = Env::default();
    env.mock_all_auths();
    let contract_id = env.register(LendingPool, ());
    let client = LendingPoolClient::new(&env, &contract_id);
    let token = create_token(&env);
    let user = Address::generate(&env);
    token::StellarAssetClient::new(&env, &token).mint(&user, &1000);
    client.initialize(&token, &5, &10, &80);
    client.deposit(&user, &1000);
    client.withdraw(&user, &500);
    let position = client.get_user_position(&user);
    assert_eq!(position.deposit, 500);
    let token_client = token::Client::new(&env, &token);
    assert_eq!(token_client.balance(&user), 500);
    assert_eq!(token_client.balance(&contract_id), 500);
}

#[test]
#[should_panic(expected = "insufficient deposit")]
fn test_withdraw_too_much() {
    let env = Env::default();
    env.mock_all_auths();
    let contract_id = env.register(LendingPool, ());
    let client = LendingPoolClient::new(&env, &contract_id);
    let token = create_token(&env);
    let user = Address::generate(&env);
    token::StellarAssetClient::new(&env, &token).mint(&user, &1000);
    client.initialize(&token, &5, &10, &80);
    client.deposit(&user, &1000);
    client.withdraw(&user, &2000);
}

#[test]
fn test_borrow() {
    let env = Env::default();
    env.mock_all_auths();
    let contract_id = env.register(LendingPool, ());
    let client = LendingPoolClient::new(&env, &contract_id);
    let token = create_token(&env);
    let user = Address::generate(&env);
    token::StellarAssetClient::new(&env, &token).mint(&user, &1000);
    client.initialize(&token, &5, &10, &80);
    client.deposit(&user, &1000);
    client.borrow(&user, &500);
    let position = client.get_user_position(&user);
    assert_eq!(position.borrow, 500);
    let token_client = token::Client::new(&env, &token);
    assert_eq!(token_client.balance(&user), 500);
    assert_eq!(token_client.balance(&contract_id), 500);
}

#[test]
#[should_panic(expected = "exceeds borrow limit")]
fn test_borrow_too_much() {
    let env = Env::default();
    env.mock_all_auths();
    let contract_id = env.register(LendingPool, ());
    let client = LendingPoolClient::new(&env, &contract_id);
    let token = create_token(&env);
    let user = Address::generate(&env);
    token::StellarAssetClient::new(&env, &token).mint(&user, &1000);
    client.initialize(&token, &5, &10, &80);
    client.deposit(&user, &1000);
    client.borrow(&user, &950);
}

#[test]
fn test_repay() {
    let env = Env::default();
    env.mock_all_auths();
    let contract_id = env.register(LendingPool, ());
    let client = LendingPoolClient::new(&env, &contract_id);
    let token = create_token(&env);
    let user = Address::generate(&env);
    token::StellarAssetClient::new(&env, &token).mint(&user, &1000);
    client.initialize(&token, &5, &10, &80);
    client.deposit(&user, &1000);
    client.borrow(&user, &500);
    client.repay(&user, &300);
    let position = client.get_user_position(&user);
    assert_eq!(position.borrow, 200);
    let token_client = token::Client::new(&env, &token);
    assert_eq!(token_client.balance(&user), 200);
    assert_eq!(token_client.balance(&contract_id), 800);
}

#[test]
fn test_repay_full() {
    let env = Env::default();
    env.mock_all_auths();
    let contract_id = env.register(LendingPool, ());
    let client = LendingPoolClient::new(&env, &contract_id);
    let token = create_token(&env);
    let user = Address::generate(&env);
    token::StellarAssetClient::new(&env, &token).mint(&user, &1000);
    client.initialize(&token, &5, &10, &80);
    client.deposit(&user, &1000);
    client.borrow(&user, &500);
    client.repay(&user, &600);
    let position = client.get_user_position(&user);
    assert_eq!(position.borrow, 0);
    // Only the outstanding 500 is pulled back, not the full 600 requested.
    let token_client = token::Client::new(&env, &token);
    assert_eq!(token_client.balance(&user), 0);
    assert_eq!(token_client.balance(&contract_id), 1000);
}

#[test]
fn test_utilization_tracking() {
    let env = Env::default();
    env.mock_all_auths();
    let contract_id = env.register(LendingPool, ());
    let client = LendingPoolClient::new(&env, &contract_id);
    let token = create_token(&env);
    let user = Address::generate(&env);
    token::StellarAssetClient::new(&env, &token).mint(&user, &1000);
    client.initialize(&token, &5, &10, &80);
    client.deposit(&user, &1000);
    client.borrow(&user, &500);
    let utilization = client.get_utilization();
    assert_eq!(utilization, 50);
}

#[test]
fn test_interest_rate_model_below_kink() {
    let env = Env::default();
    env.mock_all_auths();
    let contract_id = env.register(LendingPool, ());
    let client = LendingPoolClient::new(&env, &contract_id);
    let token = create_token(&env);
    let user = Address::generate(&env);
    token::StellarAssetClient::new(&env, &token).mint(&user, &1000);
    client.initialize(&token, &5, &10, &80);
    client.deposit(&user, &1000);
    client.borrow(&user, &400);
    let rate = client.get_borrow_rate();
    assert_eq!(rate, 10);
}

#[test]
fn test_interest_rate_model_above_kink() {
    let env = Env::default();
    env.mock_all_auths();
    let contract_id = env.register(LendingPool, ());
    let client = LendingPoolClient::new(&env, &contract_id);
    let token = create_token(&env);
    let user = Address::generate(&env);
    token::StellarAssetClient::new(&env, &token).mint(&user, &1000);
    // Kink at 75%: max per-user borrow is 80%, so 80% pool utilization is above kink.
    client.initialize(&token, &5, &10, &75);
    client.deposit(&user, &1000);
    client.borrow(&user, &800);
    let rate = client.get_borrow_rate();
    // excess_utilization = 5; rate = 5 + 10 + (5 * 200 / 25) = 55
    assert_eq!(rate, 55);
}

#[test]
fn test_multiple_users_positions_are_independent() {
    let env = Env::default();
    env.mock_all_auths();
    let contract_id = env.register(LendingPool, ());
    let client = LendingPoolClient::new(&env, &contract_id);
    let token = create_token(&env);
    let user1 = Address::generate(&env);
    let user2 = Address::generate(&env);
    token::StellarAssetClient::new(&env, &token).mint(&user1, &1000);
    token::StellarAssetClient::new(&env, &token).mint(&user2, &500);
    client.initialize(&token, &5, &10, &80);

    // Each user gets their own persistent position entry.
    client.deposit(&user1, &1000);
    client.deposit(&user2, &500);
    client.borrow(&user1, &400);

    let position1 = client.get_user_position(&user1);
    let position2 = client.get_user_position(&user2);
    assert_eq!(position1.deposit, 1000);
    assert_eq!(position1.borrow, 400);
    assert_eq!(position2.deposit, 500);
    assert_eq!(position2.borrow, 0);

    // Repaying user1 must not touch user2's position.
    client.repay(&user1, &400);
    assert_eq!(client.get_user_position(&user1).borrow, 0);
    assert_eq!(client.get_user_position(&user2).deposit, 500);
    assert_eq!(client.get_user_position(&user2).borrow, 0);
}

#[test]
fn test_borrow_limit_boundary_accepted() {
    let env = Env::default();
    env.mock_all_auths();
    let contract_id = env.register(LendingPool, ());
    let client = LendingPoolClient::new(&env, &contract_id);
    let token = create_token(&env);
    let user = Address::generate(&env);
    token::StellarAssetClient::new(&env, &token).mint(&user, &1000);
    client.initialize(&token, &5, &10, &80);
    client.deposit(&user, &100);

    // Exactly 80% of the deposit is still allowed.
    client.borrow(&user, &80);
    assert_eq!(client.get_user_position(&user).borrow, 80);
}

#[test]
#[should_panic(expected = "exceeds borrow limit")]
fn test_borrow_limit_boundary_rejected() {
    let env = Env::default();
    env.mock_all_auths();
    let contract_id = env.register(LendingPool, ());
    let client = LendingPoolClient::new(&env, &contract_id);
    let token = create_token(&env);
    let user = Address::generate(&env);
    token::StellarAssetClient::new(&env, &token).mint(&user, &1000);
    client.initialize(&token, &5, &10, &80);
    client.deposit(&user, &100);

    // 80% of 100 is 80; one more unit exceeds the limit.
    client.borrow(&user, &81);
}

#[test]
#[should_panic(expected = "overflow")]
fn test_borrow_limit_multiplication_overflow() {
    let env = Env::default();
    env.mock_all_auths();
    let contract_id = env.register(LendingPool, ());
    let client = LendingPoolClient::new(&env, &contract_id);
    let token = create_token(&env);
    let user = Address::generate(&env);
    token::StellarAssetClient::new(&env, &token).mint(&user, &(i128::MAX / 2));
    client.initialize(&token, &5, &10, &80);
    client.deposit(&user, &(i128::MAX / 2));

    // deposit * 80 would overflow i128 — must fail with a controlled error.
    client.borrow(&user, &1);
}

#[test]
#[should_panic(expected = "overflow")]
fn test_withdraw_limit_multiplication_overflow() {
    let env = Env::default();
    env.mock_all_auths();
    let contract_id = env.register(LendingPool, ());
    let client = LendingPoolClient::new(&env, &contract_id);
    let token = create_token(&env);
    let user = Address::generate(&env);
    token::StellarAssetClient::new(&env, &token).mint(&user, &(i128::MAX / 2));
    client.initialize(&token, &5, &10, &80);
    client.deposit(&user, &(i128::MAX / 2));

    // Re-checking the 80% limit after withdrawal must also be checked.
    client.withdraw(&user, &1);
}

#[test]
fn test_position_survives_ledger_advance_via_ttl_extension() {
    let env = Env::default();
    env.mock_all_auths();
    // Short entry TTLs so an entry would expire quickly without extension.
    env.ledger().with_mut(|li| {
        li.sequence_number = 10;
        li.min_persistent_entry_ttl = 10;
        li.max_entry_ttl = 6_312_000;
    });
    let contract_id = env.register(LendingPool, ());
    let client = LendingPoolClient::new(&env, &contract_id);
    let token = create_token(&env);
    let user = Address::generate(&env);
    token::StellarAssetClient::new(&env, &token).mint(&user, &1000);
    client.initialize(&token, &5, &10, &80);
    client.deposit(&user, &1000);

    // Advance far past the original 10-ledger TTL. The position and the
    // instance configuration must survive because every access extended them.
    env.ledger().with_mut(|li| li.sequence_number += 5_000);

    let position = client.get_user_position(&user);
    assert_eq!(position.deposit, 1000);
    assert_eq!(client.get_utilization(), 0);
}
