# Prerequisites

This page helps you choose what to learn before following the examples. You do not need to master all Rust and Stellar concepts before writing a first contract.

## Rust Knowledge

For the introductory examples, recognize basic Rust syntax, functions, structs, enums, and pattern matching. These topics become essential as contracts grow:

- Ownership and borrowing: prevent data-lifetime mistakes.
- Traits: understand SDK abstractions and test utilities.
- `Result` and error handling: return recoverable contract errors.
- Iterators and collections: work with SDK `Vec` and `Map` values.

You can learn ownership, borrowing, traits, and `no_std` behavior while progressing through the examples. If unfamiliar syntax prevents you from reading a contract, begin with the [Rust Book](https://doc.rust-lang.org/book/) or Rustlings. Learn only enough to continue, then return to deeper topics.

## Blockchain Fundamentals

Before deploying, understand:

- Accounts and public/private key pairs.
- The source account of a transaction.
- Transactions, operations, sequence numbers, signatures, and fees.
- Test networks and test accounts.

The Cookbook does not repeat protocol documentation. Use the official [Stellar learning resources](https://developers.stellar.org/docs/learn) for the account model and [transactions overview](https://developers.stellar.org/docs/learn/fundamentals/transactions) for broader context.

## Required Tools

You need:

- A Rust toolchain managed with `rustup` and Cargo.
- A terminal for Cargo, Git, and Stellar CLI commands.
- Git to clone and update the repository.
- A code editor, preferably with Rust language support.

The repository pins Rust **1.96.0** in `rust-toolchain.toml` and `soroban-sdk` **30.0.0** in the workspace `Cargo.toml`. Install Rust with [rustup](https://rustup.rs/) rather than copying a hard-coded package version.

You will also need the Stellar CLI for build, deploy, invoke, and network workflows. The CLI package is named `stellar-cli`, and the command is `stellar`. Follow the current [Installation](./installation.md) and [Stellar CLI documentation](https://developers.stellar.org/docs/tools/cli) for compatible setup guidance. Verify compatibility by checking `stellar --version` and the SDK major used by the crate.

Use VS Code, RustRover, or another editor with `rust-analyzer`. Rust language support is strongly recommended but is not required to compile.

## Optional Tools

These tools help only in specific workflows:

- **Docker:** run a local network or development image. It is not required for unit tests or CLI sandbox workflows.
- **A Stellar wallet:** useful for account operations or viewing testnet activity, but not required to run the Rust examples.
- **jq:** format JSON in shell pipelines.
- **A testnet account:** needed only for deploying or submitting real testnet transactions.

The examples also run as local unit tests. A local test environment can validate contract logic before a network, wallet, or Docker installation.

## Self-Check

You can proceed if you can:

- [ ] Create a Rust function and struct, and read a simple `Result`.
- [ ] Open a terminal and run `rustc --version`, `cargo --version`, and `git --version`.
- [ ] Explain that a Stellar account has a public address and is controlled by a private key.
- [ ] Explain that a transaction contains operations and requires source-account authorization.
- [ ] Open the repository and choose a contract example.

If the Rust items are unfamiliar, review basic Rust first. If the account or transaction items are unfamiliar, read the linked Stellar fundamentals. If all items are checked, continue to [Installation](./installation.md) and then [Smart Contracts](../core-concepts/smart-contracts.md).

## Next Steps

- [Install the toolchain and CLI](./installation.md).
- [Set up the development environment](../guides/getting-started.md).
- Read [Smart Contracts](../core-concepts/smart-contracts.md) before writing or modifying a contract.
- Use [macOS Setup](../guides/macos-setup.md) if you need platform-specific guidance.
