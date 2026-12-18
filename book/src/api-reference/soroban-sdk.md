# Soroban SDK

The `soroban-sdk` Rust crate provides the macros, types, and host bindings needed to write Soroban smart contracts. This page is a quick-reference for the most commonly used items. For the full generated API docs, see [docs.rs/soroban-sdk](https://docs.rs/soroban-sdk).

---

## Attributes

| Attribute | Used On | Purpose |
|-----------|---------|---------|
| `#[contract]` | struct | Marks the contract entry point. |
| `#[contractimpl]` | impl block | Exposes methods as callable contract functions. |
| `#[contracttype]` | struct / enum | Derives `IntoVal`/`TryFromVal` so the type can be stored or passed as an argument. |
| `#[contracterror]` | enum | Derives error-code serialization for `Result<_, E>` returns. |
| `#[contracterror]` | (alias) | Same as `#[contracterror]`. |

---

## `Env`

`Env` is the host environment handle, passed as the first parameter of every public contract function.

```rust
pub fn my_fn(env: Env, arg: i128) -> i128 { ... }
```

### Key `Env` Methods

| Method | Description |
|--------|-------------|
| `env.storage().instance()` | Access instance-tier storage. |
| `env.storage().persistent()` | Access persistent-tier storage. |
| `env.storage().temporary()` | Access temporary-tier storage. |
| `env.events().publish(topics, data)` | Emit a contract event. |
| `env.current_contract_address()` | The address of the currently executing contract. |
| `env.ledger().timestamp()` | Current ledger close time (Unix seconds). |
| `env.ledger().sequence()` | Current ledger sequence number. |
| `env.logs().print()` | Print log entries (test environments only). |
| `env.crypto().sha256(bytes)` | SHA-256 hash. |
| `env.crypto().ed25519_verify(key, msg, sig)` | Ed25519 signature verification. |

---

## Storage

All three storage tiers share the same CRUD API:

```rust
// Write
env.storage().persistent().set(&key, &value);

// Read (returns Option<V>)
let v: Option<MyType> = env.storage().persistent().get(&key);

// Check existence
let exists: bool = env.storage().persistent().has(&key);

// Delete
env.storage().persistent().remove(&key);

// Extend TTL (persistent and temporary only)
env.storage().persistent().extend_ttl(&key, threshold, extend_to);
```

---

## Types

### `Address`

Represents a Stellar account or contract. Used for authorization checks.

```rust
pub fn admin_only(env: Env, admin: Address) {
    admin.require_auth();
    // ...
}
```

### `Symbol` and `symbol_short!`

Short string identifiers used as function names, map keys, and event topics.

```rust
let sym = symbol_short!("transfer");   // up to 9 alphanumeric chars
let sym = Symbol::new(&env, "longer_name");
```

### `Bytes` and `BytesN<N>`

Raw byte sequences. `BytesN<32>` is a fixed-length 32-byte array — common for hashes and IDs.

```rust
let hash: BytesN<32> = env.crypto().sha256(&data);
```

### `Vec<T>`

A host-managed dynamic array. Not the same as `std::vec::Vec` — it lives in the host and must be constructed with the env:

```rust
use soroban_sdk::{vec, Vec};
let v: Vec<i128> = vec![&env, 1, 2, 3];
```

### `Map<K, V>`

A host-managed sorted map:

```rust
use soroban_sdk::Map;
let mut m: Map<Symbol, i128> = Map::new(&env);
m.set(symbol_short!("fee"), 100);
```

### `String`

A host-managed UTF-8 string (not `std::string::String`):

```rust
use soroban_sdk::String;
let s = String::from_str(&env, "Hello, Soroban");
```

---

## Error Handling

Contracts return `Result<T, E>` for recoverable errors. Define error codes with `#[contracterror]`:

```rust
use soroban_sdk::contracterror;

#[contracterror]
#[derive(Copy, Clone)]
pub enum Error {
    AlreadyInitialized = 1,
    Unauthorized       = 2,
    InsufficientFunds  = 3,
}

pub fn transfer(env: Env, from: Address, amount: i128) -> Result<(), Error> {
    if amount <= 0 {
        return Err(Error::InsufficientFunds);
    }
    Ok(())
}
```

---

## Testing Utilities

Add `soroban-sdk` with the `testutils` feature in `[dev-dependencies]`:

```toml
[dev-dependencies]
soroban-sdk = { version = "21.7.0", features = ["testutils"] }
```

| Utility | Description |
|---------|-------------|
| `Env::default()` | Create a fresh test environment. |
| `env.mock_all_auths()` | Satisfy all `require_auth` calls without real signatures. |
| `env.auths()` | Inspect which authorizations were requested. |
| `env.ledger().with_mut(...)` | Mutate ledger state (timestamp, sequence). |
| `Address::generate(&env)` | Generate a random test address. |
| `register_contract!` | Register a contract in the test environment. |

---

## Cargo Dependency

```toml
[dependencies]
soroban-sdk = "21.7.0"

[dev-dependencies]
soroban-sdk = { version = "21.7.0", features = ["testutils"] }
```

The exact version used by this cookbook is tracked in the workspace `Cargo.toml`. See [ADR-003: Soroban SDK Version](../adr/003-soroban-sdk-version.md) for the version-pinning policy.

---

## Further Reading

- [docs.rs/soroban-sdk](https://docs.rs/soroban-sdk) — full generated API reference
- [Soroban developer docs](https://developers.stellar.org/docs/smart-contracts)
- [RPC Methods](./rpc-methods.md) — submitting and querying transactions
