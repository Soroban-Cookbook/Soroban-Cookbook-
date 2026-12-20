# Ajo Template Contract

A rotating-savings ("ajo") pool template that is deployed per group by
`ajo_factory::AjoFactory`. Each instance records the contribution amount, the
maximum number of members, and the creator who initialized it.

## What It Demonstrates

- One-time `initialize` guarded by an `AlreadyInitialized` error
- `Address::require_auth()` on the creator before any state is written
- Instance storage for the small, fixed set of pool parameters
- A minimal `#[contracterror]` enum for custom errors

## Public API

| Function | Purpose |
| --- | --- |
| `initialize(amount, max_members, creator)` | Set the pool parameters once (creator must sign) |
| `get_creator()` | Read the creator address |
| `get_amount()` | Read the per-round contribution amount |

## Storage Layout

| Key | Storage type | Description |
| --- | --- | --- |
| `AjoDataKey::Amount` | instance | Contribution amount per round (`i128`) |
| `AjoDataKey::MaxMembers` | instance | Maximum number of pool members (`u32`) |
| `AjoDataKey::Creator` | instance | Address that initialized the pool |

## Errors

| Error | When |
| --- | --- |
| `AlreadyInitialized` | `initialize` called on an already-initialized instance |

## Build

```bash
cargo build -p ajo
```

## Test

```bash
cargo test -p ajo
```

## Things to Be Careful About

- The getters `expect("Not initialized")` and will panic on an uninitialized
  instance; in production return a `Result` with a `NotInitialized` error.
- `initialize` does not validate `amount` or `max_members`; add bounds checks
  before using this in a real pool.
- There is no membership, payout, or rotation logic here — this is only the
  parameter template deployed by the factory.
