# Reward Token

A token contract with a **multi-pool reward distribution** system. The admin
creates reward pools, each with an independent `rate_per_token`, and token
holders accumulate proportional rewards that they can claim at any time.

## What It Demonstrates

- Multiple independent reward pools, each with its own rate and reserve
- A `RewardCredit` bookkeeping key so claimed rewards stay spendable but do not
  earn further rewards
- `claimable_rewards` as a pure view and `claim_rewards` as the authorized claim
- Admin-only `create_pool` / `deposit_to_pool` with `require_auth()`
- Checked arithmetic and a `#[contracterror]` enum for every failure path
- Event emission for transfers, pool creation, deposits, and claims

## Reward Formula

```text
earning   = balance - reward_credit
claimable = (earning * rate_per_token / 1_000_000) - already_claimed
```

`rate_per_token` is scaled by `1_000_000`, so a rate of `1_000_000` means 1:1
reward per token held.

## Public API

| Function | Purpose |
| --- | --- |
| `initialize(admin, name, symbol, decimals, initial_supply)` | Seed metadata and the admin's opening balance |
| `mint(to, amount)` | Admin-only issuance |
| `burn(from, amount)` | Burn from the caller's own balance |
| `transfer(from, to, amount)` | Move tokens |
| `balance(user)` | Read an account balance |
| `total_supply()` | Read the total supply |
| `admin()` | Read the configured admin address |
| `create_pool(rate_per_token)` | Admin-only: create a pool, returns its id |
| `deposit_to_pool(pool_id, amount)` | Admin-only: fund a pool's reward reserve |
| `pool_info(pool_id)` | Read a pool's metadata |
| `claimable_rewards(user, pool_id)` | View the rewards a user can claim now |
| `claim_rewards(user, pool_id)` | Claim rewards (user must sign) |

## Storage Layout

| Key | Storage type | Description |
| --- | --- | --- |
| `DataKey::Admin` | instance | Contract administrator |
| `DataKey::Name` | instance | Token name |
| `DataKey::Symbol` | instance | Token symbol |
| `DataKey::Decimals` | instance | Token decimals |
| `DataKey::PoolCount` | instance | Number of reward pools created |
| `DataKey::TotalSupply` | instance | Total token supply |
| `DataKey::Pool(id)` | instance | `RewardPool` metadata |
| `DataKey::Balance(addr)` | persistent | Per-account token balance |
| `DataKey::Claimed(addr, pool)` | persistent | Lifetime rewards claimed by user |
| `DataKey::RewardCredit(addr)` | persistent | Rewards already paid into the balance |

## Errors

| Error | When |
| --- | --- |
| `AlreadyInitialized` | `initialize` called twice |
| `NotInitialized` | Any call before `initialize` |
| `Unauthorized` | Non-admin calls an admin-only entry point |
| `InvalidAmount` | Non-positive amount or rate |
| `InsufficientBalance` | Transfer/burn exceeds balance, or pool reserve is short |
| `ArithmeticOverflow` | A balance, supply, or reward update would overflow `i128` |
| `PoolNotFound` | Unknown `pool_id` |
| `NothingToClaim` | `claim_rewards` with a zero claimable amount |

## Build

```bash
cargo build -p reward-token
```

## Test

```bash
cargo test -p reward-token
```

## Things to Be Careful About

- Rewards are computed from the *current* balance, not a time-weighted or
  snapshotted balance, so moving tokens between accounts changes who earns.
- `deposit_to_pool` funds the reserve from the admin's own balance; there is no
  separate treasury or streaming of rewards over time.
- Pool metadata lives in instance storage, which grows with the number of
  pools — move `Pool(id)` to persistent storage if you expect many pools.
