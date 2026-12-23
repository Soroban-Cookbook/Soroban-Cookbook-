# Common Issues

These are the errors contributors and learners hit most often while building, testing, and deploying the examples in this cookbook. Each entry gives the message you will see, the cause, and the smallest change that fixes it. Start with the table, then read the short examples for the problems that need more than one command. For anything not covered here, use the [Troubleshooting Guide](../docs/troubleshooting.md) and the official Stellar documentation linked at the end of this page.

## Error, cause, and fix

| Error or symptom | Likely cause | Fix |
|------------------|--------------|-----|
| `error[E0463]: can't find crate for 'core'` (or `'std'`) during a WASM build | The `wasm32v1-none` target is not installed for the active Rust toolchain | Run `rustup target add wasm32v1-none`, then confirm `rustup target list --installed` lists it |
| `error: soroban-sdk requires stellar-cli v30.0.0+ to build a contract` | The contract was built with plain `cargo build` or an older Stellar CLI than the SDK major version | Use Stellar CLI 30 or later and run `stellar contract build` |
| `HostError: Error(Auth, InvalidAction)` in a test | A contract called `require_auth()` while the test environment had no authorization mocked | Call `env.mock_all_auths()` before the invocation, unless the test is checking that authorization fails |
| `HostError: Error(Context, InternalError)` after changing ledger state | The test replaced or mutated `LedgerInfo` into an inconsistent state, often by changing `protocol_version` | Change only the fields the test needs with `env.ledger().with_mut`, and leave the protocol version alone |
| `HostError: Error(Contract, #n)` | The contract returned a `#[contracterror]` enum variant whose `u32` discriminant is `n` | Find variant `n` in the contract's error enum and compare the typed result from a `try_*` client method |
| `stellar: command not found` / `'stellar' is not recognized` | The Stellar CLI is not installed, or the terminal has not picked up `~/.cargo/bin` | Install `stellar-cli`, open a new terminal, and check that Cargo's bin directory is on `PATH` |
| `error: account not found` or `op_underfunded` on testnet | The source account has not been funded, or it lacks the reserve for fees and contract deployment | Create and fund the test identity with `stellar keys generate` and `stellar keys fund` |
| `Error(Storage, MissingValue)` after deployment | The contract read a key before initialization, or the entry expired | Initialize the contract before invoking business logic and check or extend storage TTLs |
| `error: contract wasm too large` | A debug or unoptimized build is being deployed | Build a release WASM with `stellar contract build` and optimize it if needed |

## Fix the build target and CLI first

The `can't find crate for 'core'` message usually appears when Cargo tries to compile for WebAssembly without the target installed. The repository's `rust-toolchain.toml` already lists `wasm32v1-none`, but rustup still has to download it on your machine. From the repository root or an example directory, run:

```bash
rustup target add wasm32v1-none
rustup target list --installed
stellar contract build
```

If the CLI reports that `soroban-sdk` requires a newer `stellar-cli`, the SDK major version guard is working as intended. This workspace pins `soroban-sdk` 30.1.0 in `Cargo.lock`, so use a Stellar CLI 30 or later and build through `stellar contract build` rather than invoking the release build manually. On a new machine, install the CLI with `cargo install --locked stellar-cli --version 30.1.0` and restart the terminal. See [Installation](../getting-started/installation.md) for the full toolchain setup.

## Diagnose test failures

Most authorization failures in tests are not contract bugs. They happen because a function calls `require_auth()` and the test never mocked the signer. The helper in [`examples/basics/03-authentication`](https://github.com/Soroban-Cookbook/Soroban-Cookbook-/tree/main/examples/basics/03-authentication) enables authorization before calling the contract:

```rust
    let admin = Address::generate(env);
    env.mock_all_auths();
    client.initialize(&admin);
```

When a test is supposed to prove that a call is rejected, do the opposite: leave authorization unmocked and assert the panic, for example with `#[should_panic(expected = "Error(Auth, InvalidAction)")]`. Mocking every auth and then asserting success cannot detect a missing `require_auth()`.

For a contract-defined error, the number after `#` is the enum discriminant. The custom-errors example in [`examples/basics/03-custom-errors`](https://github.com/Soroban-Cookbook/Soroban-Cookbook-/tree/main/examples/basics/03-custom-errors) declares `InvalidInput = 1`, so a host error containing `Error(Contract, #1)` maps to that variant. Generated clients expose `try_*` methods that return the error to the test instead of panicking:

```rust
    let result = client.try_validate_input(&0);
    assert_eq!(result, Err(Ok(ContractError::InvalidInput)));
```

## Move ledger time without breaking the host

Tests that depend on timestamps or sequence numbers should change only those fields. The fuzz-testing example in [`examples/advanced/09-fuzz-testing`](https://github.com/Soroban-Cookbook/Soroban-Cookbook-/tree/main/examples/advanced/09-fuzz-testing) adjusts the ledger before invoking the contract:

```rust
        env.ledger().with_mut(|ledger_info| {
            ledger_info.timestamp = 12_345;
            ledger_info.sequence_number = 10;
        });
```

Avoid constructing a fresh `LedgerInfo` or copying a `protocol_version` from an older example just to move time forward. Under a current SDK and host, that mismatch can surface as `Error(Context, InternalError)` from an otherwise valid contract call.

## Next steps

- Check your Rust, WASM target, and CLI versions with the official [Setup guide](https://developers.stellar.org/docs/build/smart-contracts/getting-started/setup).
- For failures not listed here, continue with the [Troubleshooting Guide](../docs/troubleshooting.md).
- To write tests that distinguish mocked auth, failed auth, and contract errors, read the official [Unit Tests guide](https://developers.stellar.org/docs/build/guides/testing/unit-tests).
- For host and contract error codes across simulation and submission, see [Debugging Contract Errors](https://developers.stellar.org/docs/learn/fundamentals/contract-development/errors-and-debugging/debugging-errors).
