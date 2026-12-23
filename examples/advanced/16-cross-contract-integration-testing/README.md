# Cross-Contract Integration Testing

This example shows how to test contracts that call other contracts on Soroban. It contains three contracts: `Registry` stores name-to-address entries, `Factory` resolves a WASM hash and registers deployed instances in the registry, and `Target` is a small stateful contract used to exercise cross-contract reads, writes, TTL extension, and an upgrade marker.

## Contracts

- **`Registry`** (`src/lib.rs`) provides `register(name, addr)` and `lookup(name)`. Registration requires `addr.require_auth()` and panics when a name is already present.
- **`Factory`** stores an admin-authorized WASM hash and registry address in instance storage. `create_instance(salt, name, creator)` derives a salt hash, deploys with `env.deployer()`, and registers the new address through `RegistryClient`.
- **`Target`** stores a value in instance storage and an upgrade marker in persistent storage. It exposes `set_value`, `get_value`, `set_upgrade_marker`, and `get_upgrade_marker`.

## Integration test

`src/test.rs` registers `Registry`, `Factory`, and `Target` in one `Env`, initializes the factory with a mock WASM hash, and checks the cross-contract lookup path. It then:

1. Sets and reads a value through `TargetClient`.
2. Extends the instance TTL inside `env.as_contract`.
3. Advances the ledger sequence number and timestamp.
4. Confirms the stored value survives and writes the persistent upgrade marker.

The test registers `Target` natively rather than calling `Factory::create_instance`, so it can run without a prebuilt WASM artifact. `create_instance` remains available for deployment tests that simulate or build the WASM first.

## Run the tests

```bash
cargo test -p cross_contract_integration_testing
```
