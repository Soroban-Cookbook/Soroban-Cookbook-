# Soroban SDK API Reference

A quick reference guide to the most commonly-used Soroban SDK types and methods. For complete API documentation, see the [official Soroban SDK documentation on docs.rs](https://docs.rs/soroban-sdk/latest/soroban_sdk/).

## Overview

The Soroban SDK provides core functionality for contract development:
- **Environment (Env)** – contract execution context, storage, and utilities
- **Core Types** – Address, Symbol, Bytes, and other SCVal types
- **Client** – auto-generated contract clients for invoking other contracts
- **Crypto** – cryptographic operations (signature verification, hashing)

---

## Environment (Env) Methods

The `Env` struct is your entry point to all Soroban contract capabilities. It provides access to storage, events, cryptography, and ledger information.

### Storage Access

#### `env.storage().instance()`
Access contract instance storage. Data persists for the contract's lifetime.

```rust
use soroban_sdk::{contract, contractimpl, symbol_short, Env};

#[contract]
pub struct MyContract;

#[contractimpl]
impl MyContract {
    pub fn set_admin(env: Env, admin: soroban_sdk::Address) {
        // Write to instance storage
        env.storage().instance().set(
            &symbol_short!("admin"),
            &admin,
        );
    }

    pub fn get_admin(env: Env) -> soroban_sdk::Address {
        // Read from instance storage
        env.storage()
            .instance()
            .get(&symbol_short!("admin"))
            .unwrap()
    }
}
```

**Common methods:**
- `.set(&key, &value)` – Store a key-value pair
- `.get(&key)` – Retrieve a value; returns `Option<T>`
- `.has(&key)` – Check if a key exists
- `.remove(&key)` – Delete a key
- `.extend_ttl(threshold, extend_to)` – Extend Time-To-Live

#### `env.storage().persistent()`
Access persistent storage for long-lived contract data. Requires TTL (Time-To-Live) management.

```rust
use soroban_sdk::{contract, contractimpl, symbol_short, Env, Address};

#[contract]
pub struct TokenContract;

#[contractimpl]
impl TokenContract {
    pub fn set_balance(env: Env, user: Address, amount: i128) {
        let key = symbol_short!("balance");
        env.storage().persistent().set(&key, &amount);
        
        // Extend TTL: extend to 100 ledgers when it falls below 100
        env.storage().persistent().extend_ttl(&key, 100, 100);
    }

    pub fn get_balance(env: Env, user: Address) -> i128 {
        env.storage()
            .persistent()
            .get(&symbol_short!("balance"))
            .unwrap_or(0)
    }
}
```

**Common methods:**
- `.set(&key, &value)` – Store a persistent value
- `.get(&key)` – Retrieve a persistent value
- `.has(&key)` – Check if a key exists
- `.remove(&key)` – Delete a persistent entry
- `.extend_ttl(threshold, extend_to)` – Manage entry lifetime

#### `env.storage().temporary()`
Access temporary storage. Data only exists for the current ledger (cheapest option).

```rust
use soroban_sdk::{contract, contractimpl, symbol_short, Env};

#[contract]
pub struct MyContract;

#[contractimpl]
impl MyContract {
    pub fn calculate(env: Env) {
        // Use temporary storage for intermediate calculations
        env.storage().temporary().set(
            &symbol_short!("temp_result"),
            &12345u64,
        );
        
        let result = env.storage()
            .temporary()
            .get(&symbol_short!("temp_result"))
            .unwrap_or(0);
    }
}
```

**Common methods:**
- `.set(&key, &value)` – Store temporary data
- `.get(&key)` – Retrieve temporary data
- `.has(&key)` – Check if a key exists

### Event Emission

#### `env.events().publish()`
Emit an event for off-chain indexing and monitoring.

```rust
use soroban_sdk::{contract, contractimpl, symbol_short, Env, Address};

#[contract]
pub struct TokenContract;

#[contractimpl]
impl TokenContract {
    pub fn transfer(env: Env, from: Address, to: Address, amount: u64) {
        // Emit event with 3 topics and data payload
        env.events().publish(
            (symbol_short!("transfer"), from.clone(), to.clone()),
            amount,
        );
        
        // Transfer logic here...
    }
}
```

**Usage:**
- Topics (up to 4): discrete, indexed, filterable identifiers
- Data: the rich payload (not indexed, but queryable after filtering)
- Maximum 4 topics per event

For detailed event design patterns, see [Event Testing Best Practices](../testing-best-practices.md).

### Cryptography

#### `env.crypto().sha256()`
Compute the SHA-256 hash of a byte slice.

```rust
use soroban_sdk::{contract, contractimpl, Env, Bytes};

#[contract]
pub struct MyContract;

#[contractimpl]
impl MyContract {
    pub fn hash_data(env: Env, data: Bytes) -> Bytes {
        env.crypto().sha256(&data)
    }
}
```

**Returns:** A 32-byte hash as `Bytes`.

#### `env.crypto().ed25519_verify()`
Verify an ED25519 signature.

```rust
use soroban_sdk::{contract, contractimpl, Env, Address, Bytes};

#[contract]
pub struct SignVerifyContract;

#[contractimpl]
impl SignVerifyContract {
    pub fn verify_signature(
        env: Env,
        public_key: Bytes,
        message: Bytes,
        signature: Bytes,
    ) -> bool {
        env.crypto().ed25519_verify(
            &public_key,
            &message,
            &signature,
        )
    }
}
```

**Parameters:**
- `public_key` – the ED25519 public key (32 bytes)
- `message` – the signed message
- `signature` – the signature to verify (64 bytes)

**Returns:** `true` if the signature is valid, `false` otherwise.

### Ledger Access

#### `env.ledger().timestamp()`
Get the current ledger timestamp in seconds since epoch.

```rust
use soroban_sdk::{contract, contractimpl, Env};

#[contract]
pub struct TimelockContract;

#[contractimpl]
impl TimelockContract {
    pub fn get_current_time(env: Env) -> u64 {
        env.ledger().timestamp()
    }

    pub fn is_expired(env: Env, deadline: u64) -> bool {
        env.ledger().timestamp() > deadline
    }
}
```

#### `env.ledger().sequence()`
Get the current ledger sequence number.

```rust
use soroban_sdk::{contract, contractimpl, Env};

#[contract]
pub struct AuditContract;

#[contractimpl]
impl AuditContract {
    pub fn record_action(env: Env) {
        let seq = env.ledger().sequence();
        // Use sequence number for ordering or unique identifiers
    }
}
```

#### `env.ledger().network_id()`
Get the network identifier (mainnet, testnet, etc.).

```rust
use soroban_sdk::{contract, contractimpl, Env, Bytes};

#[contract]
pub struct NetworkAwareContract;

#[contractimpl]
impl NetworkAwareContract {
    pub fn get_network_id(env: Env) -> Bytes {
        env.ledger().network_id()
    }
}
```

---

## Core Types

### Address

Represents a Soroban address (either an account or a contract).

```rust
use soroban_sdk::{contract, contractimpl, Address, Env};

#[contract]
pub struct MyContract;

#[contractimpl]
impl MyContract {
    pub fn require_authorization(env: Env, caller: Address) {
        // Verify that the caller has authorized this invocation
        caller.require_auth();
    }

    pub fn get_address_string(env: Env, addr: Address) -> String {
        // Convert address to string (for logging/debugging)
        addr.to_string()
    }
}
```

**Common methods:**
- `.require_auth()` – Assert that this address has authorized the current invocation
- `.to_string()` – Convert to string representation

### Symbol

A short string (up to 32 characters) used for identifiers, event topics, and storage keys.

```rust
use soroban_sdk::{contract, contractimpl, Env, symbol_short, Symbol};

#[contract]
pub struct ConfigContract;

#[contractimpl]
impl ConfigContract {
    pub fn set_config_key(env: Env) {
        // Create symbols using symbol_short! for strings ≤ 10 chars
        let key1 = symbol_short!("admin");
        
        // Use Symbol::new() for longer strings
        let key2 = Symbol::new(&env, "max_supply");
        
        env.storage().instance().set(&key1, &100u64);
    }

    pub fn compare_symbols(s1: Symbol, s2: Symbol) -> bool {
        s1 == s2
    }
}
```

**Usage:**
- `symbol_short!("identifier")` – compile-time macro for ≤10 char symbols
- `Symbol::new(&env, "longer_identifier")` – runtime symbol creation
- Symbols are optimized for storage and event topics

### Bytes and BytesN

Fixed-length and variable-length byte arrays.

```rust
use soroban_sdk::{contract, contractimpl, Env, Bytes, BytesN};

#[contract]
pub struct CryptoContract;

#[contractimpl]
impl CryptoContract {
    pub fn hash_input(env: Env, input: Bytes) -> BytesN<32> {
        // Returns a fixed 32-byte hash
        env.crypto().sha256(&input)
    }

    pub fn store_data(env: Env, data: Bytes) {
        // Variable-length byte storage
        env.storage().instance().set(
            &soroban_sdk::symbol_short!("data"),
            &data,
        );
    }

    pub fn create_fixed_array(env: Env) -> BytesN<16> {
        BytesN::from_array(&env, &[0u8; 16])
    }
}
```

**Common methods:**
- `Bytes::from_slice(&env, &[u8])` – create variable-length bytes
- `BytesN::from_array(&env, &[u8; N])` – create fixed-length bytes
- `.len()` – get length

### Vec

An ordered collection of values, all of the same type.

```rust
use soroban_sdk::{contract, contractimpl, Env, Vec, Address};

#[contract]
pub struct MultiSigContract;

#[contractimpl]
impl MultiSigContract {
    pub fn get_signers(env: Env) -> Vec<Address> {
        // Create a vector from an array
        Vec::from_array(
            &env,
            [
                Address::generate(&env),
                Address::generate(&env),
                Address::generate(&env),
            ],
        )
    }

    pub fn iterate_signers(env: Env, signers: Vec<Address>) {
        for signer in signers.iter() {
            signer.require_auth();
        }
    }

    pub fn get_signer_count(signers: Vec<Address>) -> usize {
        signers.len()
    }
}
```

**Common methods:**
- `Vec::new(&env)` – create an empty vector
- `Vec::from_array(&env, [..])` – create from array
- `.push(&value)` – add element
- `.get(index)` – access by index
- `.len()` – get length
- `.iter()` – iterate over elements

---

## Contract Client Methods

Auto-generated contract clients allow you to invoke other contracts. The client interface is generated from your contract's public methods.

### Creating a Client

```rust
use soroban_sdk::{contract, contractimpl, Address, Env};

// First, define the client interface (usually auto-generated)
#[contract]
pub struct MyContract;

#[contractimpl]
impl MyContract {
    pub fn invoke_other_contract(
        env: Env,
        other_contract: Address,
    ) {
        // Create a client for the other contract
        // (In practice, you'd import auto-generated client)
        // let client = OtherContractClient::new(&env, &other_contract);
        // client.some_method(&arg1, &arg2);
    }
}
```

### Common Token Contract Client Methods

For token contracts (following the standard interface):

```rust
use soroban_sdk::{contract, contractimpl, Address, Env};

#[contract]
pub struct SwapContract;

#[contractimpl]
impl SwapContract {
    pub fn swap_tokens(
        env: Env,
        token_a: Address,
        token_b: Address,
        amount: i128,
        recipient: Address,
    ) {
        // Example: invoke a token transfer
        // Assuming you have TokenClient auto-generated from token interface
        
        // token_a.transfer(&from, &to, &amount);
        // token_b.transfer(&from, &to, &amount);
    }
}
```

**Standard token client methods:**
- `.transfer(from, to, amount)` – transfer tokens
- `.balance(account)` – get account balance
- `.approve(owner, spender, amount)` – approve spending
- `.transfer_from(spender, owner, recipient, amount)` – transfer on behalf

---

## Error Handling

### Custom Errors

```rust
use soroban_sdk::{contract, contractimpl, contracterror, Env};

#[contracterror]
#[derive(Copy, Clone, Debug, Eq, PartialEq)]
#[repr(u32)]
pub enum ContractError {
    Unauthorized = 1,
    InvalidAmount = 2,
    InsufficientBalance = 3,
}

#[contract]
pub struct TokenContract;

#[contractimpl]
impl TokenContract {
    pub fn transfer(
        env: Env,
        from: soroban_sdk::Address,
        to: soroban_sdk::Address,
        amount: i128,
    ) -> Result<(), ContractError> {
        if amount <= 0 {
            return Err(ContractError::InvalidAmount);
        }

        from.require_auth();
        
        // Transfer logic...
        Ok(())
    }
}
```

**Usage:**
- Define custom error enum with `#[contracterror]`
- Use `Result<T, YourError>` for fallible operations
- Return `Err(YourError::Variant)` on failure
- Return `Ok(value)` on success

---

## Common Patterns

### Storage Key Pattern

```rust
use soroban_sdk::contracttype;

#[contracttype]
pub enum DataKey {
    Admin,
    Balance(soroban_sdk::Address),
    Allowance(soroban_sdk::Address, soroban_sdk::Address),
}

// Usage in contract
let key = DataKey::Balance(user);
env.storage().persistent().set(&key, &amount);
```

### Authorization Pattern

```rust
// Always call require_auth() before state changes
address.require_auth();

// For conditional authorization checks:
let admin: soroban_sdk::Address = env.storage()
    .instance()
    .get(&soroban_sdk::symbol_short!("admin"))
    .expect("Admin not set");

if caller != admin {
    panic!("Only admin can call this");
}
```

---

## Related Documentation

- [Official Soroban SDK Docs (docs.rs)](https://docs.rs/soroban-sdk/latest/soroban_sdk/)
- [Soroban Developer Guide](https://developers.stellar.org/docs/learn/stellar-smart-contracts)
- [Testing Best Practices](../docs/testing-best-practices.md)
- [Best Practices Guide](../docs/best-practices.md)

