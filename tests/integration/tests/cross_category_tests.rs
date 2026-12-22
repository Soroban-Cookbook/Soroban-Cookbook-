#![allow(deprecated)]
//! Cross-category integration tests (issue #1445).
//!
//! Every other suite in this crate exercises one example category at a time
//! (tokens only, DeFi only, governance only). These tests compose contracts
//! from *different* categories in a single environment so interface
//! mismatches, event schema drift, and cross-contract call patterns that work
//! in isolation but fail when composed are caught before merge.
//!
//! Covered pipeline (token + DEX + staking):
//!
//! ```text
//! SEP-41 token (examples/tokens/01-sep41-token)
//!   ├─ pair asset of the swap/liquidity DEX (examples/defi/10-swap-liquidity)
//! ├─ LP token minted by that DEX (Stellar asset contract)
//! │    └─ staked in the liquidity-mining pool (examples/defi/08-liquidity-mining)
//! └─ reward token paid out by the mining pool on harvest
//! ```
//!
//! The SEP-41 example token is deliberately used as the pair and reward token
//! of the DeFi contracts: the DEX and the mining pool pull and pay funds via
//! `token::Client`, so a token whose exported `transfer`/`balance` signatures
//! drift away from the SEP-41 interface breaks these tests. A second test
//! repeats the token + DEX leg against the constant-product AMM, including its
//! error paths, and unwinds the whole position.
//!
//! Run locally:
//!
//! ```bash
//! cargo test -p integration-tests --test cross_category_tests
//! ```

#![cfg(not(target_arch = "wasm32"))]
#![cfg(test)]

use constant_product_amm::{AmmError, ConstantProductAmm, ConstantProductAmmClient};
use liquidity_mining::{LiquidityMining, LiquidityMiningClient};
use sep41_token::{Sep41Token, Sep41TokenClient, TransferEventData};
use soroban_sdk::{
    symbol_short,
    testutils::{Address as _, Events as _, Ledger as _},
    token, Address, Env, String, Symbol, TryFromVal,
};
use soroban_validation::test_events::EventList;
use swap_liquidity_management::{SwapLiquidityContract, SwapLiquidityContractClient};

// ---------------------------------------------------------------------------
// Helpers
// ---------------------------------------------------------------------------

fn setup_env() -> Env {
    let env = Env::default();
    env.mock_all_auths();
    env
}

/// Deploy one instance of the SEP-41 token example with `initial_supply` held
/// by `admin`. Each call registers a fresh contract so several independent
/// tokens can coexist in the same environment.
fn deploy_sep41(
    env: &Env,
    admin: &Address,
    name: &str,
    symbol: Symbol,
    initial_supply: i128,
) -> Address {
    let id = env.register_contract(None, Sep41Token);
    let client = Sep41TokenClient::new(env, &id);
    client.initialize(
        admin,
        &String::from_str(env, name),
        &symbol,
        &7u32,
        &initial_supply,
    );
    id
}

/// Register a Stellar asset contract used as an LP token. The DEX mints and
/// burns this token when liquidity is added or removed.
fn register_lp_asset(env: &Env, admin: &Address) -> Address {
    env.register_stellar_asset_contract_v2(admin.clone())
        .address()
}

// ---------------------------------------------------------------------------
// Token + DEX + staking pipeline
// ---------------------------------------------------------------------------

#[test]
fn test_token_dex_staking_cross_category_pipeline() {
    let env = setup_env();

    let admin = Address::generate(&env);
    let alice = Address::generate(&env);
    let bob = Address::generate(&env);

    // --- Token category: two SEP-41 example tokens -------------------------
    let token_a_id = deploy_sep41(
        &env,
        &admin,
        "Cookbook USD",
        symbol_short!("CUSD"),
        1_000_000,
    );
    let token_b_id = deploy_sep41(
        &env,
        &admin,
        "Cookbook ETH",
        symbol_short!("CETH"),
        1_000_000,
    );
    let token_a = Sep41TokenClient::new(&env, &token_a_id);
    let token_b = Sep41TokenClient::new(&env, &token_b_id);

    // Fund both users straight from the issuing admin.
    token_a.transfer(&admin, &alice, &2_000);
    token_a.transfer(&admin, &bob, &1_000);
    token_b.transfer(&admin, &alice, &2_000);
    token_b.transfer(&admin, &bob, &1_500);

    // --- DEX category: swap/liquidity manager on the SEP-41 pair ----------
    let lp_token_id = register_lp_asset(&env, &admin);
    let dex_id = env.register_contract(None, SwapLiquidityContract);
    let dex = SwapLiquidityContractClient::new(&env, &dex_id);
    dex.initialize(&admin, &token_a_id, &token_b_id, &lp_token_id);

    let alice_shares = dex.add_liquidity(&alice, &1_000, &1_000);
    assert_eq!(alice_shares, 1_000_000);
    let bob_shares = dex.add_liquidity(&bob, &500, &500);
    assert_eq!(bob_shares, 500_000);

    // The DEX pulls pair tokens through the SEP-41 interface and pays out LP
    // tokens through the asset contract, so balances must line up on both.
    let lp = token::Client::new(&env, &lp_token_id);
    assert_eq!(lp.balance(&alice), 1_000_000);
    assert_eq!(lp.balance(&bob), 500_000);
    assert_eq!(token_a.balance(&alice), 1_000);
    assert_eq!(token_b.balance(&alice), 1_000);
    assert_eq!(token_a.balance(&bob), 500);
    assert_eq!(token_b.balance(&bob), 1_000);
    assert_eq!(dex.get_reserves(), (1_500, 1_500));
    assert_eq!(dex.get_total_shares(), 1_500_000);
    // Reserve accounting must match what the token contract itself reports.
    assert_eq!(token_a.balance(&dex_id), 1_500);
    assert_eq!(token_b.balance(&dex_id), 1_500);

    // --- Staking category: LP tokens staked in the mining pool ------------
    let mining_id = env.register_contract(None, LiquidityMining);
    let mining = LiquidityMiningClient::new(&env, &mining_id);
    mining.initialize(&admin);

    // Reward token is the SEP-41 token itself: the pool must be able to pay
    // harvested rewards out of a token issued by the token-category example.
    mining.add_pool(&1u32, &lp_token_id, &token_a_id, &3_000);
    token_a.transfer(&admin, &mining_id, &100_000);

    lp.approve(&alice, &mining_id, &1_000_000, &(env.ledger().sequence() + 1));
    lp.approve(&bob, &mining_id, &500_000, &(env.ledger().sequence() + 1));
    mining.stake(&1u32, &alice, &1_000_000);
    mining.stake(&1u32, &bob, &500_000);

    // LP custody moves to the mining contract; nothing is left in the users'
    // wallets while the position is open.
    assert_eq!(lp.balance(&alice), 0);
    assert_eq!(lp.balance(&bob), 0);
    assert_eq!(lp.balance(&mining_id), 1_500_000);
    assert_eq!(mining.get_pool(&1u32).total_staked, 1_500_000);
    assert_eq!(mining.get_user_info(&1u32, &alice).staked, 1_000_000);
    assert_eq!(mining.get_user_info(&1u32, &bob).staked, 500_000);

    // --- Rewards accrue across the three contracts ------------------------
    env.ledger().with_mut(|l| l.sequence_number += 10);

    // 10 ledgers at 3_000 per ledger, split 2:1 by staked LP.
    assert_eq!(mining.pending_rewards(&1u32, &alice), 20_000);
    assert_eq!(mining.pending_rewards(&1u32, &bob), 10_000);

    // While the LP tokens are staked they are not in Alice's wallet, so the
    // DEX cannot burn them: exiting the pool must fail until she unstakes.
    assert!(dex.try_remove_liquidity(&alice, &1_000_000).is_err());

    // Harvest pays SEP-41 rewards out of the pool's own token balance and
    // emits both the token's transfer event and the pool's harvest event.
    mining.harvest(&1u32, &alice);

    let events = EventList::new(&env, env.events().all());
    assert_eq!(events.len(), 2);

    let (event_contract, topics, data) = events.get(0).unwrap();
    assert_eq!(event_contract, token_a_id);
    assert_eq!(topics.len(), 4);
    let namespace: Symbol = Symbol::try_from_val(&env, &topics.get(0).unwrap()).unwrap();
    let action: Symbol = Symbol::try_from_val(&env, &topics.get(1).unwrap()).unwrap();
    let from: Address = Address::try_from_val(&env, &topics.get(2).unwrap()).unwrap();
    let to: Address = Address::try_from_val(&env, &topics.get(3).unwrap()).unwrap();
    let payload: TransferEventData = TransferEventData::try_from_val(&env, &data).unwrap();
    assert_eq!(namespace, symbol_short!("events"));
    assert_eq!(action, symbol_short!("transfer"));
    assert_eq!(from, mining_id);
    assert_eq!(to, alice);
    assert_eq!(payload.amount, 20_000);

    let (mining_contract, mining_topics, _) = events.get(1).unwrap();
    assert_eq!(mining_contract, mining_id);
    assert_eq!(mining_topics.len(), 1);
    let harvested: Symbol = Symbol::try_from_val(&env, &mining_topics.get(0).unwrap()).unwrap();
    assert_eq!(harvested, Symbol::new(&env, "harvested"));

    assert_eq!(token_a.balance(&alice), 21_000);
    assert_eq!(token_a.balance(&mining_id), 80_000);

    mining.harvest(&1u32, &bob);
    assert_eq!(token_a.balance(&bob), 10_500);
    assert_eq!(token_a.balance(&mining_id), 70_000);

    // --- Unwind: unstake LP, then exit the DEX position --------------------
    mining.unstake(&1u32, &alice, &1_000_000);
    assert_eq!(lp.balance(&alice), 1_000_000);
    assert_eq!(mining.get_user_info(&1u32, &alice).staked, 0);
    assert_eq!(mining.get_pool(&1u32).total_staked, 500_000);

    dex.remove_liquidity(&alice, &1_000_000);
    assert_eq!(lp.balance(&alice), 0);
    assert_eq!(dex.pool_share(&alice), 0);
    assert_eq!(dex.get_reserves(), (500, 500));
    assert_eq!(dex.get_total_shares(), 500_000);
    assert_eq!(token_a.balance(&dex_id), 500);
    assert_eq!(token_b.balance(&dex_id), 500);

    // --- Conservation across every contract in the pipeline ---------------
    assert_eq!(token_a.balance(&alice), 22_000);
    assert_eq!(token_b.balance(&alice), 2_000);
    assert_eq!(token_b.balance(&bob), 1_000);
    assert_eq!(token_a.balance(&admin), 897_000);
    assert_eq!(token_b.balance(&admin), 996_500);

    let token_a_total = token_a.balance(&admin)
        + token_a.balance(&alice)
        + token_a.balance(&bob)
        + token_a.balance(&dex_id)
        + token_a.balance(&mining_id);
    assert_eq!(token_a_total, 1_000_000);

    let token_b_total = token_b.balance(&admin)
        + token_b.balance(&alice)
        + token_b.balance(&bob)
        + token_b.balance(&dex_id);
    assert_eq!(token_b_total, 1_000_000);

    // The generic SEP-41 token client and the example's own client must agree
    // on balances: this is the interface compatibility the pipeline relies on.
    let generic_a = token::Client::new(&env, &token_a_id);
    assert_eq!(generic_a.balance(&alice), token_a.balance(&alice));
    assert_eq!(generic_a.balance(&mining_id), token_a.balance(&mining_id));

    // Bob's LP tokens stay staked with the mining contract.
    assert_eq!(lp.balance(&mining_id), 500_000);
}

// ---------------------------------------------------------------------------
// Token + AMM swap round trip, including error paths
// ---------------------------------------------------------------------------

#[test]
fn test_sep41_token_amm_swap_round_trip() {
    let env = setup_env();

    let admin = Address::generate(&env);
    let alice = Address::generate(&env);
    let bob = Address::generate(&env);

    let token_x_id = deploy_sep41(&env, &admin, "Cookbook X", symbol_short!("CX"), 1_000_000);
    let token_y_id = deploy_sep41(&env, &admin, "Cookbook Y", symbol_short!("CY"), 1_000_000);
    let token_x = Sep41TokenClient::new(&env, &token_x_id);
    let token_y = Sep41TokenClient::new(&env, &token_y_id);

    token_x.transfer(&admin, &alice, &20_000);
    token_y.transfer(&admin, &alice, &20_000);
    token_x.transfer(&admin, &bob, &1_000);
    token_y.transfer(&admin, &bob, &5_000);

    let amm_id = env.register_contract(None, ConstantProductAmm);
    let amm = ConstantProductAmmClient::new(&env, &amm_id);
    amm.initialize(&token_x_id, &token_y_id);

    let liquidity = amm.add_liquidity(&alice, &10_000, &10_000);
    assert_eq!(liquidity, 10_000);
    assert_eq!(amm.reserves(), (10_000, 10_000));
    assert_eq!(token_x.balance(&amm_id), 10_000);
    assert_eq!(token_y.balance(&amm_id), 10_000);

    // Bob sells token_y for token_x through the SEP-41 token transfers.
    let out = amm.swap(&bob, &token_y_id, &1_000, &0);
    let expected = (997i128 * 1_000 * 10_000) / (10_000 * 1_000 + 997 * 1_000);
    assert_eq!(out, expected);
    assert!(out > 0);
    assert!(out < 1_000);

    assert_eq!(amm.reserves(), (10_000 - out, 11_000));
    assert_eq!(token_x.balance(&amm_id), 10_000 - out);
    assert_eq!(token_y.balance(&amm_id), 11_000);
    assert_eq!(token_x.balance(&bob), 1_000 + out);
    assert_eq!(token_y.balance(&bob), 4_000);

    // Cross-contract error paths keep working with the SEP-41 pair.
    let stranger = Address::generate(&env);
    assert_eq!(
        amm.try_swap(&bob, &stranger, &100, &0),
        Err(Ok(AmmError::InvalidTokenPair))
    );
    assert_eq!(
        amm.try_swap(&bob, &token_y_id, &1_000, &10_000),
        Err(Ok(AmmError::InsufficientOutputAmount))
    );
    assert_eq!(
        amm.try_remove_liquidity(&bob, &1),
        Err(Ok(AmmError::InsufficientLpBalance))
    );

    // Exiting the position returns exactly the reserves held for Alice.
    let (returned_x, returned_y) = amm.remove_liquidity(&alice, &liquidity);
    assert_eq!((returned_x, returned_y), (10_000 - out, 11_000));
    assert_eq!(amm.reserves(), (0, 0));
    assert_eq!(amm.total_supply(), 0);
    assert_eq!(amm.lp_balance(&alice), 0);
    assert_eq!(token_x.balance(&alice), 20_000 - out);
    assert_eq!(token_y.balance(&alice), 21_000);
    assert_eq!(token_x.balance(&amm_id), 0);
    assert_eq!(token_y.balance(&amm_id), 0);
}
