//! Token operation benchmarks.
//!
//! Measures CPU-instruction and memory-byte costs for the core SEP-41 token
//! operations: initialize, mint, transfer, approve, transfer_from, and burn.
//!
//! Each benchmark resets the host budget before the measured call so that
//! earlier setup work (registration, initialization) doesn't inflate the
//! reported numbers.

#![cfg(test)]
#![allow(deprecated)]

use soroban_sdk::{symbol_short, testutils::Address as _, Address, Env, String};

// ---------------------------------------------------------------------------
// Helpers
// ---------------------------------------------------------------------------

struct Costs {
    cpu: u64,
    mem: u64,
}

fn measure<F: FnOnce()>(env: &Env, f: F) -> Costs {
    env.cost_estimate().budget().reset_default();
    f();
    Costs {
        cpu: env.cost_estimate().budget().cpu_instruction_cost(),
        mem: env.cost_estimate().budget().memory_bytes_cost(),
    }
}

fn print_costs(label: &str, c: &Costs) {
    println!("[token] {:<40}  cpu: {:>12}  mem: {:>10}", label, c.cpu, c.mem);
}

/// Register and initialise a fresh SEP-41 token, return the client and three
/// addresses (admin, alice, bob).
fn fresh_token(env: &Env) -> (sep41_token::Sep41TokenClient, Address, Address, Address) {
    let id = env.register(sep41_token::Sep41Token, ());
    let client = sep41_token::Sep41TokenClient::new(env, &id);
    let admin = Address::generate(env);
    let alice = Address::generate(env);
    let bob   = Address::generate(env);
    env.mock_all_auths();
    client.initialize(
        &admin,
        &String::from_str(env, "BenchToken"),
        &symbol_short!("BNCH"),
        &7u32,
        &0i128,
    );
    (client, admin, alice, bob)
}

// ---------------------------------------------------------------------------
// Individual operation benchmarks
// ---------------------------------------------------------------------------

#[test]
fn bench_token_mint() {
    let env = Env::default();
    let (client, admin, alice, _) = fresh_token(&env);

    let costs = measure(&env, || {
        let _ = client.mint(&admin, &alice, &1_000_000_000i128);
    });
    print_costs("mint(admin, alice, 1_000_000_000)", &costs);

    assert!(costs.cpu > 0, "mint must have nonzero CPU cost");
    assert!(costs.mem > 0, "mint must have nonzero memory cost");
}

#[test]
fn bench_token_transfer() {
    let env = Env::default();
    let (client, admin, alice, bob) = fresh_token(&env);
    client.mint(&admin, &alice, &1_000_000_000i128);

    let costs = measure(&env, || {
        let _ = client.transfer(&alice, &bob, &500_000_000i128);
    });
    print_costs("transfer(alice, bob, 500_000_000)", &costs);

    assert!(costs.cpu > 0);
    assert!(costs.mem > 0);
}

#[test]
fn bench_token_balance() {
    let env = Env::default();
    let (client, admin, alice, _) = fresh_token(&env);
    client.mint(&admin, &alice, &1_000_000_000i128);

    let costs = measure(&env, || {
        let _ = client.balance(&alice);
    });
    print_costs("balance(alice)", &costs);

    assert!(costs.cpu > 0);
}

#[test]
fn bench_token_approve_and_transfer_from() {
    let env = Env::default();
    let (client, admin, alice, bob) = fresh_token(&env);
    client.mint(&admin, &alice, &1_000_000_000i128);

    let approve_costs = measure(&env, || {
        let _ = client.approve(&alice, &bob, &200_000_000i128);
    });
    print_costs("approve(alice, bob, 200_000_000, 1000)", &approve_costs);
    assert!(approve_costs.cpu > 0);

    let transfer_from_costs = measure(&env, || {
        let _ = client.transfer_from(&bob, &alice, &bob, &100_000_000i128);
    });
    print_costs("transfer_from(bob, alice, bob, 100_000_000)", &transfer_from_costs);
    assert!(transfer_from_costs.cpu > 0);
}

#[test]
fn bench_token_burn() {
    let env = Env::default();
    let (client, admin, alice, _) = fresh_token(&env);
    client.mint(&admin, &alice, &1_000_000_000i128);

    let costs = measure(&env, || {
        let _ = client.burn(&alice, &250_000_000i128);
    });
    print_costs("burn(alice, 250_000_000)", &costs);

    assert!(costs.cpu > 0);
    assert!(costs.mem > 0);
}

// ---------------------------------------------------------------------------
// Comparison: transfer cost grows sub-linearly with amount
// ---------------------------------------------------------------------------

/// The instruction cost of a transfer should not change with the token amount
/// because Soroban's cost model charges for host object operations, not
/// arithmetic magnitude.
#[test]
fn bench_token_transfer_cost_is_amount_independent() {
    let env = Env::default();
    let (client, admin, alice, bob) = fresh_token(&env);
    client.mint(&admin, &alice, &1_000_000_000_000i128);

    let small_costs = measure(&env, || {
        let _ = client.transfer(&alice, &bob, &1i128);
    });

    // reset alice's balance for the second measurement
    client.transfer(&bob, &alice, &1i128);

    let large_costs = measure(&env, || {
        let _ = client.transfer(&alice, &bob, &1_000_000_000i128);
    });

    print_costs("transfer amount=1", &small_costs);
    print_costs("transfer amount=1_000_000_000", &large_costs);

    // Allow ±10 % variance; the costs should be essentially equal.
    let ratio = large_costs.cpu as f64 / small_costs.cpu.max(1) as f64;
    assert!(
        (0.9..=1.1).contains(&ratio),
        "transfer cpu cost should be independent of amount: small={}, large={}, ratio={:.3}",
        small_costs.cpu,
        large_costs.cpu,
        ratio,
    );
}
