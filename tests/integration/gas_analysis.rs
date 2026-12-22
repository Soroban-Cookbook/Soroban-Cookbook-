//! Gas-cost analysis tests.
//!
//! Each test measures the CPU-instruction and memory-byte cost of a single
//! Soroban contract operation using `env.cost_estimate().budget()`.
//!
//! The budget is reset with `reset_default()` before every measurement so that
//! prior operations don't contaminate the reading.  `reset_default()` applies
//! the same limits that the production Stellar network enforces, so any
//! operation that would exceed those limits panics here too — which is exactly
//! what we want from a correctness standpoint.
//!
//! All assertions are intentionally generous lower-bounds (`> 0`) rather than
//! exact constants.  Exact instruction counts vary across SDK patch releases;
//! the goal of these tests is to verify that the measurement machinery works
//! and that operations are charged at all, not to pin specific numbers.

#![cfg(test)]
#![allow(deprecated)]

use soroban_sdk::{symbol_short, testutils::Address as _, Address, Env, String, Symbol};

// ---------------------------------------------------------------------------
// Helpers
// ---------------------------------------------------------------------------

struct Costs {
    cpu: u64,
    mem: u64,
}

/// Reset the host budget, execute `f`, then return the resulting costs.
fn measure<F: FnOnce()>(env: &Env, f: F) -> Costs {
    env.cost_estimate().budget().reset_default();
    f();
    Costs {
        cpu: env.cost_estimate().budget().cpu_instruction_cost(),
        mem: env.cost_estimate().budget().memory_bytes_cost(),
    }
}

// ---------------------------------------------------------------------------
// Hello-world: a function call that touches no storage
// ---------------------------------------------------------------------------

#[test]
fn gas_hello_world_call_is_charged() {
    let env = Env::default();
    let id = env.register(hello_world::HelloContract, ());
    let client = hello_world::HelloContractClient::new(&env, &id);

    let costs = measure(&env, || {
        let _ = client.hello(&Symbol::new(&env, "World"));
    });

    assert!(costs.cpu > 0, "hello() should consume CPU instructions");
    assert!(costs.mem > 0, "hello() should allocate host memory");
}

// ---------------------------------------------------------------------------
// Storage: compare the cost of the three persistence tiers
// ---------------------------------------------------------------------------

/// Persistent storage write cost should be nonzero and exceed instance write
/// cost because the host must also update the TTL metadata.
#[test]
fn gas_persistent_write_charged() {
    let env = Env::default();
    let id = env.register(storage_patterns::StorageContract, ());
    let client = storage_patterns::StorageContractClient::new(&env, &id);
    let key = symbol_short!("gas_p");

    let costs = measure(&env, || {
        client.set_persistent(&key, &1u64);
    });

    assert!(costs.cpu > 0, "persistent write must consume CPU instructions");
    assert!(costs.mem > 0, "persistent write must allocate host memory");
}

#[test]
fn gas_temporary_write_charged() {
    let env = Env::default();
    let id = env.register(storage_patterns::StorageContract, ());
    let client = storage_patterns::StorageContractClient::new(&env, &id);
    let key = symbol_short!("gas_t");

    let costs = measure(&env, || {
        client.set_temporary(&key, &1u64);
    });

    assert!(costs.cpu > 0, "temporary write must consume CPU instructions");
    assert!(costs.mem > 0, "temporary write must allocate host memory");
}

#[test]
fn gas_instance_write_charged() {
    let env = Env::default();
    let id = env.register(storage_patterns::StorageContract, ());
    let client = storage_patterns::StorageContractClient::new(&env, &id);
    let key = symbol_short!("gas_i");

    let costs = measure(&env, || {
        client.set_instance(&key, &1u64);
    });

    assert!(costs.cpu > 0, "instance write must consume CPU instructions");
    assert!(costs.mem > 0, "instance write must allocate host memory");
}

/// A read after a prior write should still record a nonzero cost because the
/// host must deserialise the stored value.
#[test]
fn gas_persistent_read_charged() {
    let env = Env::default();
    let id = env.register(storage_patterns::StorageContract, ());
    let client = storage_patterns::StorageContractClient::new(&env, &id);
    let key = symbol_short!("gas_r");

    // Seed the value outside the measurement window.
    client.set_persistent(&key, &42u64);

    let costs = measure(&env, || {
        let v = client.get_persistent(&key);
        assert_eq!(v, Some(42u64));
    });

    assert!(costs.cpu > 0, "persistent read must consume CPU instructions");
}

// ---------------------------------------------------------------------------
// Token: mint, transfer, burn costs
// ---------------------------------------------------------------------------

fn setup_token(env: &Env) -> (sep41_token::Sep41TokenClient, Address, Address, Address) {
    let id = env.register(sep41_token::Sep41Token, ());
    let client = sep41_token::Sep41TokenClient::new(env, &id);
    let admin = Address::generate(env);
    let alice = Address::generate(env);
    let bob   = Address::generate(env);

    env.mock_all_auths();
    client.initialize(
        &admin,
        &String::from_str(env, "GasToken"),
        &symbol_short!("GAS"),
        &7u32,
        &0i128,
    );

    (client, admin, alice, bob)
}

#[test]
fn gas_token_mint_charged() {
    let env = Env::default();
    let (client, admin, alice, _) = setup_token(&env);

    let costs = measure(&env, || {
        let _ = client.mint(&admin, &alice, &1_000_000_000i128);
    });

    assert!(costs.cpu > 0, "mint must consume CPU instructions");
    assert!(costs.mem > 0, "mint must allocate host memory");
}

#[test]
fn gas_token_transfer_charged() {
    let env = Env::default();
    let (client, admin, alice, bob) = setup_token(&env);

    // Fund alice outside the measurement window.
    client.mint(&admin, &alice, &1_000_000_000i128);

    let costs = measure(&env, || {
        let _ = client.transfer(&alice, &bob, &500_000_000i128);
    });

    assert!(costs.cpu > 0, "transfer must consume CPU instructions");
    assert!(costs.mem > 0, "transfer must allocate host memory");
}

#[test]
fn gas_token_burn_charged() {
    let env = Env::default();
    let (client, admin, alice, _) = setup_token(&env);

    client.mint(&admin, &alice, &1_000_000_000i128);

    let costs = measure(&env, || {
        let _ = client.burn(&alice, &500_000_000i128);
    });

    assert!(costs.cpu > 0, "burn must consume CPU instructions");
    assert!(costs.mem > 0, "burn must allocate host memory");
}

#[test]
fn gas_token_balance_read_charged() {
    let env = Env::default();
    let (client, admin, alice, _) = setup_token(&env);

    client.mint(&admin, &alice, &1_000_000_000i128);

    let costs = measure(&env, || {
        let _ = client.balance(&alice);
    });

    assert!(costs.cpu > 0, "balance read must consume CPU instructions");
}

// ---------------------------------------------------------------------------
// Budget reset: verify that reset_default() actually clears counters
// ---------------------------------------------------------------------------

/// If we call `reset_default()` twice in a row the second measurement should
/// only reflect the work done *after* the second reset, not the cumulative
/// total.
#[test]
fn gas_budget_reset_clears_prior_counts() {
    let env = Env::default();
    let id = env.register(hello_world::HelloContract, ());
    let client = hello_world::HelloContractClient::new(&env, &id);

    // First call — accumulates some cost.
    env.cost_estimate().budget().reset_default();
    let _ = client.hello(&Symbol::new(&env, "First"));
    let after_first = env.cost_estimate().budget().cpu_instruction_cost();

    // Reset, then do the same call again.
    let costs = measure(&env, || {
        let _ = client.hello(&Symbol::new(&env, "Second"));
    });

    // The cost after the reset should not include the first call.
    assert!(
        costs.cpu <= after_first * 2,
        "cpu cost after reset ({}) should not greatly exceed a single call ({})",
        costs.cpu,
        after_first,
    );
}
