# Token Examples

This category contains examples related to fungible tokens, including implementations of Stellar-native standards and common token-related patterns.

## What's Inside?

- **Token Standards**: Implementations of official Stellar token standards like SEP-41.
- **[Mint/Burn Token](./04-mint-burn/)**: Admin-controlled minting and user burn flows with supply cap handling.
- **[Allowance Pattern](./05-allowance-pattern/)**: Delegated spending with `approve`/`transfer_from`, allowance queries, expiration ledgers, and revocation.
- **[Token Wrapper](./06-token-wrapper/)**: A 1:1 wrapper around an existing token with deposit, withdraw, backing checks, and invariant tests.
- **[Snapshot Token](./04-snapshot-token/)**: A fungible token with balance snapshot support for historical/governance voting-power queries.
- **[Token Optimization](./09-optimized-token-ops/)**: Batched transfer and storage-layout optimization patterns with before/after benchmarks.
- **[Multi-Token Balance Manager](./08-multi-token-balance-manager/)**: A registry for multiple token contracts with batched balance reads and batched transfers.
- **Distribution Patterns**: Vesting schedules such as [Vesting Management](./01-vesting-management/) and [Token Vesting](./05-vesting/), plus time-based locks in [token-lock](./token-lock/).

## Examples

- [`01-sep41-token`](./01-sep41-token/): A minimal SEP-41-compliant fungible token contract.
- [`01-vesting-management`](./01-vesting-management/): A secure, production-grade token vesting contract with multi-beneficiary support and revocation capabilities.
- [`02-minting-strategies`](./02-minting-strategies/): A token contract showing fixed cap, unlimited, and scheduled issuance patterns.
- [`02-sep41-extensions`](./02-sep41-extensions/): Optional extensions to a standard SEP-41 token contract: permit (off-chain approval), batch transfer, and batch approve.
- [`03-optimized-operations`](./03-optimized-operations/): Practical optimization techniques for token operations, with side-by-side implementations of standard and optimized patterns and benchmarks showing cost reductions.
- [`03-pausable-token`](./03-pausable-token/): A SEP-41 token with admin-controlled pause/unpause; transfers and approvals are refused while paused.
- [`04-mint-burn`](./04-mint-burn/): A minimal mint/burn token example with strict authorization, total supply tracking, and optional supply cap enforcement.
- [`04-snapshot-token`](./04-snapshot-token/): A fungible token contract with balance snapshot support for historical balance queries.
- [`05-allowance-pattern`](./05-allowance-pattern/): The standard delegated-spending pattern: an owner approves a spender to move a bounded amount of their tokens, with allowance queries, decrement, expiration, and revocation.
- [`05-vesting`](./05-vesting/): A complete token vesting example demonstrating how to implement a secure token vesting schedule using Soroban smart contracts.
- [`06-reward-token`](./06-reward-token/): A token contract with a multi-pool reward distribution system; holders accumulate proportional rewards and can claim them at any time.
- [`06-token-wrapper`](./06-token-wrapper/): A composable wrapper around an existing SEP-41 token that issues 1:1 internal shares on deposit.
- [`07-token-metadata`](./07-token-metadata/): A token with full SEP-41 metadata support (name, symbol, decimals, URI) with admin-governed updates.
- [`08-multi-token-balance-manager`](./08-multi-token-balance-manager/): A reusable registry contract for wallets, vaults, and portfolio-style contracts that batch balance reads and transfers across many token contracts.
- [`09-optimized-token-ops`](./09-optimized-token-ops/): Practical gas savings for token transfers by comparing a naive per-recipient loop with an optimized batched implementation.
- [`10-automatic-snapshot-triggers`](./10-automatic-snapshot-triggers/): Time-based & event-based balance snapshots with pruning.
  - **Cross-domain pattern:** The same snapshot-trigger pattern is implemented across domains: [`defi/14-automatic-snapshot-triggers`](../defi/14-automatic-snapshot-triggers/), [`governance/11-automatic-snapshot-triggers`](../governance/11-automatic-snapshot-triggers/), [`nfts/05-automatic-snapshot-triggers`](../nfts/05-automatic-snapshot-triggers/). All implement the same time-based and event-based snapshot mechanics; only the domain-specific logic differs.
- [`10-custom-token`](./10-custom-token/): A fully SEP-41 compliant custom token that integrates multi-sig access control and pause mechanisms on top of the standard token interface.
- [`10-pausable-permissions`](./10-pausable-permissions/): A permission system for pausing — pauser role, multi-sig pause, and time-limited pause.
- [`11-authorized-token`](./11-authorized-token/): A SEP-41 token with the compliance-style `authorized` flag — admin freeze/unfreeze per address, authorization checks on transfers, and `authorize` events, mirroring native Stellar asset authorization.
- [`token-lock`](./token-lock/): A time-based token lock ledger.

## Patterns Guide

Before reaching for a specific token example, prefer the consolidated
[Token Patterns](../../docs/token-patterns.md) guide — it synthesizes metadata,
mint/burn, wrapping, storage layout, access control, and event decisions with
concrete do/don't guidance.
