# Smart Contracts

Soroban is Stellar's smart-contract platform. Contracts are compiled Rust programs that run inside the Stellar network's deterministic virtual machine.

---

## What a Smart Contract Is

A Soroban smart contract is a WebAssembly (WASM) binary stored on-ledger. When invoked, the network executes it inside a sandboxed host environment. The contract can:

- Read and write **ledger storage** (persistent, instance, or temporary).
- **Emit events** that off-chain indexers can observe.
- **Call other contracts** cross-contract in the same transaction.
- **Require authorization** from one or more Stellar accounts or contracts.

The contract cannot access the network, the filesystem, random numbers, or the system clock directly — all such inputs must come through the host environment.

---

## Contract Anatomy

A minimal Soroban contract looks like this:

```rust
#![no_std]
use soroban_sdk::{contract, contractimpl, Env, Symbol, symbol_short};

#[contract]
pub struct HelloContract;

#[contractimpl]
impl HelloContract {
    pub fn hello(env: Env, to: Symbol) -> Symbol {
        symbol_short!("Hello")
    }
}
```

Key attributes:

| Attribute | Purpose |
|-----------|---------|
| `#![no_std]` | Contracts run in a `no_std` environment — the Rust standard library is unavailable. |
| `#[contract]` | Marks the struct as the contract entry point. |
| `#[contractimpl]` | Exposes `impl` methods as callable contract functions. |
| `Env` | The host environment handle — required as the first argument on every public function. |

---

## Lifecycle

1. **Compile** — `cargo build --target wasm32-unknown-unknown --release`
2. **Deploy** — `stellar contract deploy` uploads the WASM to the network and assigns a contract ID.
3. **Initialize** — Call the contract's `initialize` function to write initial state.
4. **Invoke** — Any account or contract can call public functions.
5. **Upgrade** — Replace the WASM with a new binary (if the contract supports upgrades).
6. **Expiry** — Ledger entries expire if their TTL is not extended; a contract whose instance storage expires becomes inaccessible.

---

## Storage Model

Contracts store state as typed key-value pairs in one of three tiers:

| Tier | Lifetime | Typical Use |
|------|----------|-------------|
| `instance` | Lives as long as the contract | Admin address, global config |
| `persistent` | Lives until TTL expires and is not renewed | Per-user balances, allowances |
| `temporary` | Fixed short TTL, never renewed | Nonces, one-time session data |

See the [Architecture Guide](../../docs/architecture-guide.md) for a full comparison and selection rules.

---

## Authorization

Every state-changing operation should require an authenticated caller. Soroban's authorization model is explicit:

```rust
pub fn transfer(env: Env, from: Address, to: Address, amount: i128) {
    from.require_auth();   // transaction must carry a valid auth entry for `from`
    // ... transfer logic
}
```

`require_auth()` does not verify a signature by itself — the host verifies that the transaction carries a valid authorization entry covering the call. In tests, use `env.mock_all_auths()` to bypass auth verification.

---

## Further Reading

- [Transactions](./transactions.md) — how contract calls are packaged and submitted
- [Tokens](./tokens.md) — the SEP-41 token standard built on Soroban
- [Installation](../getting-started/installation.md) — set up the toolchain
- [Soroban developer docs](https://developers.stellar.org/docs/smart-contracts)
