# Tokens

A token on Stellar is either a **classic Stellar asset** accessed from contracts through its Stellar Asset Contract (SAC), or a **contract token** written in Rust for Soroban. The older term "custom token" is now deprecated. Both kinds can implement the same fungible-token interface, so contracts can often accept either one without special cases.

## Classic assets and the Stellar Asset Contract

Classic assets are issued by Stellar accounts and held in trustlines or account balances; XLM is the native asset. Every classic asset, including XLM, has a corresponding **Stellar Asset Contract** instance, and anyone can deploy its reserved instance. The SAC is part of the protocol, not a wrapper: assets moved through it are the same classic asset, using account or trustline balances for Stellar accounts and contract-data entries for contract addresses.

The SAC implements CAP-46-6 and the SEP-41 token interface. It also exposes administrative functions such as `mint`, `clawback`, `set_authorized`, `set_admin`, and `trust`. The asset issuer starts as administrator; XLM has no administrator. Use `token::Client` for the common token interface and `token::StellarAssetClient` for SAC administration. The official [Stellar Asset Contract documentation](https://developers.stellar.org/docs/tokens/stellar-asset-contract) explains deployment, trustlines, authorization flags, and error codes.

## The SEP-41 interface

[SEP-41](https://github.com/stellar/stellar-protocol/blob/master/ecosystem/sep-0041.md) defines the interoperable fungible-token interface. Its required functions are:

| Purpose | Functions |
| --- | --- |
| Queries | `balance`, `allowance`, `decimals`, `name`, `symbol` |
| State changes | `approve`, `transfer`, `transfer_from`, `burn`, `burn_from` |

`approve` sets a spender's allowance and its expiry (`live_until_ledger`); an expired allowance must read as zero. `transfer` authorizes `from`, while `transfer_from` and `burn_from` authorize `spender` and consume the owner's allowance. Functions such as `mint` and `total_supply` are allowed extensions, not mandatory SEP-41 functions. Emit the standard event topics so wallets and indexers can track transfers, approvals, burns, mints, and clawbacks. The official [token interface reference](https://developers.stellar.org/docs/tokens/token-interface) links the Rust trait and event formats.

The [SEP-41 Token example](../examples/tokens/01-sep41-token.md) starts with transfers, approvals, metadata, and admin mint/burn. Its core pattern is small:

```rust
pub fn transfer(env: Env, from: Address, to: Address, amount: i128) -> Result<(), TokenError> {
    from.require_auth();
```

The sender authorizes the call; the implementation then validates balances and writes each holder's new balance in persistent storage:

```rust
env.storage()
    .persistent()
    .set(&DataKey::Balance(from.clone()), &(from_balance - amount));
```

Persistent entries are independent ledger entries with their own TTL, which is why balances belong there rather than in the contract's instance storage.

## SAC or contract token?

Choose the **SAC** when the token represents an issued Stellar asset. It automatically shares balances with classic Stellar accounts, wallets, exchanges, and existing trustlines, and its admin tools cover minting, clawbacks, and authorization flags. You do not need to write or audit a token contract to use it.

Write or deploy a **contract token** when the token needs contract-defined behavior beyond classic issuance flags: custom mint schedules, roles, pausing, governance hooks, unusual supply rules, or a fresh token with no classic issuer. Contract tokens take on all compatibility, storage, and security work themselves. If you only need extra logic around an existing asset, wrap or compose with its SAC instead of creating a competing token; the [Token Wrapper example](../examples/tokens/06-token-wrapper.md) shows a 1:1 wrapper that holds an underlying SEP-41 token and enforces its backing invariant.

## Examples

Start in [`examples/tokens/`](https://github.com/Soroban-Cookbook/Soroban-Cookbook-/tree/main/examples/tokens), especially [01-sep41-token](../examples/tokens/01-sep41-token.md). Related examples include [05-allowance-pattern](../examples/tokens/05-allowance-pattern.md) for approvals, expiry, and revocation; [06-token-wrapper](../examples/tokens/06-token-wrapper.md) for wrapping; [07-token-metadata](../examples/tokens/07-token-metadata.md) for metadata; and [11-authorized-token](../examples/tokens/11-authorized-token.md) for a compliance-style `authorized` flag. Under [`examples/advanced/`](https://github.com/Soroban-Cookbook/Soroban-Cookbook-/tree/main/examples/advanced), the [24-cross-chain-bridge](https://github.com/Soroban-Cookbook/Soroban-Cookbook-/tree/main/examples/advanced/24-cross-chain-bridge) example mints and burns admin-mintable wrapped assets. The full index is [Token Examples](../examples/tokens.md).

## Common mistakes

- **Decimals:** amounts are integer base units (`i128`), not whole tokens; SAC `decimals()` always returns 7. Set decimals once during initialization, never expose an update path, and use checked arithmetic when adding balances.
- **Allowance expiry:** an expired allowance must be treated as zero, and `approve` replaces the previous allowance rather than adding to it. Keep the contract, client, and tests consistent about the expiry unit, and test behavior immediately after the expiry passes.
- **Authorization:** every movement needs the right `require_auth`—`from` for `transfer`, `spender` for `transfer_from` and `burn_from`, and the admin for privileged operations. Guard initialization against front-running, verify admin equality, and reserve `mock_all_auths()` for tests.

**Next steps:** build the [SEP-41 Token example](../examples/tokens/01-sep41-token.md), then read [Testing](../guides/testing.md) and [RPC Methods](../api-reference/rpc-methods.md).
