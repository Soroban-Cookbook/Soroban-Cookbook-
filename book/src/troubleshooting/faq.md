# Frequently Asked Questions

These answers collect recurring questions from the project's closed issues and discussions. Follow each citation for the original context.

## Toolchain and builds

### Which Rust version and WebAssembly target should I install?

Use Rust **1.96.0** and **`wasm32v1-none`**. The repository pins both in `rust-toolchain.toml`; run `rustup show` from the checkout and follow [Installation](../getting-started/installation.md). Do not use `wasm32-unknown-unknown`. ([#1623](https://github.com/Soroban-Cookbook/Soroban-Cookbook-/issues/1623))

### Why do my template or deploy command still mention `wasm32-unknown-unknown`?

Earlier templates and deployment snippets used that older target, but current Soroban contracts must stay on the modern target used by the workspace. Replace the target string with `wasm32v1-none` in scripts and rebuild before deploying; see [Installation](../getting-started/installation.md). ([#1592](https://github.com/Soroban-Cookbook/Soroban-Cookbook-/issues/1592))

### Where does Cargo place a compiled contract WASM file?

From the workspace root, `cargo build -p <package> --target wasm32v1-none --release` writes to `target/wasm32v1-none/release/<crate>.wasm`. Member crates share the root target directory, so scripts that look under an individual example's `target/` folder will be stale. See the [Hello World example](../examples/basics/01-hello-world.md). ([#1363](https://github.com/Soroban-Cookbook/Soroban-Cookbook-/issues/1363))

### Why are my `[profile.release]` settings ignored?

Cargo profile names are lowercase, and profile settings in workspace member manifests do not apply. Define `[profile.release]` in the workspace root `Cargo.toml` and verify the spelling. ([#1360](https://github.com/Soroban-Cookbook/Soroban-Cookbook-/issues/1360))

### Which `soroban-sdk` version do the examples use?

The workspace uses `soroban-sdk` **30.0.0** with Rust 1.96. The separately built `tests/fuzz` crate has its own `Cargo.toml`, so keep its SDK pin aligned with `[workspace.dependencies]` or fuzz targets will test a different version; run `cargo tree` from `tests/fuzz` to check. ([#1485](https://github.com/Soroban-Cookbook/Soroban-Cookbook-/issues/1485))

## Authorization and testing

### Why do my SDK 30 authorization-failure tests panic before reaching assertions?

In SDK 30, a failed `require_auth` aborts the invocation, so direct client calls panic before your assertions run. Use the generated `try_...` client method and assert the returned error, or use `#[should_panic(expected = ...)]` when testing the panic itself; rebuild duplicate-signer mock auth entries so each signer appears once. See [Testing](../guides/testing.md). ([#1602](https://github.com/Soroban-Cookbook/Soroban-Cookbook-/issues/1602))

### Why can any caller become admin in an `initialize` test?

The host only enforces authorization when the contract calls `address.require_auth()`, so without it the first caller controls which addresses are trusted. Add an auth check for the admin, or use a deploy-time `__constructor`, and document the initialization policy; test with `env.mock_all_auths()` or explicit mock auth as described in [Testing](../guides/testing.md). ([#1391](https://github.com/Soroban-Cookbook/Soroban-Cookbook-/issues/1391))

### Why does test setup fail after changing the ledger sequence or timestamp?

Tests sometimes set ledger values the host rejects or leave the environment inconsistent. Start from `Env::default()`, change only the fields the test needs through `env.ledger().with_mut(...)`, and keep the rest of the default ledger info; see the [Troubleshooting guide](../docs/troubleshooting.md). ([#1605](https://github.com/Soroban-Cookbook/Soroban-Cookbook-/issues/1605))

### Should expirations use a ledger timestamp or a sequence number?

Use UNIX timestamps for user-facing deadlines such as vesting and subscriptions, and ledger sequence numbers for protocol or storage TTL. Tests can set both with `env.ledger().with_mut(...)`; network time can drift slightly, so avoid assertions exactly on a boundary. See the [vesting tests](https://github.com/Soroban-Cookbook/Soroban-Cookbook-/blob/main/examples/tokens/05-vesting/src/test.rs). ([#1462](https://github.com/Soroban-Cookbook/Soroban-Cookbook-/issues/1462), [#1480](https://github.com/Soroban-Cookbook/Soroban-Cookbook-/issues/1480))

### How do I test several contracts calling each other?

Register each contract in one `Env`, construct its generated client, and invoke the cross-contract path in a single test. The [multi-contract testing example](../examples/intermediate/multi-contract-testing.md) walks through the setup. ([#1492](https://github.com/Soroban-Cookbook/Soroban-Cookbook-/issues/1492))

## Storage and TTL

### Can instance storage expire and make my contract inaccessible?

Yes. Instance entries have a TTL; if a pending upgrade hash stored there expires before execution, the contract loses it and the upgrade must be resubmitted. Call `extend_ttl` when storing time-sensitive data, with a TTL at least as long as the governance or timelock delay, and see [Storage patterns](../examples/storage-patterns.md). ([#1417](https://github.com/Soroban-Cookbook/Soroban-Cookbook-/issues/1417))

### How do I avoid repeated TTL-extension fees?

`extend_ttl` writes ledger entries, so extending every pool or key individually can create extension storms and burn instruction budget. Group related entries, such as a capped or paginated registry, and extend TTL per page or group rather than per entry; measure the cost in tests. See [Storage patterns](../examples/storage-patterns.md) and [RPC simulation](../api-reference/rpc-methods.md). ([#1464](https://github.com/Soroban-Cookbook/Soroban-Cookbook-/issues/1464))

**Next steps:** [Installation](../getting-started/installation.md), [Testing](../guides/testing.md), [Hello World](../examples/basics/01-hello-world.md), and [RPC Methods](../api-reference/rpc-methods.md).
