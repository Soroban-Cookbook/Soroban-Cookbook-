#![allow(deprecated)]
use super::*;
use soroban_sdk::{testutils::Address as _, token, Address, Env};

const LIQUIDITY: i128 = 1_000_000;
const USER_FUNDS: i128 = 10_000;

/// Creates the collateral and loan tokens and seeds the contract with loan liquidity.
fn setup_tokens(env: &Env, contract_id: &Address) -> (Address, Address) {
    let collateral = env
        .register_stellar_asset_contract_v2(Address::generate(env))
        .address();
    let loan = env
        .register_stellar_asset_contract_v2(Address::generate(env))
        .address();
    token::StellarAssetClient::new(env, &loan).mint(contract_id, &LIQUIDITY);
    (collateral, loan)
}

fn mint(env: &Env, token: &Address, to: &Address, amount: i128) {
    token::StellarAssetClient::new(env, token).mint(to, &amount);
}

fn balance(env: &Env, token: &Address, of: &Address) -> i128 {
    token::Client::new(env, token).balance(of)
}

#[test]
fn test_initialize() {
    let env = Env::default();
    env.mock_all_auths();
    let contract_id = env.register(LendingContract, ());
    let client = LendingContractClient::new(&env, &contract_id);
    let (collateral_token, loan_token) = setup_tokens(&env, &contract_id);

    let admin = Address::generate(&env);
    client.initialize(&admin, &collateral_token, &loan_token, &80, &85, &10, &50);
}

#[test]
#[should_panic(expected = "already initialized")]
fn test_initialize_twice() {
    let env = Env::default();
    env.mock_all_auths();
    let contract_id = env.register(LendingContract, ());
    let client = LendingContractClient::new(&env, &contract_id);
    let (collateral_token, loan_token) = setup_tokens(&env, &contract_id);

    let admin = Address::generate(&env);
    client.initialize(&admin, &collateral_token, &loan_token, &80, &85, &10, &50);
    client.initialize(&admin, &collateral_token, &loan_token, &80, &85, &10, &50);
}

#[test]
fn test_deposit_collateral() {
    let env = Env::default();
    env.mock_all_auths();
    let contract_id = env.register(LendingContract, ());
    let client = LendingContractClient::new(&env, &contract_id);
    let (collateral_token, loan_token) = setup_tokens(&env, &contract_id);
    let user = Address::generate(&env);
    mint(&env, &collateral_token, &user, USER_FUNDS);

    let admin = Address::generate(&env);
    client.initialize(&admin, &collateral_token, &loan_token, &80, &85, &10, &50);
    client.deposit_collateral(&user, &1000);

    let position = client.get_position(&user);
    assert_eq!(position.collateral, 1000);
    assert_eq!(position.debt, 0);
    assert_eq!(balance(&env, &collateral_token, &user), USER_FUNDS - 1000);
    assert_eq!(balance(&env, &collateral_token, &contract_id), 1000);
}

#[test]
#[should_panic(expected = "amount must be positive")]
fn test_deposit_zero() {
    let env = Env::default();
    env.mock_all_auths();
    let contract_id = env.register(LendingContract, ());
    let client = LendingContractClient::new(&env, &contract_id);
    let (collateral_token, loan_token) = setup_tokens(&env, &contract_id);
    let user = Address::generate(&env);
    mint(&env, &collateral_token, &user, USER_FUNDS);

    let admin = Address::generate(&env);
    client.initialize(&admin, &collateral_token, &loan_token, &80, &85, &10, &50);
    client.deposit_collateral(&user, &0);
}

#[test]
#[should_panic(expected = "amount must be positive")]
fn test_deposit_negative() {
    let env = Env::default();
    env.mock_all_auths();
    let contract_id = env.register(LendingContract, ());
    let client = LendingContractClient::new(&env, &contract_id);
    let (collateral_token, loan_token) = setup_tokens(&env, &contract_id);
    let user = Address::generate(&env);
    mint(&env, &collateral_token, &user, USER_FUNDS);

    let admin = Address::generate(&env);
    client.initialize(&admin, &collateral_token, &loan_token, &80, &85, &10, &50);
    client.deposit_collateral(&user, &-100);
}

#[test]
fn test_withdraw_collateral() {
    let env = Env::default();
    env.mock_all_auths();
    let contract_id = env.register(LendingContract, ());
    let client = LendingContractClient::new(&env, &contract_id);
    let (collateral_token, loan_token) = setup_tokens(&env, &contract_id);
    let user = Address::generate(&env);
    mint(&env, &collateral_token, &user, USER_FUNDS);

    let admin = Address::generate(&env);
    client.initialize(&admin, &collateral_token, &loan_token, &80, &85, &10, &50);
    client.deposit_collateral(&user, &1000);
    client.withdraw_collateral(&user, &500);

    let position = client.get_position(&user);
    assert_eq!(position.collateral, 500);
    assert_eq!(balance(&env, &collateral_token, &user), USER_FUNDS - 500);
    assert_eq!(balance(&env, &collateral_token, &contract_id), 500);
}

#[test]
#[should_panic(expected = "insufficient collateral")]
fn test_withdraw_too_much() {
    let env = Env::default();
    env.mock_all_auths();
    let contract_id = env.register(LendingContract, ());
    let client = LendingContractClient::new(&env, &contract_id);
    let (collateral_token, loan_token) = setup_tokens(&env, &contract_id);
    let user = Address::generate(&env);
    mint(&env, &collateral_token, &user, USER_FUNDS);

    let admin = Address::generate(&env);
    client.initialize(&admin, &collateral_token, &loan_token, &80, &85, &10, &50);
    client.deposit_collateral(&user, &1000);
    client.withdraw_collateral(&user, &2000);
}

#[test]
fn test_borrow() {
    let env = Env::default();
    env.mock_all_auths();
    let contract_id = env.register(LendingContract, ());
    let client = LendingContractClient::new(&env, &contract_id);
    let (collateral_token, loan_token) = setup_tokens(&env, &contract_id);
    let user = Address::generate(&env);
    mint(&env, &collateral_token, &user, USER_FUNDS);

    let admin = Address::generate(&env);
    client.initialize(&admin, &collateral_token, &loan_token, &80, &85, &10, &50);
    client.deposit_collateral(&user, &1000);
    client.borrow(&user, &500);

    let position = client.get_position(&user);
    assert_eq!(position.debt, 500);
    assert_eq!(balance(&env, &loan_token, &user), 500);
    assert_eq!(balance(&env, &loan_token, &contract_id), LIQUIDITY - 500);
}

#[test]
#[should_panic(expected = "exceeds maximum borrow amount")]
fn test_borrow_too_much() {
    let env = Env::default();
    env.mock_all_auths();
    let contract_id = env.register(LendingContract, ());
    let client = LendingContractClient::new(&env, &contract_id);
    let (collateral_token, loan_token) = setup_tokens(&env, &contract_id);
    let user = Address::generate(&env);
    mint(&env, &collateral_token, &user, USER_FUNDS);

    let admin = Address::generate(&env);
    client.initialize(&admin, &collateral_token, &loan_token, &80, &85, &10, &50);
    client.deposit_collateral(&user, &1000);
    client.borrow(&user, &900);
}

#[test]
fn test_repay() {
    let env = Env::default();
    env.mock_all_auths();
    let contract_id = env.register(LendingContract, ());
    let client = LendingContractClient::new(&env, &contract_id);
    let (collateral_token, loan_token) = setup_tokens(&env, &contract_id);
    let user = Address::generate(&env);
    mint(&env, &collateral_token, &user, USER_FUNDS);

    let admin = Address::generate(&env);
    client.initialize(&admin, &collateral_token, &loan_token, &80, &85, &10, &50);
    client.deposit_collateral(&user, &1000);
    client.borrow(&user, &500);
    client.repay(&user, &300);

    let position = client.get_position(&user);
    assert_eq!(position.debt, 200);
    assert_eq!(balance(&env, &loan_token, &user), 200);
    assert_eq!(balance(&env, &loan_token, &contract_id), LIQUIDITY - 200);
}

#[test]
fn test_repay_full() {
    let env = Env::default();
    env.mock_all_auths();
    let contract_id = env.register(LendingContract, ());
    let client = LendingContractClient::new(&env, &contract_id);
    let (collateral_token, loan_token) = setup_tokens(&env, &contract_id);
    let user = Address::generate(&env);
    mint(&env, &collateral_token, &user, USER_FUNDS);

    let admin = Address::generate(&env);
    client.initialize(&admin, &collateral_token, &loan_token, &80, &85, &10, &50);
    client.deposit_collateral(&user, &1000);
    client.borrow(&user, &500);
    client.repay(&user, &600);

    let position = client.get_position(&user);
    assert_eq!(position.debt, 0);
    // Only the outstanding 500 is pulled back, not the full 600 requested.
    assert_eq!(balance(&env, &loan_token, &user), 0);
    assert_eq!(balance(&env, &loan_token, &contract_id), LIQUIDITY);
}

#[test]
fn test_partial_liquidation() {
    let env = Env::default();
    env.mock_all_auths();
    let contract_id = env.register(LendingContract, ());
    let client = LendingContractClient::new(&env, &contract_id);
    let (collateral_token, loan_token) = setup_tokens(&env, &contract_id);
    let borrower = Address::generate(&env);
    mint(&env, &collateral_token, &borrower, USER_FUNDS);
    let liquidator = Address::generate(&env);
    mint(&env, &loan_token, &liquidator, USER_FUNDS);

    let admin = Address::generate(&env);
    client.initialize(&admin, &collateral_token, &loan_token, &80, &75, &10, &50);
    client.deposit_collateral(&borrower, &1000);
    client.borrow(&borrower, &800);

    client.liquidate(&liquidator, &borrower, &400);

    let borrower_position = client.get_position(&borrower);
    assert_eq!(borrower_position.debt, 400);
    assert_eq!(borrower_position.collateral, 1000 - 440);

    let liquidator_position = client.get_position(&liquidator);
    assert_eq!(liquidator_position.collateral, 440);

    // Liquidator paid 400 loan tokens; collateral stays in the contract.
    assert_eq!(balance(&env, &loan_token, &liquidator), USER_FUNDS - 400);
    assert_eq!(
        balance(&env, &loan_token, &contract_id),
        LIQUIDITY - 800 + 400
    );
    assert_eq!(balance(&env, &collateral_token, &contract_id), 1000);
}

#[test]
fn test_liquidation_incentive() {
    let env = Env::default();
    env.mock_all_auths();
    let contract_id = env.register(LendingContract, ());
    let client = LendingContractClient::new(&env, &contract_id);
    let (collateral_token, loan_token) = setup_tokens(&env, &contract_id);
    let borrower = Address::generate(&env);
    mint(&env, &collateral_token, &borrower, USER_FUNDS);
    let liquidator = Address::generate(&env);
    mint(&env, &loan_token, &liquidator, USER_FUNDS);

    let admin = Address::generate(&env);
    client.initialize(&admin, &collateral_token, &loan_token, &80, &75, &10, &50);
    client.deposit_collateral(&borrower, &1000);
    client.borrow(&borrower, &800);

    client.liquidate(&liquidator, &borrower, &100);

    let liquidator_position = client.get_position(&liquidator);
    assert_eq!(liquidator_position.collateral, 110);
}

#[test]
#[should_panic(expected = "position is healthy")]
fn test_liquidate_healthy() {
    let env = Env::default();
    env.mock_all_auths();
    let contract_id = env.register(LendingContract, ());
    let client = LendingContractClient::new(&env, &contract_id);
    let (collateral_token, loan_token) = setup_tokens(&env, &contract_id);
    let borrower = Address::generate(&env);
    mint(&env, &collateral_token, &borrower, USER_FUNDS);
    let liquidator = Address::generate(&env);
    mint(&env, &loan_token, &liquidator, USER_FUNDS);

    let admin = Address::generate(&env);
    client.initialize(&admin, &collateral_token, &loan_token, &80, &85, &10, &50);
    client.deposit_collateral(&borrower, &2000);
    client.borrow(&borrower, &800);

    client.liquidate(&liquidator, &borrower, &400);
}

#[test]
fn test_health_factor_max() {
    let env = Env::default();
    env.mock_all_auths();
    let contract_id = env.register(LendingContract, ());
    let client = LendingContractClient::new(&env, &contract_id);
    let (collateral_token, loan_token) = setup_tokens(&env, &contract_id);
    let user = Address::generate(&env);
    mint(&env, &collateral_token, &user, USER_FUNDS);

    let admin = Address::generate(&env);
    client.initialize(&admin, &collateral_token, &loan_token, &80, &85, &10, &50);
    let health_factor = client.get_health_factor(&user);
    assert_eq!(health_factor, i128::MAX);
}

#[test]
fn test_health_factor_calculation() {
    let env = Env::default();
    env.mock_all_auths();
    let contract_id = env.register(LendingContract, ());
    let client = LendingContractClient::new(&env, &contract_id);
    let (collateral_token, loan_token) = setup_tokens(&env, &contract_id);
    let user = Address::generate(&env);
    mint(&env, &collateral_token, &user, USER_FUNDS);

    let admin = Address::generate(&env);
    client.initialize(&admin, &collateral_token, &loan_token, &80, &85, &10, &50);
    client.deposit_collateral(&user, &1000);
    client.borrow(&user, &500);

    let health_factor = client.get_health_factor(&user);
    assert_eq!(health_factor, (1000 * 85) / (500 * 100));
}

#[test]
fn test_multiple_users() {
    let env = Env::default();
    env.mock_all_auths();
    let contract_id = env.register(LendingContract, ());
    let client = LendingContractClient::new(&env, &contract_id);
    let (collateral_token, loan_token) = setup_tokens(&env, &contract_id);
    let user1 = Address::generate(&env);
    mint(&env, &collateral_token, &user1, USER_FUNDS);
    let user2 = Address::generate(&env);
    mint(&env, &collateral_token, &user2, USER_FUNDS);

    let admin = Address::generate(&env);
    client.initialize(&admin, &collateral_token, &loan_token, &80, &85, &10, &50);
    client.deposit_collateral(&user1, &1000);
    client.deposit_collateral(&user2, &2000);

    let position1 = client.get_position(&user1);
    let position2 = client.get_position(&user2);

    assert_eq!(position1.collateral, 1000);
    assert_eq!(position2.collateral, 2000);
}

#[test]
fn test_withdraw_after_repay() {
    let env = Env::default();
    env.mock_all_auths();
    let contract_id = env.register(LendingContract, ());
    let client = LendingContractClient::new(&env, &contract_id);
    let (collateral_token, loan_token) = setup_tokens(&env, &contract_id);
    let user = Address::generate(&env);
    mint(&env, &collateral_token, &user, USER_FUNDS);

    let admin = Address::generate(&env);
    client.initialize(&admin, &collateral_token, &loan_token, &80, &85, &10, &50);
    client.deposit_collateral(&user, &1000);
    client.borrow(&user, &500);
    client.repay(&user, &500);
    client.withdraw_collateral(&user, &1000);

    let position = client.get_position(&user);
    assert_eq!(position.collateral, 0);
    assert_eq!(position.debt, 0);
}

#[test]
fn test_emergency_pause() {
    let env = Env::default();
    env.mock_all_auths();
    let contract_id = env.register(LendingContract, ());
    let client = LendingContractClient::new(&env, &contract_id);
    let (collateral_token, loan_token) = setup_tokens(&env, &contract_id);
    let admin = Address::generate(&env);
    let user = Address::generate(&env);
    mint(&env, &collateral_token, &user, USER_FUNDS);

    client.initialize(&admin, &collateral_token, &loan_token, &80, &85, &10, &50);
    client.set_emergency_pause(&admin, &true);

    let _ = client.try_deposit_collateral(&user, &1000).unwrap_err();
}

#[test]
fn test_emergency_liquidate() {
    let env = Env::default();
    env.mock_all_auths();
    let contract_id = env.register(LendingContract, ());
    let client = LendingContractClient::new(&env, &contract_id);
    let (collateral_token, loan_token) = setup_tokens(&env, &contract_id);
    let admin = Address::generate(&env);
    let borrower = Address::generate(&env);
    mint(&env, &collateral_token, &borrower, USER_FUNDS);

    client.initialize(&admin, &collateral_token, &loan_token, &80, &85, &10, &50);
    client.deposit_collateral(&borrower, &1000);
    client.borrow(&borrower, &800);
    client.set_emergency_pause(&admin, &true);
    client.emergency_liquidate(&admin, &borrower);

    let position = client.get_position(&borrower);
    assert_eq!(position.collateral, 0);
    assert_eq!(position.debt, 0);
}

#[test]
#[should_panic(expected = "not in emergency mode")]
fn test_emergency_liquidate_not_paused() {
    let env = Env::default();
    env.mock_all_auths();
    let contract_id = env.register(LendingContract, ());
    let client = LendingContractClient::new(&env, &contract_id);
    let (collateral_token, loan_token) = setup_tokens(&env, &contract_id);
    let admin = Address::generate(&env);
    let borrower = Address::generate(&env);
    mint(&env, &collateral_token, &borrower, USER_FUNDS);

    client.initialize(&admin, &collateral_token, &loan_token, &80, &85, &10, &50);
    client.deposit_collateral(&borrower, &1000);
    client.borrow(&borrower, &800);
    client.emergency_liquidate(&admin, &borrower);
}

#[test]
#[should_panic(expected = "not admin")]
fn test_non_admin_cannot_pause() {
    let env = Env::default();
    env.mock_all_auths();
    let contract_id = env.register(LendingContract, ());
    let client = LendingContractClient::new(&env, &contract_id);
    let (collateral_token, loan_token) = setup_tokens(&env, &contract_id);
    let admin = Address::generate(&env);
    let attacker = Address::generate(&env);

    client.initialize(&admin, &collateral_token, &loan_token, &80, &85, &10, &50);
    client.set_emergency_pause(&attacker, &true);
}

#[test]
fn test_per_token_ltv_configuration() {
    let env = Env::default();
    env.mock_all_auths();
    let contract_id = env.register(LendingContract, ());
    let client = LendingContractClient::new(&env, &contract_id);
    let (collateral_token, loan_token) = setup_tokens(&env, &contract_id);
    let user = Address::generate(&env);
    mint(&env, &collateral_token, &user, USER_FUNDS);

    let admin = Address::generate(&env);
    client.initialize(&admin, &collateral_token, &loan_token, &80, &85, &10, &50);

    // Stablecoin-like collateral: 90% LTV, above the 80% default.
    client.set_collateral_config(
        &admin,
        &collateral_token,
        &CollateralConfig {
            ltv_bps: 9_000,
            liquidation_threshold_bps: 9_500,
        },
    );
    client.deposit_collateral(&user, &1000);
    client.borrow(&user, &850);
    assert_eq!(client.get_position(&user).debt, 850);
    assert_eq!(
        client.get_collateral_config(&collateral_token),
        CollateralConfig {
            ltv_bps: 9_000,
            liquidation_threshold_bps: 9_500,
        }
    );

    // Long-tail collateral: 50% LTV caps fresh borrowing tightly.
    client.set_collateral_config(
        &admin,
        &collateral_token,
        &CollateralConfig {
            ltv_bps: 5_000,
            liquidation_threshold_bps: 6_000,
        },
    );
    let user2 = Address::generate(&env);
    mint(&env, &collateral_token, &user2, USER_FUNDS);
    client.deposit_collateral(&user2, &1000);
    assert!(client.try_borrow(&user2, &600).is_err());
    client.borrow(&user2, &500);
    assert_eq!(client.get_position(&user2).debt, 500);
}

// ---------------------------------------------------------------------------
// Initialization ratio validation (issue #1371)
// ---------------------------------------------------------------------------

#[test]
#[should_panic(expected = "invalid ltv_ratio")]
fn test_initialize_rejects_negative_ltv() {
    let env = Env::default();
    env.mock_all_auths();
    let contract_id = env.register(LendingContract, ());
    let client = LendingContractClient::new(&env, &contract_id);
    let (collateral_token, loan_token) = setup_tokens(&env, &contract_id);
    let admin = Address::generate(&env);
    client.initialize(&admin, &collateral_token, &loan_token, &(-1), &85, &10, &50);
}

#[test]
#[should_panic(expected = "invalid ltv_ratio")]
fn test_initialize_rejects_ltv_above_100() {
    let env = Env::default();
    env.mock_all_auths();
    let contract_id = env.register(LendingContract, ());
    let client = LendingContractClient::new(&env, &contract_id);
    let (collateral_token, loan_token) = setup_tokens(&env, &contract_id);
    let admin = Address::generate(&env);
    client.initialize(&admin, &collateral_token, &loan_token, &101, &110, &10, &50);
}

#[test]
#[should_panic(expected = "invalid liquidation_threshold")]
fn test_initialize_rejects_zero_liquidation_threshold() {
    let env = Env::default();
    env.mock_all_auths();
    let contract_id = env.register(LendingContract, ());
    let client = LendingContractClient::new(&env, &contract_id);
    let (collateral_token, loan_token) = setup_tokens(&env, &contract_id);
    let admin = Address::generate(&env);
    client.initialize(&admin, &collateral_token, &loan_token, &80, &0, &10, &50);
}

#[test]
#[should_panic(expected = "invalid liquidation_threshold")]
fn test_initialize_rejects_threshold_above_100() {
    let env = Env::default();
    env.mock_all_auths();
    let contract_id = env.register(LendingContract, ());
    let client = LendingContractClient::new(&env, &contract_id);
    let (collateral_token, loan_token) = setup_tokens(&env, &contract_id);
    let admin = Address::generate(&env);
    client.initialize(&admin, &collateral_token, &loan_token, &80, &101, &10, &50);
}

#[test]
#[should_panic(expected = "invalid liquidation_incentive")]
fn test_initialize_rejects_negative_incentive() {
    let env = Env::default();
    env.mock_all_auths();
    let contract_id = env.register(LendingContract, ());
    let client = LendingContractClient::new(&env, &contract_id);
    let (collateral_token, loan_token) = setup_tokens(&env, &contract_id);
    let admin = Address::generate(&env);
    client.initialize(
        &admin,
        &collateral_token,
        &loan_token,
        &80,
        &85,
        &(-10),
        &50,
    );
}

#[test]
#[should_panic(expected = "invalid liquidation_incentive")]
fn test_initialize_rejects_incentive_above_100() {
    let env = Env::default();
    env.mock_all_auths();
    let contract_id = env.register(LendingContract, ());
    let client = LendingContractClient::new(&env, &contract_id);
    let (collateral_token, loan_token) = setup_tokens(&env, &contract_id);
    let admin = Address::generate(&env);
    client.initialize(&admin, &collateral_token, &loan_token, &80, &85, &101, &50);
}

#[test]
#[should_panic(expected = "invalid partial_liquidation_ratio")]
fn test_initialize_rejects_zero_partial_ratio() {
    let env = Env::default();
    env.mock_all_auths();
    let contract_id = env.register(LendingContract, ());
    let client = LendingContractClient::new(&env, &contract_id);
    let (collateral_token, loan_token) = setup_tokens(&env, &contract_id);
    let admin = Address::generate(&env);
    client.initialize(&admin, &collateral_token, &loan_token, &80, &85, &10, &0);
}

#[test]
#[should_panic(expected = "invalid partial_liquidation_ratio")]
fn test_initialize_rejects_partial_ratio_above_100() {
    let env = Env::default();
    env.mock_all_auths();
    let contract_id = env.register(LendingContract, ());
    let client = LendingContractClient::new(&env, &contract_id);
    let (collateral_token, loan_token) = setup_tokens(&env, &contract_id);
    let admin = Address::generate(&env);
    client.initialize(&admin, &collateral_token, &loan_token, &80, &85, &10, &101);
}

#[test]
fn test_initialize_accepts_valid_boundary_ratios() {
    let env = Env::default();
    env.mock_all_auths();
    let contract_id = env.register(LendingContract, ());
    let client = LendingContractClient::new(&env, &contract_id);
    let (collateral_token, loan_token) = setup_tokens(&env, &contract_id);
    let admin = Address::generate(&env);

    // Upper bounds: every ratio at its maximum allowed value.
    client.initialize(
        &admin,
        &collateral_token,
        &loan_token,
        &100,
        &100,
        &100,
        &100,
    );
    assert_eq!(
        client.get_collateral_config(&collateral_token),
        CollateralConfig {
            ltv_bps: 10_000,
            liquidation_threshold_bps: 10_000,
        }
    );
}

#[test]
fn test_initialize_accepts_zero_ltv() {
    let env = Env::default();
    env.mock_all_auths();
    let contract_id = env.register(LendingContract, ());
    let client = LendingContractClient::new(&env, &contract_id);
    let (collateral_token, loan_token) = setup_tokens(&env, &contract_id);
    let admin = Address::generate(&env);

    // Zero LTV is a valid "no borrowing" configuration; zero incentive and
    // a minimal positive threshold/ratio are also accepted.
    client.initialize(&admin, &collateral_token, &loan_token, &0, &1, &0, &1);
    assert_eq!(
        client.get_collateral_config(&collateral_token),
        CollateralConfig {
            ltv_bps: 0,
            liquidation_threshold_bps: 100,
        }
    );
}

// ---------------------------------------------------------------------------
// Position storage and arithmetic safety (issues #1368, #1371)
// ---------------------------------------------------------------------------

#[test]
fn test_positions_are_isolated_across_users() {
    let env = Env::default();
    env.mock_all_auths();
    let contract_id = env.register(LendingContract, ());
    let client = LendingContractClient::new(&env, &contract_id);
    let (collateral_token, loan_token) = setup_tokens(&env, &contract_id);
    let user1 = Address::generate(&env);
    mint(&env, &collateral_token, &user1, USER_FUNDS);
    let user2 = Address::generate(&env);
    mint(&env, &collateral_token, &user2, USER_FUNDS);

    let admin = Address::generate(&env);
    client.initialize(&admin, &collateral_token, &loan_token, &80, &85, &10, &50);

    // Each user has an independent persistent position entry.
    client.deposit_collateral(&user1, &1000);
    client.borrow(&user1, &500);
    client.deposit_collateral(&user2, &2000);

    assert_eq!(client.get_position(&user1).collateral, 1000);
    assert_eq!(client.get_position(&user1).debt, 500);
    assert_eq!(client.get_position(&user2).collateral, 2000);
    assert_eq!(client.get_position(&user2).debt, 0);

    // Repaying user1 must leave user2 untouched.
    client.repay(&user1, &500);
    assert_eq!(client.get_position(&user1).debt, 0);
    assert_eq!(client.get_position(&user2).collateral, 2000);
}

#[test]
fn test_borrow_ltv_boundary() {
    let env = Env::default();
    env.mock_all_auths();
    let contract_id = env.register(LendingContract, ());
    let client = LendingContractClient::new(&env, &contract_id);
    let (collateral_token, loan_token) = setup_tokens(&env, &contract_id);
    let user = Address::generate(&env);
    mint(&env, &collateral_token, &user, USER_FUNDS);

    let admin = Address::generate(&env);
    client.initialize(&admin, &collateral_token, &loan_token, &80, &85, &10, &50);
    client.deposit_collateral(&user, &1000);

    // Exactly 80% LTV is allowed...
    client.borrow(&user, &800);
    assert_eq!(client.get_position(&user).debt, 800);
    // ...but one unit more is not.
    assert!(client.try_borrow(&user, &1).is_err());
}

#[test]
#[should_panic(expected = "overflow")]
fn test_borrow_ltv_multiplication_overflow() {
    let env = Env::default();
    env.mock_all_auths();
    let contract_id = env.register(LendingContract, ());
    let client = LendingContractClient::new(&env, &contract_id);
    let (collateral_token, loan_token) = setup_tokens(&env, &contract_id);
    let user = Address::generate(&env);
    mint(&env, &collateral_token, &user, i128::MAX / 2);

    let admin = Address::generate(&env);
    client.initialize(&admin, &collateral_token, &loan_token, &80, &85, &10, &50);
    client.deposit_collateral(&user, &(i128::MAX / 2));

    // collateral * ltv_bps would overflow i128 — controlled error required.
    client.borrow(&user, &1);
}

#[test]
#[should_panic(expected = "overflow")]
fn test_health_factor_multiplication_overflow() {
    let env = Env::default();
    env.mock_all_auths();
    let contract_id = env.register(LendingContract, ());
    let client = LendingContractClient::new(&env, &contract_id);
    let (collateral_token, loan_token) = setup_tokens(&env, &contract_id);
    let user = Address::generate(&env);
    mint(&env, &collateral_token, &user, USER_FUNDS);

    let admin = Address::generate(&env);
    client.initialize(&admin, &collateral_token, &loan_token, &80, &85, &10, &50);
    client.deposit_collateral(&user, &1000);
    client.borrow(&user, &500);

    // Grow the collateral until `collateral * liquidation_threshold_bps`
    // overflows in the health-factor calculation.
    mint(&env, &collateral_token, &user, i128::MAX / 2);
    client.deposit_collateral(&user, &(i128::MAX / 2));
    client.get_health_factor(&user);
}

#[test]
fn test_health_factor_boundary_values() {
    let env = Env::default();
    env.mock_all_auths();
    let contract_id = env.register(LendingContract, ());
    let client = LendingContractClient::new(&env, &contract_id);
    let (collateral_token, loan_token) = setup_tokens(&env, &contract_id);
    let user = Address::generate(&env);
    mint(&env, &collateral_token, &user, USER_FUNDS);

    let admin = Address::generate(&env);
    client.initialize(&admin, &collateral_token, &loan_token, &80, &85, &10, &50);

    // No debt: the health factor is defined as MAX.
    assert_eq!(client.get_health_factor(&user), i128::MAX);

    client.deposit_collateral(&user, &1000);
    client.borrow(&user, &500);
    // 1000 collateral * 8500 bps / (500 debt * 10_000) = 1 (integer division).
    assert_eq!(client.get_health_factor(&user), 1);
}
