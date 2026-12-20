# Lending Pool

A basic Soroban smart contract implementing a lending pool.

## Features

- Deposit/withdraw assets
- Borrow/repay assets
- Interest rate model (with kink)
- Utilization tracking
- Borrow limit (80% of deposit)
- Per-user positions in persistent storage
- TTL extension on every stateful call

## Scope and Simplifications

This example is intentionally minimal and educational. Be aware of what it does
**not** do before using it as a reference:

- **No interest accrual.** `get_borrow_rate()` and the kink model are *query
  only*: borrowing does not accrue or collect interest over time, and repayments
  return exactly the principal borrowed. A production pool would index interest
  per second and charge it on repayment.
- **Hard-coded 80% borrow limit.** The borrow cap is `deposit * 80 / 100`
  (see `max_borrow()`), not a configurable or per-asset parameter.
- **Single asset, no oracle.** The pool holds one SEP-41 token; there is no
  price feed, no collateral, and no liquidation — see
  [`04-collateralized-lending`](../04-collateralized-lending/) for collateralized
  borrowing and [`advanced/03-oracle-pattern`](../../advanced/03-oracle-pattern/)
  for price feeds.
- **No liquidation.** Positions that go underwater cannot be closed by third
  parties; only the borrower can repay or withdraw.

## Storage Design

Each user's `Position` is stored **individually** under
`DataKey::Position(Address)` in *persistent* storage:

```rust
env.storage().persistent().set(&DataKey::Position(user.clone()), &position);
```

This is deliberate: one entry per user means a user's position can be loaded,
updated, and TTL-extended in isolation, instead of reading and rewriting a
shared `Map<Address, Position>` on every call (which grows unboundedly and
forces every user to pay for one user's write). Zero-balance positions are kept
as a small `Position` record rather than deleted, so history survives; a
production system might remove fully-closed entries to reclaim rent.

## TTL Extension

Every stateful entry point extends the instance TTL, and write paths (plus
guarded reads of known-existing positions) extend the position key's TTL, using
the shared helpers in `soroban-validation` (`extend_instance` /`extend_persistent`,
threshold ~1 day, extended to ~7 days). Without this, persistent entries can
lapse and become archived while a user still has funds in the pool.

## Usage

### Initialize

```rust
client.initialize(&token, &base_rate, &kink_rate, &kink_utilization);
```

`token` is the SEP-41 asset the pool holds. Deposits and repayments transfer
`token` from the user into the pool contract; withdrawals and borrows transfer
it back out.

### Deposit

```rust
client.deposit(&user, &amount);
```

### Withdraw

```rust
client.withdraw(&user, &amount);
```

### Borrow

```rust
client.borrow(&user, &amount);
```

### Repay

```rust
client.repay(&user, &amount);
```

### Get Utilization

```rust
let utilization = client.get_utilization();
```

### Get Borrow Rate

```rust
let rate = client.get_borrow_rate();
```

### Get User Position

```rust
let position = client.get_user_position(&user);
```
