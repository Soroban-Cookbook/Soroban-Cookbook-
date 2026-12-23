#![allow(deprecated)]
extern crate std;

use super::*;
use soroban_sdk::{testutils::Address as _, token, Address, Env};

// ─────────────────────────────────────────────────────────────────────────────
// Test helpers
// ─────────────────────────────────────────────────────────────────────────────

/// Test fixture bundling everything a test needs: the environment, the vault
/// client, and the SAC token mock (user-facing client plus admin client used
/// for minting).
struct Fixture {
    env: Env,
    admin: Address,
    client: VaultContractClient<'static>,
    token: token::Client<'static>,
    token_admin: token::StellarAssetClient<'static>,
}

impl Fixture {
    /// Mint `amount` of the deposit token to `user`.
    fn mint(&self, user: &Address, amount: i128) {
        self.token_admin.mint(user, &amount);
    }
}

/// Spin up a fresh environment, register the Soroban test token mock
/// (`register_stellar_asset_contract`) and the vault contract, and initialise
/// the vault with the Conservative strategy and that token.
fn setup() -> Fixture {
    let env = Env::default();
    env.mock_all_auths();

    let admin = Address::generate(&env);

    let token_id = env.register_stellar_asset_contract(admin.clone());
    let token = token::Client::new(&env, &token_id);
    let token_admin = token::StellarAssetClient::new(&env, &token_id);

    let contract_id = env.register(VaultContract, ());
    let client = VaultContractClient::new(&env, &contract_id);
    client.initialize(&admin, &token_id, &StrategyType::Conservative);

    Fixture {
        env,
        admin,
        client,
        token,
        token_admin,
    }
}

// ─────────────────────────────────────────────────────────────────────────────
// Initialisation
// ─────────────────────────────────────────────────────────────────────────────

#[test]
fn test_initialize_sets_defaults() {
    let f = setup();

    assert_eq!(f.client.active_strategy(), StrategyType::Conservative);
    assert_eq!(f.client.total_deposits(), 0);
    assert!(!f.client.is_paused());
    assert_eq!(f.client.token_address(), f.token.address);
}

#[test]
#[should_panic(expected = "Already initialized")]
fn test_initialize_twice_panics() {
    let f = setup();
    // setup() already called initialize once; calling again must panic
    let admin2 = Address::generate(&f.env);
    let token_id = f.env.register_stellar_asset_contract(admin2.clone());
    f.client
        .initialize(&admin2, &token_id, &StrategyType::Balanced);
}

// ─────────────────────────────────────────────────────────────────────────────
// Strategy parameters (strategy interface)
// ─────────────────────────────────────────────────────────────────────────────

#[test]
fn test_conservative_strategy_params() {
    let f = setup();
    let params = strategy_params(&f.env, &StrategyType::Conservative);

    assert_eq!(params.max_allocation_bps, 10_000); // 100 %
    assert_eq!(params.expected_apy_bps, 300); // 3 %
    assert_eq!(params.risk_level, RiskLevel::Low);
}

#[test]
fn test_balanced_strategy_params() {
    let f = setup();
    let params = strategy_params(&f.env, &StrategyType::Balanced);

    assert_eq!(params.max_allocation_bps, 8_000); // 80 %
    assert_eq!(params.expected_apy_bps, 800); // 8 %
    assert_eq!(params.risk_level, RiskLevel::Medium);
}

#[test]
fn test_aggressive_strategy_params() {
    let f = setup();
    let params = strategy_params(&f.env, &StrategyType::Aggressive);

    assert_eq!(params.max_allocation_bps, 5_000); // 50 %
    assert_eq!(params.expected_apy_bps, 2_000); // 20 %
    assert_eq!(params.risk_level, RiskLevel::High);
}

#[test]
fn test_strategy_info_returns_active_params() {
    let f = setup();

    // Switch to Balanced and verify strategy_info reflects it
    f.client.switch_strategy(&f.admin, &StrategyType::Balanced);
    let info = f.client.strategy_info();
    assert_eq!(info.expected_apy_bps, 800);
    assert_eq!(info.risk_level, RiskLevel::Medium);
}

// ─────────────────────────────────────────────────────────────────────────────
// Deposits
// ─────────────────────────────────────────────────────────────────────────────

#[test]
fn test_deposit_updates_balances() {
    let f = setup();
    let user = Address::generate(&f.env);
    f.mint(&user, 1_000);

    f.client.deposit(&user, &1_000);

    assert_eq!(f.client.balance(&user), 1_000);
    assert_eq!(f.client.total_deposits(), 1_000);
}

#[test]
fn test_deposit_transfers_tokens_into_vault() {
    let f = setup();
    let user = Address::generate(&f.env);
    f.mint(&user, 1_000);

    f.client.deposit(&user, &400);

    // The user's token balance dropped and the vault now custodies the tokens.
    assert_eq!(f.token.balance(&user), 600);
    assert_eq!(f.token.balance(&f.client.address), 400);
}

#[test]
fn test_deposit_without_token_balance_panics() {
    let f = setup();
    let user = Address::generate(&f.env);
    // No tokens minted — the token transfer must fail the deposit.
    f.client.deposit(&user, &100);
}

#[test]
fn test_multiple_deposits_accumulate() {
    let f = setup();
    let user = Address::generate(&f.env);
    f.mint(&user, 1_000);

    f.client.deposit(&user, &500);
    f.client.deposit(&user, &300);

    assert_eq!(f.client.balance(&user), 800);
    assert_eq!(f.client.total_deposits(), 800);
    assert_eq!(f.token.balance(&user), 200);
    assert_eq!(f.token.balance(&f.client.address), 800);
}

#[test]
fn test_two_users_deposit_independently() {
    let f = setup();
    let alice = Address::generate(&f.env);
    let bob = Address::generate(&f.env);
    f.mint(&alice, 1_000);
    f.mint(&bob, 500);

    f.client.deposit(&alice, &1_000);
    f.client.deposit(&bob, &500);

    assert_eq!(f.client.balance(&alice), 1_000);
    assert_eq!(f.client.balance(&bob), 500);
    assert_eq!(f.client.total_deposits(), 1_500);
    assert_eq!(f.token.balance(&alice), 0);
    assert_eq!(f.token.balance(&bob), 0);
    assert_eq!(f.token.balance(&f.client.address), 1_500);
}

#[test]
#[should_panic(expected = "Amount must be positive")]
fn test_deposit_zero_panics() {
    let f = setup();
    let user = Address::generate(&f.env);
    f.client.deposit(&user, &0);
}

#[test]
#[should_panic(expected = "Amount must be positive")]
fn test_deposit_negative_panics() {
    let f = setup();
    let user = Address::generate(&f.env);
    f.client.deposit(&user, &-1);
}

// ─────────────────────────────────────────────────────────────────────────────
// Withdrawals
// ─────────────────────────────────────────────────────────────────────────────

#[test]
fn test_withdraw_reduces_balances() {
    let f = setup();
    let user = Address::generate(&f.env);
    f.mint(&user, 1_000);

    f.client.deposit(&user, &1_000);
    f.client.withdraw(&user, &400);

    assert_eq!(f.client.balance(&user), 600);
    assert_eq!(f.client.total_deposits(), 600);
}

#[test]
fn test_withdraw_transfers_tokens_back_to_user() {
    let f = setup();
    let user = Address::generate(&f.env);
    f.mint(&user, 1_000);

    f.client.deposit(&user, &1_000);
    f.client.withdraw(&user, &700);

    // Tokens leave the vault and return to the user.
    assert_eq!(f.token.balance(&user), 700);
    assert_eq!(f.token.balance(&f.client.address), 300);
}

#[test]
fn test_full_withdrawal() {
    let f = setup();
    let user = Address::generate(&f.env);
    f.mint(&user, 1_000);

    f.client.deposit(&user, &1_000);
    f.client.withdraw(&user, &1_000);

    assert_eq!(f.client.balance(&user), 0);
    assert_eq!(f.client.total_deposits(), 0);
    assert_eq!(f.token.balance(&user), 1_000);
    assert_eq!(f.token.balance(&f.client.address), 0);
}

#[test]
#[should_panic(expected = "Insufficient balance")]
fn test_withdraw_more_than_balance_panics() {
    let f = setup();
    let user = Address::generate(&f.env);
    f.mint(&user, 1_000);

    f.client.deposit(&user, &500);
    f.client.withdraw(&user, &501);
}

#[test]
#[should_panic(expected = "Amount must be positive")]
fn test_withdraw_zero_panics() {
    let f = setup();
    let user = Address::generate(&f.env);
    f.client.withdraw(&user, &0);
}

#[test]
#[should_panic(expected = "Insufficient vault token balance")]
fn test_withdraw_panics_when_vault_token_balance_short() {
    let f = setup();
    let user = Address::generate(&f.env);
    f.mint(&user, 1_000);

    f.client.deposit(&user, &1_000);

    // Drain the vault's real token balance behind the ledger's back, e.g. via
    // a rogue admin mint path or a lost strategy.  The user still has a claim
    // (balance 1_000), but the vault cannot honour it with tokens it does not
    // hold, so the withdrawal must panic instead of silently updating storage.
    f.token_admin.burn(&f.client.address, &1_000);
    f.client.withdraw(&user, &1_000);
}

// ─────────────────────────────────────────────────────────────────────────────
// Strategy switching
// ─────────────────────────────────────────────────────────────────────────────

#[test]
fn test_switch_to_balanced() {
    let f = setup();

    f.client.switch_strategy(&f.admin, &StrategyType::Balanced);
    assert_eq!(f.client.active_strategy(), StrategyType::Balanced);
}

#[test]
fn test_switch_to_aggressive_when_tvl_is_low() {
    let f = setup();

    // TVL is 0 — well below MAX_TVL_FOR_AGGRESSIVE
    f.client
        .switch_strategy(&f.admin, &StrategyType::Aggressive);
    assert_eq!(f.client.active_strategy(), StrategyType::Aggressive);
}

#[test]
fn test_switch_cycle_through_all_strategies() {
    let f = setup();

    f.client.switch_strategy(&f.admin, &StrategyType::Balanced);
    assert_eq!(f.client.active_strategy(), StrategyType::Balanced);

    f.client
        .switch_strategy(&f.admin, &StrategyType::Aggressive);
    assert_eq!(f.client.active_strategy(), StrategyType::Aggressive);

    f.client
        .switch_strategy(&f.admin, &StrategyType::Conservative);
    assert_eq!(f.client.active_strategy(), StrategyType::Conservative);
}

#[test]
#[should_panic(expected = "Unauthorized")]
fn test_switch_strategy_non_admin_panics() {
    let f = setup();
    let attacker = Address::generate(&f.env);
    f.client.switch_strategy(&attacker, &StrategyType::Balanced);
}

// ─────────────────────────────────────────────────────────────────────────────
// Risk management — TVL guard for Aggressive strategy
// ─────────────────────────────────────────────────────────────────────────────

#[test]
#[should_panic(expected = "TVL too high for aggressive strategy")]
fn test_switch_to_aggressive_blocked_when_tvl_too_high() {
    let f = setup();
    let user = Address::generate(&f.env);
    f.mint(&user, 1_000_001);

    // Deposit more than MAX_TVL_FOR_AGGRESSIVE (1_000_000)
    f.client.deposit(&user, &1_000_001);

    // Attempt to switch to Aggressive — must be blocked
    f.client
        .switch_strategy(&f.admin, &StrategyType::Aggressive);
}

#[test]
fn test_switch_to_aggressive_allowed_at_exact_tvl_limit() {
    let f = setup();
    let user = Address::generate(&f.env);
    f.mint(&user, 1_000_000);

    // Deposit exactly MAX_TVL_FOR_AGGRESSIVE — should still be allowed
    f.client.deposit(&user, &1_000_000);
    f.client
        .switch_strategy(&f.admin, &StrategyType::Aggressive);
    assert_eq!(f.client.active_strategy(), StrategyType::Aggressive);
}

// ─────────────────────────────────────────────────────────────────────────────
// Risk management — allocation cap
// ─────────────────────────────────────────────────────────────────────────────

#[test]
#[should_panic(expected = "Exceeds strategy allocation cap")]
fn test_deposit_exceeds_balanced_allocation_cap() {
    let f = setup();
    let user = Address::generate(&f.env);
    f.mint(&user, 200);

    f.client.deposit(&user, &20);
    f.client.switch_strategy(&f.admin, &StrategyType::Balanced);

    // 81 / 101 is above the 80% cap.
    f.client.deposit(&user, &81);
}

#[test]
fn test_balanced_accepts_opening_deposit() {
    let f = setup();
    let user = Address::generate(&f.env);
    f.mint(&user, 100);

    f.client.switch_strategy(&f.admin, &StrategyType::Balanced);
    f.client.deposit(&user, &100);

    assert_eq!(f.client.balance(&user), 100);
    assert_eq!(f.client.total_deposits(), 100);
}

#[test]
fn test_deposit_within_balanced_allocation_cap() {
    let f = setup();
    let user1 = Address::generate(&f.env);
    let user2 = Address::generate(&f.env);
    f.mint(&user1, 80);
    f.mint(&user2, 20);

    // Deposit 20 tokens first (user2 — acts as "other" TVL) under Conservative (100% cap)
    f.client.deposit(&user2, &20);

    // Switch to Balanced (80 % cap)
    f.client.switch_strategy(&f.admin, &StrategyType::Balanced);

    // Then deposit 80 tokens (user1).
    // new_total = 100; user1 amount = 80; 80 * 10_000 = 800_000 == 100 * 8_000 = 800_000 → OK
    f.client.deposit(&user1, &80);

    assert_eq!(f.client.balance(&user1), 80);
    assert_eq!(f.client.total_deposits(), 100);
}

// ─────────────────────────────────────────────────────────────────────────────
// Risk management — emergency pause
// ─────────────────────────────────────────────────────────────────────────────

#[test]
#[should_panic(expected = "Vault is paused")]
fn test_pause_blocks_deposits() {
    let f = setup();
    let user = Address::generate(&f.env);
    f.mint(&user, 100);

    f.client.pause(&f.admin);
    assert!(f.client.is_paused());

    // Deposit must be blocked — panics with "Vault is paused"
    f.client.deposit(&user, &100);
}

#[test]
fn test_pause_does_not_block_withdrawals() {
    let f = setup();
    let user = Address::generate(&f.env);
    f.mint(&user, 500);

    // Deposit before pausing
    f.client.deposit(&user, &500);

    f.client.pause(&f.admin);
    assert!(f.client.is_paused());

    // Withdrawal must still succeed
    f.client.withdraw(&user, &500);
    assert_eq!(f.client.balance(&user), 0);
    assert_eq!(f.token.balance(&user), 500);
}

#[test]
fn test_unpause_re_enables_deposits() {
    let f = setup();
    let user = Address::generate(&f.env);
    f.mint(&user, 100);

    f.client.pause(&f.admin);
    f.client.unpause(&f.admin);
    assert!(!f.client.is_paused());

    f.client.deposit(&user, &100);
    assert_eq!(f.client.balance(&user), 100);
}

#[test]
#[should_panic(expected = "Unauthorized")]
fn test_pause_non_admin_panics() {
    let f = setup();
    let attacker = Address::generate(&f.env);
    f.client.pause(&attacker);
}

#[test]
#[should_panic(expected = "Unauthorized")]
fn test_unpause_non_admin_panics() {
    let f = setup();
    let attacker = Address::generate(&f.env);
    f.client.pause(&f.admin);
    f.client.unpause(&attacker);
}

// ─────────────────────────────────────────────────────────────────────────────
// Yield estimation
// ─────────────────────────────────────────────────────────────────────────────

#[test]
fn test_estimate_yield_conservative() {
    let f = setup();
    // Conservative: 300 bps APY, 365 days
    // yield = 10_000 * 300 * 365 / (10_000 * 365) = 300
    let y = f.client.estimate_yield(&10_000, &365);
    assert_eq!(y, 300);
}

#[test]
fn test_estimate_yield_aggressive() {
    let f = setup();
    f.client
        .switch_strategy(&f.admin, &StrategyType::Aggressive);
    // Aggressive: 2 000 bps APY, 365 days
    // yield = 10_000 * 2_000 * 365 / (10_000 * 365) = 2_000
    let y = f.client.estimate_yield(&10_000, &365);
    assert_eq!(y, 2_000);
}

#[test]
fn test_estimate_yield_zero_periods() {
    let f = setup();
    let y = f.client.estimate_yield(&10_000, &0);
    assert_eq!(y, 0);
}

#[test]
fn test_simulate_yield_helper() {
    // 10_000 tokens, 800 bps APY, 365 days → 800 tokens yield
    assert_eq!(simulate_yield(10_000, 800, 365), 800);
    // 0 tokens → 0 yield
    assert_eq!(simulate_yield(0, 800, 365), 0);
    // 0 periods → 0 yield
    assert_eq!(simulate_yield(10_000, 800, 0), 0);
}
