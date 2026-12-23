# Core Concepts

This section explains the mental model behind Soroban contracts, transactions, and tokens on Stellar. Rather than listing API calls, these pages describe how the host executes a contract, how a transaction carries an invocation and its authorization, and how SEP-41 tokens model balances and allowances. Read these pages before exploring the examples so the patterns and error messages in the rest of the cookbook make sense. Each page links to the relevant reference documentation when you need the exact API details.

## Pages in this section

- [Smart Contracts](./smart-contracts.md) — How Rust contracts compile to WASM and execute inside Stellar's deterministic host.
- [Transactions](./transactions.md) — How transactions wrap contract invocations, authorization, fees, and ledger footprints.
- [Tokens](./tokens.md) — The SEP-41 fungible token interface and how Stellar's authorization model shapes token behavior.
