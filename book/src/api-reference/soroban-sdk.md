# Soroban SDK

The Rust `soroban-sdk` crate provides macros, host access, data types, and testing utilities for contracts. This cookbook workspace pins [`soroban-sdk` 30.0.0](https://docs.rs/soroban-sdk/30.0.0/soroban_sdk/) in the root `Cargo.toml`.

Use SDK documentation that matches this major version. This page is a map to the most common areas; the versioned docs.rs link is authoritative for signatures and feature availability.

## Main Modules and APIs

| API | Kind | Practical use |
|-----|------|---------------|
| [`Env`](https://docs.rs/soroban-sdk/30.0.0/soroban_sdk/struct.Env.html) | Host type | Access storage, events, ledger data, cryptography, authorization, and current-contract information. |
| [`storage`](https://docs.rs/soroban-sdk/30.0.0/soroban_sdk/storage/index.html) | Module accessed through `Env::storage()` | Manage instance, persistent, and temporary ledger entries. |
| [`auth`](https://docs.rs/soroban-sdk/30.0.0/soroban_sdk/auth/index.html) | Module | Build custom-account authorization and inspect authorization contexts. |
| [`crypto`](https://docs.rs/soroban-sdk/30.0.0/soroban_sdk/crypto/index.html) | Module | Perform cryptographic host operations such as hashes and signature verification. |
| [`token`](https://docs.rs/soroban-sdk/30.0.0/soroban_sdk/token/index.html) | Module | Interact with fungible token contracts and token interfaces. |
| [`testutils`](https://docs.rs/soroban-sdk/30.0.0/soroban_sdk/testutils/index.html) | Module, available with the `testutils` feature | Create in-process test environments, mock auth, inspect events, and control ledger state. |

`Address::require_auth()` belongs to the address type rather than the `auth` module. The `auth` module is primarily for custom-account contract implementations.

## Common Types

| Type | Purpose |
|------|---------|
| [`Address`](https://docs.rs/soroban-sdk/30.0.0/soroban_sdk/struct.Address.html) | Identifies a Stellar account or contract. Used for authorization, ownership, and cross-contract calls. |
| [`Symbol`](https://docs.rs/soroban-sdk/30.0.0/soroban_sdk/struct.Symbol.html) | Host-managed identifiers for function names, short keys, and topics. Use `symbol_short!` for short literals. |
| [`Vec<T>`](https://docs.rs/soroban-sdk/30.0.0/soroban_sdk/struct.Vec.html) | Host-managed dynamic array. Common in function arguments and return values. |
| [`Map<K, V>`](https://docs.rs/soroban-sdk/30.0.0/soroban_sdk/struct.Map.html) | Host-managed key/value collection. |
| [`Bytes`](https://docs.rs/soroban-sdk/30.0.0/soroban_sdk/struct.Bytes.html) | Variable-length binary data. |
| [`BytesN<N>`](https://docs.rs/soroban-sdk/30.0.0/soroban_sdk/struct.BytesN.html) | Fixed-length byte array, such as a 32-byte hash or public key. |
| [`String`](https://docs.rs/soroban-sdk/30.0.0/soroban_sdk/struct.String.html) | Host-managed string value. It is not `std::string::String`. |

Most SDK types live in the `soroban_sdk` crate root, while storage and testing APIs are namespaced modules. `#[contracttype]` enables custom Rust structs and enums to convert to and from SDK values.

## Common Task Reference

| Task | SDK API or concept |
|------|--------------------|
| Store and retrieve a value | `env.storage().instance()`, `.persistent()`, or `.temporary()` with `set`, `get`, `has`, and `remove` |
| Require authorization | [`Address::require_auth()`](https://docs.rs/soroban-sdk/30.0.0/soroban_sdk/struct.Address.html#method.require_auth) |
| Emit an event | A `#[contractevent]` struct or the SDK [events API](https://docs.rs/soroban-sdk/30.0.0/soroban_sdk/events/index.html) |
| Invoke another contract | Generated `<Contract>Client` methods and the [contract invocation APIs](https://docs.rs/soroban-sdk/30.0.0/soroban_sdk/struct.Env.html) |
| Hash or verify data | [`Env::crypto()`](https://docs.rs/soroban-sdk/30.0.0/soroban_sdk/struct.Env.html#method.crypto) |
| Interact with a token | [`token` module](https://docs.rs/soroban-sdk/30.0.0/soroban_sdk/token/index.html) |
| Test a contract | [`testutils`](https://docs.rs/soroban-sdk/30.0.0/soroban_sdk/testutils/index.html) module with `testutils` enabled |

For example, contract storage is selected from `Env::storage()`:

```rust
env.storage().instance().set(&key, &value);
let value: Option<Value> = env.storage().instance().get(&key);
```

This is a conceptual excerpt, not a complete contract; the key and value must be SDK-compatible types.

## Version and Tool Compatibility

The root workspace uses SDK **30.0.0** and Rust **1.96.0**. Macros, traits, method signatures, and host behavior can change between SDK major versions. A major migration may require code updates. Match the SDK in your dependency with the CLI and documentation you use.

SDK 30's generated docs include [migration notes](https://docs.rs/soroban-sdk/30.0.0/soroban_sdk/_migrating/index.html). The repository tracks its pin and migration policy in [ADR-003: Soroban SDK Version](../adr/003-soroban-sdk-version.md).

## Examples and Next Steps

- Study the [Hello World contract](https://github.com/Soroban-Cookbook/Soroban-Cookbook-/blob/main/examples/basics/01-hello-world/src/lib.rs) for `#[contract]`, `#[contractimpl]`, `Env`, `Symbol`, and `Vec`.
- Read [Smart Contracts](../core-concepts/smart-contracts.md) for the contract lifecycle.
- Read [Transactions](../core-concepts/transactions.md) for invocation, simulation, and authorization.
- Browse the official [Soroban SDK examples](https://developers.stellar.org/docs/build/smart-contracts/example-contracts).
