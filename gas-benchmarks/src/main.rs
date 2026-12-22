//! # Gas benchmarks
//!
//! A standalone binary that runs a fixed set of Soroban contract operations
//! inside the host-side simulation environment and reports their CPU-instruction
//! and memory-byte costs.
//!
//! Each benchmark follows the same three-step pattern:
//!
//! 1. Reset the budget with `env.cost_estimate().budget().reset_default()` so
//!    the measurement starts from a clean slate.
//! 2. Execute exactly one logical operation.
//! 3. Read `cpu_instruction_cost()` and `memory_bytes_cost()` from the same
//!    budget handle.
//!
//! The budget counts are deterministic — they do not depend on wall-clock time
//! or hardware — so the output can be stored in CI artifacts and compared
//! across commits.
//!
//! ## Running
//!
//! ```sh
//! cargo run -p gas-benchmarks
//! ```

#![allow(deprecated)]

use soroban_sdk::{
    testutils::Address as _,
    Address, Env, String, Symbol,
    symbol_short,
};

/// Thin wrapper around the two cost counters we care about.
struct BudgetSnapshot {
    cpu: u64,
    mem: u64,
}

/// Reset the budget, run `f`, then capture cpu and memory costs.
fn measure<F: FnOnce()>(env: &Env, f: F) -> BudgetSnapshot {
    env.cost_estimate().budget().reset_default();
    f();
    BudgetSnapshot {
        cpu: env.cost_estimate().budget().cpu_instruction_cost(),
        mem: env.cost_estimate().budget().memory_bytes_cost(),
    }
}

fn print_row(label: &str, snap: &BudgetSnapshot) {
    println!("  {:<40}  cpu: {:>12}  mem: {:>10} B", label, snap.cpu, snap.mem);
}

// ---------------------------------------------------------------------------
// Hello-world benchmarks
// ---------------------------------------------------------------------------

fn bench_hello_world(env: &Env) {
    println!("\n[hello-world]");
    let id = env.register(hello_world::HelloContract, ());
    let client = hello_world::HelloContractClient::new(env, &id);

    let snap = measure(env, || {
        let _ = client.hello(&Symbol::new(env, "World"));
    });
    print_row("hello(\"World\")", &snap);

    let snap = measure(env, || {
        let _ = client.hello(&Symbol::new(env, "Soroban"));
    });
    print_row("hello(\"Soroban\")", &snap);
}

// ---------------------------------------------------------------------------
// Storage-pattern benchmarks
// ---------------------------------------------------------------------------

fn bench_storage(env: &Env) {
    println!("\n[storage-patterns]");
    let id = env.register(storage_patterns::StorageContract, ());
    let client = storage_patterns::StorageContractClient::new(env, &id);
    let key = symbol_short!("bench");

    let snap = measure(env, || { client.set_persistent(&key, &42u64); });
    print_row("set_persistent(key, 42)", &snap);

    let snap = measure(env, || { let _ = client.get_persistent(&key); });
    print_row("get_persistent(key)", &snap);

    let snap = measure(env, || { client.set_temporary(&key, &99u64); });
    print_row("set_temporary(key, 99)", &snap);

    let snap = measure(env, || { let _ = client.get_temporary(&key); });
    print_row("get_temporary(key)", &snap);

    let snap = measure(env, || { client.set_instance(&key, &7u64); });
    print_row("set_instance(key, 7)", &snap);

    let snap = measure(env, || { let _ = client.get_instance(&key); });
    print_row("get_instance(key)", &snap);
}

// ---------------------------------------------------------------------------
// SEP-41 token benchmarks
// ---------------------------------------------------------------------------

fn bench_token(env: &Env) {
    println!("\n[sep41-token]");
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

    let snap = measure(env, || {
        let _ = client.mint(&admin, &alice, &1_000_000_000i128);
    });
    print_row("mint(admin, alice, 1_000_000_000)", &snap);

    let snap = measure(env, || {
        let _ = client.transfer(&alice, &bob, &500_000_000i128);
    });
    print_row("transfer(alice, bob, 500_000_000)", &snap);

    let snap = measure(env, || {
        let _ = client.balance(&alice);
    });
    print_row("balance(alice)", &snap);

    let snap = measure(env, || {
        let _ = client.approve(&alice, &bob, &100_000_000i128);
    });
    print_row("approve(alice, bob, 100_000_000)", &snap);

    let snap = measure(env, || {
        let _ = client.transfer_from(&bob, &alice, &bob, &50_000_000i128);
    });
    print_row("transfer_from(bob, alice, bob, 50_000_000)", &snap);

    let snap = measure(env, || {
        let _ = client.burn(&alice, &100_000_000i128);
    });
    print_row("burn(alice, 100_000_000)", &snap);
}

// ---------------------------------------------------------------------------
// Entry point
// ---------------------------------------------------------------------------

fn main() {
    println!("╔══════════════════════════════════════════════════════════╗");
    println!("║          Soroban Gas Benchmarks (host simulation)        ║");
    println!("╚══════════════════════════════════════════════════════════╝");
    println!();
    println!("  Columns: cpu = CPU instructions charged by the Soroban host");
    println!("           mem = memory bytes allocated by the host");
    println!("  Budget is reset before every individual measurement.");

    let env = Env::default();
    env.mock_all_auths();

    bench_hello_world(&env);
    bench_storage(&env);
    bench_token(&env);

    println!();
    println!("Done.");
}
