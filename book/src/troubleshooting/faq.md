# FAQ

Frequently asked questions about building on Soroban. For step-by-step solutions to specific error messages, see the full [Troubleshooting Guide](../docs/troubleshooting.md).

---

## General

### What language do I use to write Soroban contracts?

Rust. Contracts compile to WebAssembly (WASM) and run inside the Stellar network's deterministic host environment. The Soroban SDK (`soroban-sdk`) provides the macros, types, and host bindings you need.

### Is Soroban EVM-compatible?

No. Soroban is not EVM-compatible. It uses a custom host environment designed for Stellar's ledger model. If you are migrating from Ethereum, the [Ethereum to Soroban guide](../guides/ethereum-to-soroban.md) maps EVM concepts to their Soroban equivalents.

### What is the difference between Testnet and Mainnet?

| | Testnet | Mainnet |
|---|---------|---------|
| XLM | Free via Friendbot | Real value |
| Data | Reset periodically | Permanent |
| Use | Development and testing | Production |

Always develop and test on Testnet before deploying to Mainnet.

---

## Build and Compile

### Why do I get `error[E0463]: can't find crate for 'std'`?

Your contract crate is missing `#![no_std]`, or the WASM target is not installed.

```bash
rustup target add wasm32-unknown-unknown
```

Add `#![no_std]` at the top of `src/lib.rs`.

### Why does `cargo build` succeed but `stellar contract build` fail?

`stellar contract build` builds for the `wasm32-unknown-unknown` target. Make sure your `Cargo.toml` has:

```toml
[lib]
crate-type = ["cdylib", "rlib"]
```

### My WASM binary is too large. How do I shrink it?

Enable release-mode size optimizations:

```toml
[profile.release]
opt-level = "z"
lto = true
codegen-units = 1
strip = "symbols"
```

Then run `wasm-opt -Oz` (from the `binaryen` package) on the output binary.

---

## Testing

### How do I satisfy `require_auth` in tests?

Use `env.mock_all_auths()` before calling the contract client:

```rust
let env = Env::default();
env.mock_all_auths();
let client = MyContractClient::new(&env, &contract_id);
client.transfer(&from, &to, &100);
```

### How do I simulate time passing in tests?

Set the ledger timestamp manually:

```rust
env.ledger().with_mut(|li| {
    li.timestamp = 1_700_000_000;  // Unix timestamp in seconds
    li.sequence  = 1_000;
});
```

### My tests pass locally but fail in CI. Why?

The most common causes are a toolchain mismatch or a missing environment variable. Add a `rust-toolchain.toml` to pin the exact version, and replicate the full CI command locally:

```bash
cargo fmt --all --check
cargo clippy --all-targets -- -D warnings
cargo test --workspace
```

---

## Deployment

### How do I fund an account on Testnet?

```bash
stellar keys generate alice --network testnet
stellar keys fund alice --network testnet
```

Or via curl: `curl "https://friendbot.stellar.org?addr=<address>"`

### My contract deployed but `invoke` returns `HostError: Error(Storage, MissingValue)`.

You deployed the contract but did not initialize it. Call the `initialize` function immediately after deployment:

```bash
stellar contract invoke \
  --id $CONTRACT_ID \
  --source alice \
  --network testnet \
  -- \
  initialize \
  --admin $(stellar keys address alice)
```

### How do I upgrade a deployed contract?

Upload the new WASM and call the contract's upgrade function (if it implements one):

```bash
stellar contract upload \
  --wasm target/wasm32-unknown-unknown/release/my_contract.wasm \
  --source alice \
  --network testnet

stellar contract invoke \
  --id $CONTRACT_ID \
  --source alice \
  --network testnet \
  -- \
  upgrade \
  --new_wasm_hash <hash-from-upload>
```

Contracts that do not implement an `upgrade` function cannot be upgraded after deployment.

---

## Storage and TTL

### What happens when a ledger entry's TTL expires?

The entry is removed from the ledger. For a balance entry this is effectively a loss of funds. Always extend TTLs when writing persistent entries, and monitor them in production.

### Which storage tier should I use for user balances?

`persistent`. Instance storage is loaded on every invocation regardless of which keys are accessed, so storing per-user data there wastes fees. Each `persistent` entry is loaded independently.

---

## Getting More Help

- [Soroban Documentation](https://developers.stellar.org/docs/smart-contracts)
- [Stellar Developer Discord](https://discord.gg/stellardev) — `#soroban` channel
- [GitHub Issues](https://github.com/Soroban-Cookbook/Soroban-Cookbook-/issues)
- [Troubleshooting Guide](../docs/troubleshooting.md) — detailed error catalog
