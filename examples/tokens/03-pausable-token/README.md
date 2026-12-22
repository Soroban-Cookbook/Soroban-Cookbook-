# Pausable Token

A SEP-41-style token with an admin-controlled **pause switch**. While paused,
every balance-moving entry point (`transfer`, `approve`, `transfer_from`,
`mint`, `burn`) returns `ContractPaused`, which is the standard emergency stop
for bridges, exchanges, and regulated assets.

## What It Demonstrates

- `pause()` / `unpause()` restricted to the admin via `require_auth()`
- A `Paused` flag checked by every state-changing entry point
- `AlreadyInState` errors when pausing an already-paused token (and vice versa)
- Allowance-based delegated transfers with `approve` / `transfer_from`
- Admin-only `mint` and self-service `burn` with checked arithmetic
- Event emission for `transfer`, `approve`, `pause`, and `unpause`

## Public API

| Function | Purpose |
| --- | --- |
| `initialize(admin, name, symbol, decimals, initial_supply)` | Seed metadata and the admin's opening balance |
| `transfer(from, to, amount)` | Move tokens (blocked while paused) |
| `approve(owner, spender, amount)` | Set a spender allowance |
| `transfer_from(spender, owner, to, amount)` | Spend from an owner's allowance |
| `balance(user)` | Read an account balance |
| `allowance(owner, spender)` | Read a spender allowance |
| `total_supply()` | Read the total supply |
| `name()` / `symbol()` / `decimals()` / `admin()` | Read token metadata |
| `mint(admin, to, amount)` | Admin-only issuance |
| `burn(owner, amount)` | Burn from the caller's own balance |
| `pause()` / `unpause()` | Admin-only emergency stop / resume |

## Storage Layout

| Key | Storage type | Description |
| --- | --- | --- |
| `DataKey::Admin` | instance | Contract administrator |
| `DataKey::TotalSupply` | instance | Total token supply |
| `DataKey::Name` | instance | Token name |
| `DataKey::Symbol` | instance | Token symbol |
| `DataKey::Decimals` | instance | Token decimals |
| `DataKey::Paused` | instance | Pause flag (`bool`) |
| `DataKey::Balance(addr)` | persistent | Per-account balance |
| `DataKey::Allowance(owner, spender)` | persistent | Delegated spending allowance |

## Errors

| Error | When |
| --- | --- |
| `AlreadyInitialized` | `initialize` called twice |
| `NotInitialized` | Any call before `initialize` |
| `Unauthorized` | Non-admin calls `mint` |
| `InsufficientBalance` | Transfer/burn exceeds the balance |
| `InvalidAmount` | Negative or zero amount where a positive one is required |
| `ArithmeticOverflow` | A balance or supply update would overflow `i128` |
| `AllowanceExceeded` | `transfer_from` exceeds the allowance |
| `ContractPaused` | Any state-changing call while paused |
| `AlreadyInState` | `pause` when paused, or `unpause` when not paused |

## Build

```bash
cargo build -p pausable-token
```

## Test

```bash
cargo test -p pausable-token
```

## Things to Be Careful About

- Pausing blocks `approve` too, so integrators cannot stage approvals during an
  incident; decide deliberately whether that is what you want.
- Allowances here have no expiration timestamp — see
  `examples/tokens/05-allowance-pattern` for the SEP-41 expiry convention.
- `burn` is self-service only; there is no admin clawback path.
