# Cross-Chain Bridge Example

This example demonstrates a cross-chain bridge architecture on Soroban with lock/mint and burn/release patterns, along with a validator system.

## Features

- **Lock/Mint Pattern**: Lock tokens on the source chain, mint wrapped tokens on the destination chain.
- **Burn/Release Pattern**: Burn wrapped tokens on the destination chain, release locked tokens on the source chain.
- **Validator System**: Multi-signature validation for cross-chain transfers.
- **Token Mapping**: Map tokens from different chains to Soroban tokens.

Mapped Soroban tokens must be admin-mintable Stellar Asset contracts with the
bridge contract set as their admin. `mint_tokens` mints the mapped wrapped
asset after validator approval; `burn_tokens` burns the sender's wrapped
balance, so neither operation relies on a pre-funded bridge balance.

## Usage

### Initialize the Bridge

```rust
let admin = Address::generate(&env);
let validators = Vec::from_array(&env, [validator1_public_key, validator2_public_key, validator3_public_key]);
client.initialize(&admin, &validators, &2u32);
```

Validators are Ed25519 public keys (`BytesN<32>`). Each signature must be a
64-byte Ed25519 signature over the SHA-256 hash of the transfer's XDR encoding.
Keep validator private keys outside the contract; addresses and unverified
signature bytes are not proof of approval.

### Lock Tokens

```rust
let transfer = client.lock_tokens(
    &sender,
    &symbol_short!("ethereum"),
    &recipient_bytes,
    &token_id,
    &1000i128,
);
```

### Mint Tokens (with Validator Signatures)

```rust
client.mint_tokens(&transfer, &signatures);
```

### Burn Tokens

```rust
let transfer = client.burn_tokens(
    &sender,
    &symbol_short!("soroban"),
    &recipient_bytes,
    &token_id,
    &500i128,
);
```

### Release Tokens (with Validator Signatures)

```rust
client.release_tokens(&transfer, &signatures);
```

## Running the tests

```bash
cargo test -p cross-chain-bridge
```

The tests cover initialization, validator and threshold management, locking, burning, minting and releasing tokens with validator signatures, insufficient-signature failures, duplicate or zero-amount rejection, and event emission.
