# Collateralized Lending

A Soroban smart contract implementing collateralized lending with comprehensive liquidation features.

## Features

- Collateral deposit/withdrawal
- Borrowing with LTV ratio
- Per-token collateral risk profiles (basis-point LTV and liquidation thresholds)
- Repayment
- Partial liquidations
- Liquidation incentive
- Emergency liquidations
- Emergency pause
- Health factor calculation
- Per-user positions in persistent storage
- Input validation on initialization
- TTL extension on every stateful call

## Scope and Simplifications

This example is intentionally educational. Know its limits before reusing it:

- **No oracle price feed.** Collateral is valued 1:1 against the loan asset:
  1 unit of `collateral_token` backs `ltv_ratio`% of 1 unit of `loan_token`.
  Real lending needs a price oracle — see
  [`advanced/03-oracle-pattern`](../../advanced/03-oracle-pattern/) — plus
  decimals handling and liquidation thresholds tuned per asset.
- **No interest accrual.** `borrow`/`repay` move principal only; debt never
  grows over time. A production contract accrues interest per second.
- **Simplified liquidation.** Liquidations are permissionless but there is no
  liquidation *bonus* auction, no bad-debt socialization, and no
  health-factor-based partial-liquidation sizing beyond the fixed
  `partial_liquidation_ratio`.
- **Initialization validation.** `initialize` rejects out-of-range ratios
  (`ltv_ratio` 0..=100, `liquidation_threshold` 1..=100,
  `liquidation_incentive` 0..=100, `partial_liquidation_ratio` 1..=100) with a
  panic, since a negative or >100% ratio would corrupt liquidations.

## Storage Design

Each user's `Position` (collateral + debt) is stored **individually** under
`DataKey::Position(Address)` in *persistent* storage, via the
`load_position`/`save_position`/`remove_position` helpers. A shared
`Map<Address, Position>` was deliberately avoided: per-user keys let the
contract load, update, and TTL-extend one user's position without reading or
rewriting every other user's entry, and fully-closed positions are removed to
reclaim storage rent.

## TTL Extension

Every stateful entry point extends the instance TTL; writes and guarded reads
of known-existing positions extend the position key's TTL, using the shared
`soroban-validation::ttl` helpers (threshold ~1 day, extended to ~7 days).
Persistent entries that are never extended can be archived by the network while
a user still has collateral in the contract.

## Usage

### Initialize

```rust
client.initialize(&admin, &collateral_token, &loan_token, &ltv_ratio, &liquidation_threshold, &liquidation_incentive, &partial_liquidation_ratio);
```

Both tokens are SEP-41 assets. `deposit_collateral`/`withdraw_collateral` move
`collateral_token` into and out of the contract; `borrow`/`repay` move
`loan_token`. A liquidator pays the repaid debt in `loan_token`, and the seized
collateral is credited to their position (withdrawable via
`withdraw_collateral`). The contract must hold `loan_token` liquidity to lend.

### Per-Token Risk Config

```rust
client.set_collateral_config(&admin, &collateral_token, &CollateralConfig {
    ltv_bps: 9_000, // 90% LTV for stablecoin-like collateral
    liquidation_threshold_bps: 9_500,
});
let config = client.get_collateral_config(&collateral_token);
```

`borrow`, `withdraw_collateral`, `liquidate` and `get_health_factor` read the
config for the collateral token. Tokens without an explicit config fall back to
the global `ltv_ratio` / `liquidation_threshold` set at initialization.

### Deposit Collateral

```rust
client.deposit_collateral(&user, &amount);
```

### Withdraw Collateral

```rust
client.withdraw_collateral(&user, &amount);
```

### Borrow

```rust
client.borrow(&user, &amount);
```

### Repay

```rust
client.repay(&user, &amount);
```

### Liquidate

```rust
client.liquidate(&liquidator, &borrower, &repay_amount);
```

### Emergency Pause

```rust
client.set_emergency_pause(&admin, &paused);
```

### Emergency Liquidate

```rust
client.emergency_liquidate(&admin, &borrower);
```

