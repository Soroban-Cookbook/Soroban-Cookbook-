# Constant Product AMM

A Soroban implementation of a Uniswap V2-style constant product automated market maker.

## Features

- `x * y = k` invariant
- Add and remove liquidity in proportion to the current pool reserves
- Swap with price impact and a 0.3% fee
- Internal LP token minting, burning, and balance tracking
- `MINIMUM_LIQUIDITY` (1000) LP shares locked forever on the first deposit
- One reentrancy mutex shared by `add_liquidity`, `remove_liquidity`, and `swap`,
  held across authorization, reserve reads, and every transfer
- Checks-effects-interactions ordering: LP accounting is finalized before the
  token transfers run

## Contracts

- `initialize(token_x: Address, token_y: Address)` — configure the pair once
- `add_liquidity(provider: Address, amount_x: i128, amount_y: i128)` — returns the LP shares minted to `provider`
- `remove_liquidity(provider: Address, lp_amount: i128)`
- `swap(trader: Address, sell_token: Address, sell_amount: i128, min_buy_amount: i128)`
- `lp_balance(provider: Address)` — check LP token shares
- `total_supply()` — total LP token supply, including the locked minimum

## Minimum liquidity lock

The first deposit mints `sqrt(amount_x * amount_y)` shares in total, but the
provider only receives `sqrt(amount_x * amount_y) - MINIMUM_LIQUIDITY`. The
`MINIMUM_LIQUIDITY` (1000) shares that remain are added to `total_supply()` and
credited to no account, so nobody can ever redeem them. A first deposit with
`sqrt(amount_x * amount_y) <= MINIMUM_LIQUIDITY` is rejected with
`AmmError::InvalidAmount`.

This closes the first-LP donation attack. Without the lock, a provider could
deposit 1 unit of each token and own the whole 1-share supply, then donate
tokens straight to the contract to make one share worth a large amount. Later
depositors would round down to a tiny number of shares and the first provider
would collect the difference. With the lock, the supply never drops below
`MINIMUM_LIQUIDITY`, so a donation mostly lands behind shares nobody can claim
and the attacker cannot get it back.

## Reentrancy and token assumptions

Every reserve-changing entry point (`add_liquidity`, `remove_liquidity`, and
`swap`) acquires the same mutex (`DataKey::Entered`, kept in temporary storage)
before authorization or any token call, including `balance`. It holds the mutex
through every token transfer. An already-held mutex returns `AmmError::Reentrancy`
without reading reserves or moving tokens. The scoped `AmmGuard` releases the
mutex on successful and error returns; if a token call traps, Soroban rolls back
the invocation, including the mutex and token changes.

The mutex lives in temporary storage rather than instance storage. A lock is only
meaningful for the duration of a single call tree, so it never needs to survive
the transaction or be committed to ledger state, and temporary entries are the
cheapest place to hold such transaction-scoped flags.

`add_liquidity` follows checks-effects-interactions. The amount, ratio, share,
and overflow checks all run first, then the LP mint is applied, and only then
are the two token transfers sent. The LP supply and the provider's LP balance
are therefore already consistent when the token code runs, so a token that
inspects the AMM mid-transfer cannot observe half-applied accounting. The same
ordering is used by `remove_liquidity`, where the LP burn happens before the
payout transfers. If a transfer fails, Soroban rolls the whole invocation back,
including the mint or burn.

Soroban's host currently [disallows contract reentrancy](https://stellar.org/blog/developers/soroban-the-smart-contract-platform-designed-for-developers),
including a token calling back into an active AMM. The mutex makes the intended
critical section explicit as a defensive teaching pattern. Callback tests
exercise the host rejection; separate active-lock tests exercise the AMM's
own `Reentrancy` error.

If the mutex is omitted when adapting this example to an environment that permits
callbacks, a hookable token can re-enter between the reserve reads and transfers.
A nested swap can then price against intermediate reserves, and a nested
`add_liquidity` can mint LP shares against a supply that does not yet match the
reserves. Both violate the pool's accounting assumptions. Do not copy that
unguarded ordering into such a runtime. The guard pattern to copy is
[Advanced Reentrancy Protection](../../advanced/15-reentrancy-guard/)
(`examples/advanced/15-reentrancy-guard`, formerly referenced as
`examples/advanced/05-reentrancy-guard`). For a port that allows reentrancy,
keep one shared lock across all reserve-changing entry points, including
`add_liquidity` and `remove_liquidity`, keep the state changes ahead of the
external calls, and review reads of intermediate state.

This is an educational example, not a production-ready AMM. A mutex does not make
arbitrary token extensions safe: dishonest balances, transfer fees, rebasing,
or other token-side effects can still invalidate the pricing assumptions. Use
reviewed tokens with standard transfer semantics and audit all external-call
boundaries before deployment.

## Build

```bash
# From this directory
cargo build --target wasm32-unknown-unknown --release

# From the repository root
cargo build -p constant-product-amm --target wasm32-unknown-unknown --release
```

## Test

```bash
# From this directory
cargo test

# From the repository root
cargo test -p constant-product-amm
```
