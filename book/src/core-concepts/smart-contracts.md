# Smart Contracts

A Soroban smart contract is Rust code compiled to WebAssembly (WASM) and deployed to the Stellar network. The deployed contract is addressed by a contract ID, and an account or another contract invokes it through a transaction. The deployed code and the data it creates are different:

- **Contract code** is the WASM binary and its interface.
- **Contract state** is ledger data, such as balances or configuration, associated with a contract instance.

When a contract runs, the host environment provides deterministic access to ledger storage and approved host operations. It does not provide normal network, filesystem, clock, or random-number access. This isolation helps every node produce the same result.

## Rust Building Blocks

The repository pins `soroban-sdk` **30.0.0** and uses Rust 1.96.0. The main declarations used in a contract are:

- `#[contract]` marks a Rust struct as the contract entry point.
- `#[contractimpl]` exposes methods in an implementation block as callable contract functions.
- `#[contracttype]` makes a struct or enum usable as an SDK value in storage or function arguments.
- `Env` is the execution handle passed to contract code. It provides storage, events, authorization, cryptography, ledger data, and test facilities.

Contract crates use `no_std` on the WASM build target. They therefore use Soroban host types such as `Vec`, `Map`, `Bytes`, and `String` rather than assumptions from the Rust standard library.

The following excerpt is copied from the [Hello World example](https://github.com/Soroban-Cookbook/Soroban-Cookbook-/blob/main/examples/basics/01-hello-world/src/lib.rs):

```rust
use soroban_sdk::{contract, contractimpl, symbol_short, vec, Env, Symbol, Vec};

#[contract]
pub struct HelloContract;

#[contractimpl]
impl HelloContract {
    pub fn hello(env: Env, to: Symbol) -> Vec<Symbol> {
        vec![&env, symbol_short!("Hello"), to]
    }
}
```

`#[contract]` identifies `HelloContract`, while `#[contractimpl]` exposes `hello`. The function receives `Env` and returns a host-managed `Vec<Symbol>` containing `Hello` and the supplied name. The repository's more complete [Hello World guide](../examples/basics/01-hello-world.md) and [source tests](https://github.com/Soroban-Cookbook/Soroban-Cookbook-/blob/main/examples/basics/01-hello-world/src/test.rs) show the same contract in context.

## State and Identity

Contract state is separate from the contract WASM. The SDK provides instance, persistent, and temporary storage tiers. Instance storage is associated with the contract instance, persistent storage keeps an entry until it expires or is removed, and temporary storage has a limited lifetime. Ledger entries have time-to-live (TTL) values; contracts can extend TTLs so state remains available.

A contract can also emit events and call other contracts. Cross-contract calls occur within a transaction and can propagate state changes as one network operation. The contract should validate inputs and, when a caller or payer authorizes a state change, use SDK authorization APIs.

## How a Call Works

A developer first builds the Rust crate for the Soroban WASM target and deploys the resulting binary, receiving a contract ID. A client creates a transaction with an invocation operation, supplies function arguments, and signs or authorizes it according to the call.

Before submission, a client usually **simulates** the transaction through RPC. Simulation executes the call against ledger state to estimate resource usage, discover required authorization, and return ledger read/write information. It does not itself commit state. The client then adds any authorization and resource data, signs the transaction, and submits it. If validation or execution fails, network state is not committed. Read [Transactions](./transactions.md) for the full lifecycle.

Some functions read state without changing it. Others change storage or call sensitive APIs. In Rust, `address.require_auth()` asks the host to verify authorization for that address; transaction signatures and contract authorization entries are different inputs. Tests can use `testutils` rather than real signatures.

## Next Steps

- Understand the [transaction lifecycle](./transactions.md), simulation, resources, and fees.
- Browse the [Soroban SDK reference](../api-reference/soroban-sdk.md) for modules and types.
- Try the [Hello World tutorial](../examples/basics/01-hello-world.md), storage examples, or the official [Stellar smart-contract documentation](https://developers.stellar.org/docs/build/smart-contracts).
