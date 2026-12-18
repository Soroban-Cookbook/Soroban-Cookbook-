# Tokens

Soroban implements a fungible token standard called **SEP-41**. It is modelled closely on the ERC-20 interface but adapted to Stellar's authorization model and storage tiers.

---

## The SEP-41 Interface

A SEP-41-compliant token must expose the following functions:

| Function | Description |
|----------|-------------|
| `name() -> String` | Human-readable token name. |
| `symbol() -> String` | Ticker symbol. |
| `decimals() -> u32` | Number of decimal places (immutable after initialization). |
| `total_supply() -> i128` | Total tokens in circulation. |
| `balance(id: Address) -> i128` | Token balance of `id`. |
| `allowance(from: Address, spender: Address) -> i128` | Approved spending limit. |
| `transfer(from: Address, to: Address, amount: i128)` | Move tokens. |
| `transfer_from(spender: Address, from: Address, to: Address, amount: i128)` | Move tokens on behalf of `from`. |
| `approve(from: Address, spender: Address, amount: i128, expiration_ledger: u32)` | Grant a spending allowance. |
| `mint(to: Address, amount: i128)` | Create new tokens (admin only). |
| `burn(from: Address, amount: i128)` | Destroy tokens. |
| `burn_from(spender: Address, from: Address, amount: i128)` | Burn tokens on behalf of `from`. |

---

## Storage Layout

Good token contracts keep balances in `persistent` storage, not `instance` storage:

```rust
use soroban_sdk::{contracttype, Address};

#[contracttype]
pub enum DataKey {
    Balance(Address),
    Allowance(Address, Address),  // (owner, spender)
    Admin,
    TotalSupply,
}
```

**Why persistent, not instance?**  
Instance storage is loaded on every contract call. Storing a `Balance(Address)` map there would force every transaction to pay I/O for all balances. Each `persistent` entry is an independent ledger entry — only the ones accessed in a given call are loaded.

---

## Decimals Are Immutable

Changing `decimals` after tokens are in circulation silently reinterprets every stored balance. Set it once at initialization and never provide an update path:

```rust
pub fn decimals(env: Env) -> u32 {
    env.storage()
        .instance()
        .get(&DataKey::Decimals)
        .unwrap_or(7)
}
```

---

## Transfer with Authorization

Every transfer must require auth from the sender:

```rust
pub fn transfer(env: Env, from: Address, to: Address, amount: i128) {
    from.require_auth();

    let from_balance = get_balance(&env, &from);
    if from_balance < amount {
        panic!("insufficient balance");
    }
    set_balance(&env, &from, from_balance - amount);

    let to_balance = get_balance(&env, &to);
    set_balance(&env, &to, to_balance + amount);

    // Emit a Transfer event for indexers.
    env.events().publish(
        (symbol_short!("transfer"), from.clone(), to.clone()),
        amount,
    );
}
```

---

## TTL and Balance Expiry

`persistent` storage entries have a time-to-live (TTL). If a user's balance entry expires, it is gone — equivalent to a zero balance from the contract's perspective. Extend TTLs when writing a balance:

```rust
fn set_balance(env: &Env, addr: &Address, amount: i128) {
    env.storage().persistent().set(&DataKey::Balance(addr.clone()), &amount);
    env.storage().persistent().extend_ttl(
        &DataKey::Balance(addr.clone()),
        BALANCE_LIFETIME_THRESHOLD,
        BALANCE_EXTEND_AMOUNT,
    );
}
```

---

## Examples in This Cookbook

| Example | What it covers |
|---------|----------------|
| [01 · SEP-41 Token](../examples/tokens/01-sep41-token.md) | Full SEP-41 implementation |
| [02 · SEP-41 Extensions](../examples/tokens/02-sep41-extensions.md) | Mint cap, pause, max supply |
| [04 · Mint / Burn](../examples/tokens/04-mint-burn.md) | Admin-controlled minting and burning |
| [05 · Allowance Pattern](../examples/tokens/05-allowance-pattern.md) | Spending approvals |
| [07 · Token Metadata](../examples/tokens/07-token-metadata.md) | name, symbol, decimals, URI |

For patterns and architectural guidance, see the [Token Patterns Guide](../../docs/nft-patterns.md) and the [Token Security Checklist](../../docs/token-security-checklist.md).
