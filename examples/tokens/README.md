# Token Examples

This category contains examples related to fungible tokens, including implementations of Stellar-native standards and common token-related patterns.

## What's Inside?

- **Token standards**: SEP-41 base token ([`01-sep41-token`](./01-sep41-token/)), optional extensions ([`02-sep41-extensions`](./02-sep41-extensions/)), metadata ([`07-token-metadata`](./07-token-metadata/)) and compliance-style authorization ([`11-authorized-token`](./11-authorized-token/)).
- **Supply and spending**: minting strategies, mint/burn, [allowances](./05-allowance-pattern/) and [wrapping](./06-token-wrapper/).
- **Access control**: pausing ([`03-pausable-token`](./03-pausable-token/), [`10-pausable-permissions`](./10-pausable-permissions/)) and multi-sig ([`10-custom-token`](./10-custom-token/)).
- **Distribution**: vesting ([`01-vesting-management`](./01-vesting-management/), [`05-vesting`](./05-vesting/)), [rewards](./06-reward-token/) and [token locks](./token-lock/).
- **Snapshots and optimization**: [snapshot token](./04-snapshot-token/), [automatic snapshot triggers](./10-automatic-snapshot-triggers/), and the optimization examples ([`03-optimized-operations`](./03-optimized-operations/), [`09-optimized-token-ops`](./09-optimized-token-ops/)).
- **Portfolio tooling**: the [multi-token balance manager](./08-multi-token-balance-manager/).

## Examples

- [`01-sep41-token`](./01-sep41-token/): A minimal SEP-41-compliant fungible token contract.
- [`01-vesting-management`](./01-vesting-management/): A token vesting contract with cliffs, multi-beneficiary support and revocation.
- [`02-minting-strategies`](./02-minting-strategies/): A token showing fixed-cap, unlimited and scheduled issuance patterns.
- [`02-sep41-extensions`](./02-sep41-extensions/): Optional SEP-41 extensions: permit (off-chain approval), batch transfer and batch approve.
- [`03-optimized-operations`](./03-optimized-operations/): Standard vs optimized token operations with benchmarks (see also 09-optimized-token-ops).
- [`03-pausable-token`](./03-pausable-token/): A token whose admin can pause and unpause transfers.
- [`04-mint-burn`](./04-mint-burn/): Admin-controlled minting and user burn flows with optional supply cap.
- [`04-snapshot-token`](./04-snapshot-token/): A fungible token with balance snapshots for historical and governance voting-power queries.
- [`05-allowance-pattern`](./05-allowance-pattern/): Delegated spending with `approve`/`transfer_from`, expiration ledgers and revocation.
- [`05-vesting`](./05-vesting/): A token vesting schedule contract that releases tokens to a beneficiary over time.
- [`06-reward-token`](./06-reward-token/): A token with multiple independent reward pools; holders earn proportional rewards and claim on demand.
- [`06-token-wrapper`](./06-token-wrapper/): A 1:1 wrapper around an existing SEP-41 token with `wrap`/`unwrap`, backing checks and invariant tests.
- [`07-token-metadata`](./07-token-metadata/): A token with full SEP-41 metadata (name, symbol, decimals, URI) and admin-governed updates.
- [`08-multi-token-balance-manager`](./08-multi-token-balance-manager/): A registry for multiple token contracts with batched balance reads and batched transfers.
- [`09-optimized-token-ops`](./09-optimized-token-ops/): Batched transfers and storage-layout optimization, comparing a naive loop with an optimized version.
- [`10-automatic-snapshot-triggers`](./10-automatic-snapshot-triggers/): Time-based and event-based balance snapshots with pruning.
- [`10-custom-token`](./10-custom-token/): A SEP-41 token integrating multi-sig access control and pause mechanisms.
- [`10-pausable-permissions`](./10-pausable-permissions/): A permission system for pausing: pauser role, multi-sig pause and time-limited pause.
- [`11-authorized-token`](./11-authorized-token/): A SEP-41 token with the compliance-style `authorized` flag: admin freeze/unfreeze per address.
- [`token-lock`](./token-lock/): A time-based token lock ledger that tracks locked amounts per user.

The snapshot-trigger pattern is implemented across domains: [`defi/14-automatic-snapshot-triggers`](../defi/14-automatic-snapshot-triggers/), [`governance/11-automatic-snapshot-triggers`](../governance/11-automatic-snapshot-triggers/) and [`nfts/05-automatic-snapshot-triggers`](../nfts/05-automatic-snapshot-triggers/). All share the same time-based and event-based mechanics; only the domain-specific logic differs.

## Patterns Guide

Before reaching for a specific token example, prefer the consolidated
[Token Patterns](../../docs/token-patterns.md) guide — it synthesizes metadata,
mint/burn, wrapping, storage layout, access control, and event decisions with
concrete do/don't guidance.
