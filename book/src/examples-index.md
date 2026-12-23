# All Examples Index

Search-optimized index of all examples with formatted code snippets and live demos.

## Basics

### 01 Hello World
[View Source](https://github.com/Soroban-Cookbook/Soroban-Cookbook-/tree/main/examples/basics/01-hello-world)

[Live Demo](https://soroban.stellar.org/docs)

```rust
#![no_std]

use soroban_sdk::{contract, contractimpl, symbol_short, vec, Env, Symbol, Vec};

#[contract]
pub struct HelloContract;          // (1) plain unit struct â€” no fields needed

#[contractimpl]
impl HelloContract {
    pub fn hello(env: Env, to: Symbol) -> Vec<Symbol> {   // (2) Env is always first
        vec![&env, symbol_short!("Hello"), to]            // (3) host-allocated Vec
    }
}
```

### 02 Storage Patterns
[View Source](https://github.com/Soroban-Cookbook/Soroban-Cookbook-/tree/main/examples/basics/02-storage-patterns)

[Live Demo](https://soroban.stellar.org/docs)

```rust
// Persistent: Per-key TTL
env.storage().persistent().set(&key, &value);
env.storage().persistent().extend_ttl(&key, 100, 100);

// Instance: Shared TTL for all instance data
env.storage().instance().set(&key, &value);
env.storage().instance().extend_ttl(100, 100);

// Temporary: Ephemeral, no rent
env.storage().temporary().set(&key, &value);
```

### 03 Authentication
[View Source](https://github.com/Soroban-Cookbook/Soroban-Cookbook-/tree/main/examples/basics/03-authentication)

[Live Demo](https://soroban.stellar.org/docs)

```rust
// Owner grants spender the right to move up to 500 tokens.
pub fn approve(env: Env, from: Address, spender: Address, amount: i128)
    -> Result<(), AuthError>
{
    from.require_auth();                                    // owner signs
    env.storage().persistent()
        .set(&DataKey::Allowance(from, spender), &amount);
    Ok(())
}

// Spender exercises the allowance.
pub fn transfer_from(
    env: Env, spender: Address, from: Address, to: Address, amount: i128,
) -> Result<(), AuthError> {
    spender.require_auth();                                 // spender signs
    let allowance: i128 = env.storage().persistent()
        .get(&DataKey::Allowance(from.clone(), spender.clone()))
        .unwrap_or(0);
    if allowance < amount { return Err(AuthError::Unauthorized); }
    // â€¦ update balances and reduce allowance â€¦
    Ok(())
}
```

### 03 Custom Errors
[View Source](https://github.com/Soroban-Cookbook/Soroban-Cookbook-/tree/main/examples/basics/03-custom-errors)

[Live Demo](https://soroban.stellar.org/docs)

```rust
use soroban_sdk::{contracterror, contractimpl, Env};

#[contracterror]
#[repr(u32)]
pub enum ContractError {
    InvalidInput = 1,
    Unauthorized = 2,
    NotFound = 3,
}

#[contractimpl]
impl MyContract {
    pub fn my_function(env: Env, value: u64) -> Result<(), ContractError> {
        if value == 0 {
            return Err(ContractError::InvalidInput);
        }
        // ... function logic
        Ok(())
    }
}
```

### 04 Events
[View Source](https://github.com/Soroban-Cookbook/Soroban-Cookbook-/tree/main/examples/basics/04-events)

[Live Demo](https://soroban.stellar.org/docs)

```rust
env.events().publish(
    (topic_0, topic_1, topic_2, topic_3),  // up to 4 indexed topics
    data_payload,                           // arbitrary SCVal; not indexed
);
```

### 05 Auth Context
[View Source](https://github.com/Soroban-Cookbook/Soroban-Cookbook-/tree/main/examples/basics/05-auth-context)

[Live Demo](https://soroban.stellar.org/docs)

```rust
// Code snippet coming soon
```

### 05 Error Handling
[View Source](https://github.com/Soroban-Cookbook/Soroban-Cookbook-/tree/main/examples/basics/05-error-handling)

[Live Demo](https://soroban.stellar.org/docs)

```rust
#[contracterror]
#[derive(Copy, Clone, Debug, Eq, PartialEq)]
#[repr(u32)]
pub enum Error {
    InvalidAmount       = 1,
    InsufficientBalance = 2,
    Unauthorized        = 3,
}
```

### 06 Validation Patterns
[View Source](https://github.com/Soroban-Cookbook/Soroban-Cookbook-/tree/main/examples/basics/06-validation-patterns)

[Live Demo](https://soroban.stellar.org/docs)

```rust
ValidationError::InvalidAmount = 100,
ValidationError::AmountTooSmall = 101,
ValidationError::AmountTooLarge = 102,
ValidationError::InvalidAddress = 103,
ValidationError::InvalidString = 104,
ValidationError::StringTooShort = 105,
ValidationError::StringTooLong = 106,
```

### 07 Type Conversions
[View Source](https://github.com/Soroban-Cookbook/Soroban-Cookbook-/tree/main/examples/basics/07-type-conversions)

[Live Demo](https://soroban.stellar.org/docs)

```rust
// native â†’ Val
let val: Val = 42u32.into_val(&env);

// Val â†’ native (safe, returns Result)
let n: u32 = u32::try_from_val(&env, &val).unwrap_or(0);
```

### 08 Soroban Types
[View Source](https://github.com/Soroban-Cookbook/Soroban-Cookbook-/tree/main/examples/basics/08-soroban-types)

[Live Demo](https://soroban.stellar.org/docs)

```rust
// âœ… Use Symbol for short identifiers
let token_symbol = symbol_short!("USDC");
let action = Symbol::from_str(&env, "transfer");

// âœ… Use String for longer text
let message = String::from_str(&env, "Transaction completed successfully");
let username = String::from_str(&env, "alice_blockchain_dev");

// âœ… Use Bytes for variable binary data
let signature = Bytes::from_slice(&env, &signature_data);
let serialized_object = Bytes::from_slice(&env, &encoded_data);

// âœ… Use BytesN for fixed-size data
let hash = BytesN::<32>::from_array(&env, &sha256_result);
let address_hash = BytesN::<20>::from_array(&env, &address_bytes);

// âœ… Use Address for accounts and contracts
let user = Address::generate(&env);
let contract_address = env.current_contract_address();

// âœ… Use Vec for ordered collections
let mut numbers = Vec::new(&env);
numbers.push_back(1);

// âœ… Use Map for key-value associations
let mut settings = Map::new(&env);
settings.set(symbol_short!("theme"), 1);
```

### 09 Enum Types
[View Source](https://github.com/Soroban-Cookbook/Soroban-Cookbook-/tree/main/examples/basics/09-enum-types)

[Live Demo](https://soroban.stellar.org/docs)

```rust
#[contracttype]
#[derive(Copy, Clone, Debug, Eq, PartialEq)]
pub enum UserRole {
    None = 0,
    User = 1,
    Moderator = 2,
    Admin = 3,
    Owner = 4,
}

#[contracttype]
#[derive(Copy, Clone, Debug, Eq, PartialEq)]
pub enum ContractState {
    Uninitialized = 0,
    Active = 1,
    Paused = 2,
    Frozen = 3,
    Shutdown = 4,
}
```

### 10 Custom Structs
[View Source](https://github.com/Soroban-Cookbook/Soroban-Cookbook-/tree/main/examples/basics/10-custom-structs)

[Live Demo](https://soroban.stellar.org/docs)

```rust
#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct UserProfile {
    pub address: Address,
    pub name: String,
    pub email: Option<String>,
    pub reputation: u32,
    pub verified: bool,
    pub created_at: u64,
}
```

### 11 Primitive Types
[View Source](https://github.com/Soroban-Cookbook/Soroban-Cookbook-/tree/main/examples/basics/11-primitive-types)

[Live Demo](https://soroban.stellar.org/docs)

```rust
// Use u32 for small counters, flags, and indices
let counter: u32 = 100;
let flags: u32 = 0b1010;

// Use u64 for timestamps, large counters, and IDs
let timestamp: u64 = env.ledger().timestamp();
let user_id: u64 = 1234567890;

// Use i128 for financial calculations (balances, amounts)
let balance: i128 = 1000000; // $1M in smallest unit
let amount: i128 = -500; // Negative amount for refunds
```

### 12 Data Types
[View Source](https://github.com/Soroban-Cookbook/Soroban-Cookbook-/tree/main/examples/basics/12-data-types)

[Live Demo](https://soroban.stellar.org/docs)

```rust
let count: u32  = 42;
let timestamp: u64 = 1_700_000_000;
let amount: i128 = 1_000_000_000; // 100 XLM in stroops
```

### 13 Collection Types
[View Source](https://github.com/Soroban-Cookbook/Soroban-Cookbook-/tree/main/examples/basics/13-collection-types)

[Live Demo](https://soroban.stellar.org/docs)

```rust
// Create and populate a Vec
let mut items: Vec<i128> = Vec::new(&env);
items.push_back(10);
items.push_back(20);
items.push_back(30);

// Random access â€” O(1)
let first = items.get(0); // Some(10)
let len   = items.len();  // 3

// Remove the last element
let last = items.pop_back(); // Some(30)
```

### 13 Compressed Storage
[View Source](https://github.com/Soroban-Cookbook/Soroban-Cookbook-/tree/main/examples/basics/13-compressed-storage)

[Live Demo](https://soroban.stellar.org/docs)

```rust
// Code snippet coming soon
```

### 13 Queue Variants
[View Source](https://github.com/Soroban-Cookbook/Soroban-Cookbook-/tree/main/examples/basics/13-queue-variants)

[Live Demo](https://soroban.stellar.org/docs)

```rust
// Code snippet coming soon
```

### 14 Event Filtering
[View Source](https://github.com/Soroban-Cookbook/Soroban-Cookbook-/tree/main/examples/basics/14-event-filtering)

[Live Demo](https://soroban.stellar.org/docs)

```rust
// Code snippet coming soon
```

### 14 Fifo Queue
[View Source](https://github.com/Soroban-Cookbook/Soroban-Cookbook-/tree/main/examples/basics/14-fifo-queue)

[Live Demo](https://soroban.stellar.org/docs)

```rust
// Code snippet coming soon
```

### Lazy Cache
[View Source](https://github.com/Soroban-Cookbook/Soroban-Cookbook-/tree/main/examples/basics/lazy-cache)

[Live Demo](https://soroban.stellar.org/docs)

```rust
// Code snippet coming soon
```

## Intermediate

### 02 Role Based Access Control
[View Source](https://github.com/Soroban-Cookbook/Soroban-Cookbook-/tree/main/examples/intermediate/02-role-based-access-control)

[Live Demo](https://soroban.stellar.org/docs)

```rust
// Code snippet coming soon
```

### 03 Pause Unpause
[View Source](https://github.com/Soroban-Cookbook/Soroban-Cookbook-/tree/main/examples/intermediate/03-pause-unpause)

[Live Demo](https://soroban.stellar.org/docs)

```rust
fn require_not_paused(env: &Env) -> Result<(), PauseError> {
    let paused: bool = env.storage().instance().get(&DataKey::Paused).unwrap_or(false);
    if paused { return Err(PauseError::ContractPaused); }
    Ok(())
}
```

### 03 Priority Queue
[View Source](https://github.com/Soroban-Cookbook/Soroban-Cookbook-/tree/main/examples/intermediate/03-priority-queue)

[Live Demo](https://soroban.stellar.org/docs)

```rust
// Code snippet coming soon
```

### Ajo Factory
[View Source](https://github.com/Soroban-Cookbook/Soroban-Cookbook-/tree/main/examples/intermediate/ajo-factory)

[Live Demo](https://soroban.stellar.org/docs)

```rust
let wasm_hash = env.deployer().upload_contract_wasm(template_wasm);

factory_client.register_template(
    &admin,
    &symbol_short!("savings"),
    &symbol_short!("v1"),
    &wasm_hash,
);
```

### Event History
[View Source](https://github.com/Soroban-Cookbook/Soroban-Cookbook-/tree/main/examples/intermediate/event-history)

[Live Demo](https://soroban.stellar.org/docs)

```rust
// Code snippet coming soon
```

### Iterable Mapping (canonical)
[View Source](https://github.com/Soroban-Cookbook/Soroban-Cookbook-/tree/main/examples/intermediate/iterable-mapping)

[Live Demo](https://soroban.stellar.org/docs)

```rust
// Code snippet coming soon
```

Companion example adding filtering, mapping, and reducing over the same pattern: [View Source](https://github.com/Soroban-Cookbook/Soroban-Cookbook-/tree/main/examples/intermediate/iterable-mappings)

### Multi Sig Patterns
[View Source](https://github.com/Soroban-Cookbook/Soroban-Cookbook-/tree/main/examples/intermediate/multi-sig-patterns)

[Live Demo](https://soroban.stellar.org/docs)

```rust
pub fn initialize(env: Env, threshold: u32, signers: Vec<Address>) -> Result<(), AuthError>
pub fn create_proposal(env: Env, proposer: Address) -> Result<u32, AuthError>
pub fn approve(env: Env, proposal_id: u32, signer: Address) -> Result<(), AuthError>
pub fn cancel(env: Env, proposal_id: u32, signer: Address) -> Result<(), AuthError>
pub fn execute(env: Env, proposal_id: u32, executor: Address) -> Result<bool, AuthError>
pub fn get_proposal(env: Env, proposal_id: u32) -> Option<Proposal>
```

### Storage Migration
[View Source](https://github.com/Soroban-Cookbook/Soroban-Cookbook-/tree/main/examples/intermediate/storage-migration)

[Live Demo](https://soroban.stellar.org/docs)

```rust
// Code snippet coming soon
```

### Storage Pagination
[View Source](https://github.com/Soroban-Cookbook/Soroban-Cookbook-/tree/main/examples/intermediate/storage-pagination)

[Live Demo](https://soroban.stellar.org/docs)

```rust
// Code snippet coming soon
```

## Advanced

### 01 Multi Party Auth
[View Source](https://github.com/Soroban-Cookbook/Soroban-Cookbook-/tree/main/examples/advanced/01-multi-party-auth)

[Live Demo](https://soroban.stellar.org/docs)

```rust
pub fn multi_sig_transfer(env: Env, signers: Vec<Address>, to: Address, amount: i128)
```

### 02 Timelock
[View Source](https://github.com/Soroban-Cookbook/Soroban-Cookbook-/tree/main/examples/advanced/02-timelock)

[Live Demo](https://soroban.stellar.org/docs)

```rust
client.initialize(&admin_address);
```

### 02 Beacon Proxy
A minimal beacon-and-proxy setup: every proxy resolves its implementation through a shared beacon, so one upgrade updates all proxies.

[View Source](https://github.com/Soroban-Cookbook/Soroban-Cookbook-/tree/main/examples/advanced/02-beacon-proxy)

[Live Demo](https://soroban.stellar.org/docs)

```rust
let beacon = BeaconContractClient::new(&env, &beacon_id);
beacon.upgrade(&new_implementation, &symbol_short!("v2"));
assert_eq!(proxy.get_implementation(), new_implementation);
```

### 03 Cross Contract Optimization
Batches multiple cross-contract updates into a single invocation and compares the result with repeated sequential calls.

[View Source](https://github.com/Soroban-Cookbook/Soroban-Cookbook-/tree/main/examples/advanced/03-cross-contract-optimization)

[Live Demo](https://soroban.stellar.org/docs)

```rust
let sequential_last = unoptimized_client.invoke_updates_sequential(&target, &updates);
let batched_last = optimized_client.invoke_updates_batched(&optimized_target, &updates);
```

### 03 Oracle Pattern
[View Source](https://github.com/Soroban-Cookbook/Soroban-Cookbook-/tree/main/examples/advanced/03-oracle-pattern)

[Live Demo](https://soroban.stellar.org/docs)

```rust
pub fn submit(env: Env, updater: Address, value: i128) -> Result<(), OracleError> {
    updater.require_auth();
    env.storage().instance().set(&DataKey::Value, &value);
    env.storage().instance().set(&DataKey::Timestamp, &env.ledger().timestamp());
    Ok(())
}
```

### 03 Proxy Admin
Admin-only upgrade proposals guarded by a timelock, cancellation, emergency pause, and lifecycle events.

[View Source](https://github.com/Soroban-Cookbook/Soroban-Cookbook-/tree/main/examples/advanced/03-proxy-admin)

[Live Demo](https://soroban.stellar.org/docs)

```rust
pub fn deposit(env: Env, user: Address, amount: i128) -> Result<(), Error> {
    require_unpaused(&env)?;   // blocks when paused
    user.require_auth();
    // ... rest of logic
}
```

### 03 Rbac Modifiers
[View Source](https://github.com/Soroban-Cookbook/Soroban-Cookbook-/tree/main/examples/advanced/32-rbac-modifiers)

[Live Demo](https://soroban.stellar.org/docs)

```rust
client.grant_role(&admin, &ROLE_MINTER, &alice);
```

### 03 Registry Access Controls
[View Source](https://github.com/Soroban-Cookbook/Soroban-Cookbook-/tree/main/examples/advanced/33-registry-access-controls)

[Live Demo](https://soroban.stellar.org/docs)

```rust
// Code snippet coming soon
```

### 04 Circuit Breaker
A contract-level breaker that can be paused by an admin or trip automatically after repeated failures, then recover after a ledger-based window.

[View Source](https://github.com/Soroban-Cookbook/Soroban-Cookbook-/tree/main/examples/advanced/04-circuit-breaker)

[Live Demo](https://soroban.stellar.org/docs)

```rust
client.initialize(&admin);
client.set_pause(&true);      // manual emergency stop
let state = client.get_state();
```

### 04 Upgradeable Proxy
[View Source](https://github.com/Soroban-Cookbook/Soroban-Cookbook-/tree/main/examples/advanced/04-upgradeable-proxy)

[Live Demo](https://soroban.stellar.org/docs)

```rust
// Code snippet coming soon
```

### 05 Rate Limiting
A reusable fixed-window limiter that caps calls and cumulative amount per caller, with default and per-user limit overrides.

[View Source](https://github.com/Soroban-Cookbook/Soroban-Cookbook-/tree/main/examples/advanced/05-rate-limiting)

[Live Demo](https://soroban.stellar.org/docs)

```rust
client.set_user_limit(&vip, &Limit { window: 60, max_calls: 10, max_amount: 5_000 });
client.consume(&user, &400);
client.clear_user_limit(&vip); // back to the default
```

### 07 State Channels
A generic state channel framework for off-chain updates with on-chain open, challenge, close, and finalize settlement.

[View Source](https://github.com/Soroban-Cookbook/Soroban-Cookbook-/tree/main/examples/advanced/07-state-channels)

[Live Demo](https://soroban.stellar.org/docs)

```rust
let channel_id = client.open(&party_a, &party_b, &deposit_a, &deposit_b, &dispute_period);
client.challenge(&channel_id, &party_a, &1, &60, &140);
let status = client.get_status(&channel_id);
```

### 07 Trusted Forwarder
An ERC-2771-inspired trusted forwarder for signed meta-transactions, with nonce replay protection, fees, and owner balances.

[View Source](https://github.com/Soroban-Cookbook/Soroban-Cookbook-/tree/main/examples/advanced/07-trusted-forwarder)

[Live Demo](https://soroban.stellar.org/docs)

```rust
assert_eq!(forwarder.try_forward(&tx, &signature, &relayer), Ok(Ok(())));
assert_eq!(recipient.get_last_sender(), Some(user));
```

### 07 Upgrade Patterns
Direct WASM upgrades, a versioned v1-to-v2 storage migration, and initialization guards for safe contract evolution.

[View Source](https://github.com/Soroban-Cookbook/Soroban-Cookbook-/tree/main/examples/advanced/07-upgrade-patterns)

[Live Demo](https://soroban.stellar.org/docs)

```rust
let client = DirectUpgradeContractClient::new(&env, &id);
client.initialize(&admin);
assert_eq!(client.try_initialize(&admin), Err(Ok(UpgradeError::AlreadyInitialized)));
```

### 09 Fuzz Testing
Fuzz and property tests over a claimable-balance timelock contract, using `cargo-fuzz` and reusable `proptest` invariants.

[View Source](https://github.com/Soroban-Cookbook/Soroban-Cookbook-/tree/main/examples/advanced/09-fuzz-testing)

[Live Demo](https://soroban.stellar.org/docs)

```rust
token_admin_client.mint(&depositor, &10_000);
client.deposit(&depositor, &token_id, &500, &claimants, &time_bound);
client.claim(&claimant, &500);
```

### 09 Storage Layout Validator
Compares declared current and next storage layouts to report compatibility and key collisions before an upgrade.

[View Source](https://github.com/Soroban-Cookbook/Soroban-Cookbook-/tree/main/examples/advanced/09-storage-layout-validator)

[Live Demo](https://soroban.stellar.org/docs)

```rust
let report = client.try_validate(&current, &next).unwrap().unwrap();
assert!(report.compatible);
assert!(report.collisions.is_empty());
```

### 09 Storage Optimization
Packing fields into compact structs, caching configuration, lazy reads, and batch operations to reduce storage footprint and fees.

[View Source](https://github.com/Soroban-Cookbook/Soroban-Cookbook-/tree/main/examples/advanced/09-storage-optimization)

[Live Demo](https://soroban.stellar.org/docs)

```rust
client.batch_deposit(&deposits);
let data = client.get_user_data(&user);
assert_eq!(data.balance, 500);
```

### 10 Contract Migrations
A prepare, gas-bounded batch migration, finalize, and rollback lifecycle for moving live storage from v1 to v2 with dual reads.

[View Source](https://github.com/Soroban-Cookbook/Soroban-Cookbook-/tree/main/examples/advanced/10-contract-migrations)

[Live Demo](https://soroban.stellar.org/docs)

```rust
client.prepare_migration(&VERSION_V2);
assert_eq!(client.migrate_batch(&2), 2);
```

### 11 Version Registry
A registry of contract versions with per-contract history, current version tracking, metadata, and admin rollback.

[View Source](https://github.com/Soroban-Cookbook/Soroban-Cookbook-/tree/main/examples/advanced/11-version-registry)

[Live Demo](https://soroban.stellar.org/docs)

```rust
let entry = client.register(&addr, &hash, &symbol_short!("init"));
let latest = client.get_latest_version();
let history = client.get_contract_history(&addr);
```

### 12 Oracle Consumer
Validated-cache, quorum-median, and settlement circuit-breaker consumers for oracle data, with staleness and quorum checks.

[View Source](https://github.com/Soroban-Cookbook/Soroban-Cookbook-/tree/main/examples/advanced/12-oracle-consumer)

[Live Demo](https://soroban.stellar.org/docs)

```rust
let client = AggregatingConsumerClient::new(&env, &id);
client.initialize(&admin, &feeds, &agg_config(2));
assert_eq!(client.median_price(), ONE * 2);
```

### 12 Real-World Case Studies
Three production-style mistakes in external-call ordering, fee arithmetic, and commit-reveal bidding, each paired with the fix.

[View Source](https://github.com/Soroban-Cookbook/Soroban-Cookbook-/tree/main/examples/advanced/12-real-world-case-studies)

[Live Demo](https://soroban.stellar.org/docs)

```rust
client.try_initialize(&admin).unwrap().unwrap();
let claimed = client.try_claim_reward(&alice).unwrap().unwrap();
assert_eq!(client.reward_balance(&alice), 0);
```

### 13 Virtual Channel
Virtual payment channels routed through an intermediary over ledger channels, with challenge-window close and on-chain materialization.

[View Source](https://github.com/Soroban-Cookbook/Soroban-Cookbook-/tree/main/examples/advanced/13-virtual-channel)

[Live Demo](https://soroban.stellar.org/docs)

```rust
let ledger_a = client.open_ledger(&alice, &ingrid, &DEPOSIT, &DEPOSIT);
let ledger_b = client.open_ledger(&bob, &ingrid, &DEPOSIT, &DEPOSIT);
let vc_id = client.open_virtual(&alice, &bob, &ingrid, &ledger_a, &ledger_b, &50);
```

### 14 Bridge Monitor
An on-chain bridge transfer monitor that records transactions, snapshots balances against a threshold, and tracks alerts.

[View Source](https://github.com/Soroban-Cookbook/Soroban-Cookbook-/tree/main/examples/advanced/14-bridge-monitor)

[Live Demo](https://soroban.stellar.org/docs)

```rust
client.initialize(&admin, &1_000);
assert!(client.initialized());
let alerts = client.list_alerts();
```

### 14 Bridge Validators
A validator set with stake weights, signature thresholds, rotation, removal, and slashing for cross-chain bridge messages.

[View Source](https://github.com/Soroban-Cookbook/Soroban-Cookbook-/tree/main/examples/advanced/14-bridge-validators)

[Live Demo](https://soroban.stellar.org/docs)

```rust
client.init(&admin, &2);
client.add_validator(&pubkey, &50);
client.process_message(&message_hash, &signatures);
```

### 15 Oracle Integration
A request-and-fulfill oracle provider with a callback consumer, freshness validation, request tracking, and updater rotation.

[View Source](https://github.com/Soroban-Cookbook/Soroban-Cookbook-/tree/main/examples/advanced/15-oracle-integration)

[Live Demo](https://soroban.stellar.org/docs)

```rust
oracle_client.initialize(&admin, &updater, &max_age, &timeout);
consumer_client.initialize(&admin, &oracle_id);
let req_id = consumer_client.request_price(&query);
```

### 15 Reentrancy Guard
An entry-flag reentrancy guard around cross-contract transfers, with deposit and withdraw flows and a malicious receiver test.

[View Source](https://github.com/Soroban-Cookbook/Soroban-Cookbook-/tree/main/examples/advanced/15-reentrancy-guard)

[Live Demo](https://soroban.stellar.org/docs)

```rust
client.init();
client.deposit(&user, &1000);
client.withdraw(&user, &500, &safe_target);
assert_eq!(client.get_balance(&user), 500);
```

### 16 Cross-Contract Integration Testing
Registry, factory, and target contracts tested together with mocked auth, ledger advancement, TTL extension, and persistent state checks.

[View Source](https://github.com/Soroban-Cookbook/Soroban-Cookbook-/tree/main/examples/advanced/16-cross-contract-integration-testing)

[Live Demo](https://soroban.stellar.org/docs)

```rust
factory_client.initialize(&admin, &wasm_hash, &registry_id);
registry_client.register(&name, &target_id);
assert_eq!(registry_client.lookup(&name), Some(target_id));
```

### 16 Hierarchical Access Control
Hierarchical RBAC with `ADMIN -> MANAGER -> OPERATOR` inheritance and runtime permission grants and revocations.

[View Source](https://github.com/Soroban-Cookbook/Soroban-Cookbook-/tree/main/examples/advanced/16-hierarchical-access-control)

[Live Demo](https://soroban.stellar.org/docs)

```rust
client.initialize(&admin);
client.grant_role(&admin, &ROLE_MANAGER, &manager);
assert!(client.has_role(&ROLE_MANAGER, &manager));
```

### 17 Bridge Security
[View Source](https://github.com/Soroban-Cookbook/Soroban-Cookbook-/tree/main/examples/advanced/17-bridge-security)

[Live Demo](https://soroban.stellar.org/docs)

```rust
// Code snippet coming soon
```

### 18 Diamond Facets (Router Orchestration)
[View Source](https://github.com/Soroban-Cookbook/Soroban-Cookbook-/tree/main/examples/advanced/18-diamond-facets)

[Live Demo](https://soroban.stellar.org/docs)

```rust
// Router atomically calls TokenFacet then RegistryFacet.
// If either fails, the whole transaction reverts.
router.mint_and_register(&admin, &recipient, &750, &key, &"metadata");
```

### 19 Diamond Security (Security-Focused)
[View Source](https://github.com/Soroban-Cookbook/Soroban-Cookbook-/tree/main/examples/advanced/19-diamond-security)

[Live Demo](https://soroban.stellar.org/docs)

```rust
// Access control: facets can only be invoked through the Diamond Proxy
diamond.add_facet(&admin, &facet_addr, &functions)?;
diamond.execute(&function_name, &args)?; // Routes to authorized facet
```

### 20 Batch Transfer
[View Source](https://github.com/Soroban-Cookbook/Soroban-Cookbook-/tree/main/examples/advanced/20-batch-transfer)

[Live Demo](https://soroban.stellar.org/docs)

```rust
pub struct Transfer {
    pub to: Address,   // recipient
    pub amount: i128,  // must be > 0
}
```

### 21 Merkle Proofs
Registers a Merkle root and verifies compact membership proofs on-chain, recording claims to prevent double claiming.

[View Source](https://github.com/Soroban-Cookbook/Soroban-Cookbook-/tree/main/examples/advanced/21-merkle-proofs)

[Live Demo](https://soroban.stellar.org/docs)

```rust
client.set_root(&admin, &root, &(leaves.len() as u32));
client.verify_and_claim(&admin, &leaves[0], &0u32, &proof);
assert!(client.is_claimed(&admin, &0u32));
```

### 22 Batch Builder
Stages transfers, mints, and burns into a batch, validates limits, estimates instructions, executes, and cleans up.

[View Source](https://github.com/Soroban-Cookbook/Soroban-Cookbook-/tree/main/examples/advanced/22-batch-builder)

[Live Demo](https://soroban.stellar.org/docs)

```rust
let batch_id = client.begin_batch();
client.add_transfer(&batch_id, &alice, &bob, &50);
let gas = client.validate_batch(&batch_id);
let executed = client.execute_batch(&batch_id);
```

### 23 Beacon Proxy Factory
A factory deploys and tracks many beacon proxies that share one beacon, enabling atomic fleet upgrades at O(1) cost.

[View Source](https://github.com/Soroban-Cookbook/Soroban-Cookbook-/tree/main/examples/advanced/23-beacon-proxy-factory)

[Live Demo](https://soroban.stellar.org/docs)

```rust
// Deploy 5 proxies in one transaction (batch gas optimisation).
let proxy_addrs = factory.batch_deploy(&deployer, &5u32);
```

### 24 Cross-Chain Bridge
Cross-chain bridge flows for locking and minting or burning and releasing mapped tokens, gated by validator approvals.

[View Source](https://github.com/Soroban-Cookbook/Soroban-Cookbook-/tree/main/examples/advanced/24-cross-chain-bridge)

[Live Demo](https://soroban.stellar.org/docs)

```rust
bridge_client.initialize(&admin, &validators, &2u32);
bridge_client.mint_tokens(&transfer, &signatures);
bridge_client.release_tokens(&transfer, &signatures);
```

### 26 Data Aggregation Oracle
Aggregates values from multiple sources with outlier filtering, pause controls, and median and consensus results.

[View Source](https://github.com/Soroban-Cookbook/Soroban-Cookbook-/tree/main/examples/advanced/26-data-aggregation-oracle)

[Live Demo](https://soroban.stellar.org/docs)

```rust
client.initialize(&admin);
client.add_source(&admin, &src1);
client.submit_data(&src1, &100);
let result = client.aggregate_data();
```

### 27 Gasless Relayer
A trusted relayer forwards signed owner transfers with nonce replay protection, deadlines, balances, and fees.

[View Source](https://github.com/Soroban-Cookbook/Soroban-Cookbook-/tree/main/examples/advanced/27-gasless-relayer)

[Live Demo](https://soroban.stellar.org/docs)

```rust
assert_eq!(client.try_initialize(&admin), Ok(Ok(())));
client.add_trusted_relayer(&relayer);
client.register_signer(&owner, &pubkey);
client.fund(&owner, &100);
```

### 28 Merkle Airdrop
A Merkle-tree token airdrop with proof verification, one-time claim tracking, and admin-controlled root and token setup.

[View Source](https://github.com/Soroban-Cookbook/Soroban-Cookbook-/tree/main/examples/advanced/28-merkle-airdrop)

[Live Demo](https://soroban.stellar.org/docs)

```rust
client.initialize(&admin, &token_address, &root);
client.claim(&claimer, &amount, &proof);
assert!(client.is_claimed(&claimer));
```

### 38 Diamond Pattern (Canonical EIP-2535)
[View Source](https://github.com/Soroban-Cookbook/Soroban-Cookbook-/tree/main/examples/advanced/38-diamond-pattern)

[Live Demo](https://soroban.stellar.org/docs)

```rust
// Full diamond-cut: Add, Replace, Remove selectors
diamond.diamond_cut(&admin, &cuts);

// Diamond-loupe introspection
let facets = diamond.facets(); // All facets + selectors
let addr = diamond.facet_address(&selector); // Fallback dispatch
```

### Contract Registry
[View Source](https://github.com/Soroban-Cookbook/Soroban-Cookbook-/tree/main/examples/advanced/contract-registry)

[Live Demo](https://soroban.stellar.org/docs)

```rust
// Code snippet coming soon
```

## Defi

### 01 Simple Swap
[View Source](https://github.com/Soroban-Cookbook/Soroban-Cookbook-/tree/main/examples/defi/01-simple-swap)

[Live Demo](https://soroban.stellar.org/docs)

```rust
// Code snippet coming soon
```

### 01 Vault Strategies
[View Source](https://github.com/Soroban-Cookbook/Soroban-Cookbook-/tree/main/examples/defi/09-vault-strategies)

[Live Demo](https://soroban.stellar.org/docs)

```rust
pub struct StrategyParams {
    pub name: Symbol,
    pub max_allocation_bps: i128,
    pub expected_apy_bps: i128,
    pub risk_level: RiskLevel,
}
```

### 02 Constant Product Amm
[View Source](https://github.com/Soroban-Cookbook/Soroban-Cookbook-/tree/main/examples/defi/02-constant-product-amm)

[Live Demo](https://soroban.stellar.org/docs)

```rust
// Code snippet coming soon
```

### 02 Swap Liquidity
[View Source](https://github.com/Soroban-Cookbook/Soroban-Cookbook-/tree/main/examples/defi/10-swap-liquidity)

[Live Demo](https://soroban.stellar.org/docs)

```rust
// Code snippet coming soon
```

### 03 Amm Price Oracle
[View Source](https://github.com/Soroban-Cookbook/Soroban-Cookbook-/tree/main/examples/defi/11-amm-price-oracle)

[Live Demo](https://soroban.stellar.org/docs)

```rust
// Code snippet coming soon
```

### 03 Farming Pool
[View Source](https://github.com/Soroban-Cookbook/Soroban-Cookbook-/tree/main/examples/defi/12-farming-pool)

[Live Demo](https://soroban.stellar.org/docs)

```rust
pub fn add_pool(env: Env, admin: Address, ...) {
    admin.require_auth();
    let stored_admin: Address = env.storage().instance().get(&DataKey::Admin).unwrap();
    if admin != stored_admin { panic!("Unauthorized"); }
    // ...
}
```

### 03 Lending Pool
[View Source](https://github.com/Soroban-Cookbook/Soroban-Cookbook-/tree/main/examples/defi/03-lending-pool)

[Live Demo](https://soroban.stellar.org/docs)

```rust
client.initialize(&base_rate, &kink_rate, &kink_utilization);
```

### 04 Collateralized Lending
[View Source](https://github.com/Soroban-Cookbook/Soroban-Cookbook-/tree/main/examples/defi/04-collateralized-lending)

[Live Demo](https://soroban.stellar.org/docs)

```rust
client.initialize(&ltv_ratio, &liquidation_threshold, &liquidation_incentive, &partial_liquidation_ratio);
```

### 05 Amm Router
[View Source](https://github.com/Soroban-Cookbook/Soroban-Cookbook-/tree/main/examples/defi/13-amm-router)

[Live Demo](https://soroban.stellar.org/docs)

```rust
client.initialize();
```

### 05 Flash Loans
[View Source](https://github.com/Soroban-Cookbook/Soroban-Cookbook-/tree/main/examples/defi/05-flash-loans)

[Live Demo](https://soroban.stellar.org/docs)

```rust
pub trait FlashLoanReceiver {
    fn on_flash_loan(env: Env, initiator: Address, token: Address, amount: i128, fee: i128);
}
```

### 06 Flash Loan Use Cases
[View Source](https://github.com/Soroban-Cookbook/Soroban-Cookbook-/tree/main/examples/defi/06-flash-loan-use-cases)

[Live Demo](https://soroban.stellar.org/docs)

```rust
// Code snippet coming soon
```

### 07 Staking Pool
[View Source](https://github.com/Soroban-Cookbook/Soroban-Cookbook-/tree/main/examples/defi/07-staking-pool)

[Live Demo](https://soroban.stellar.org/docs)

```rust
// Code snippet coming soon
```

### 08 Liquidity Mining
[View Source](https://github.com/Soroban-Cookbook/Soroban-Cookbook-/tree/main/examples/defi/08-liquidity-mining)

[Live Demo](https://soroban.stellar.org/docs)

```rust
// One-time setup
fn initialize(env: Env, admin: Address);

// Create a new pool
fn add_pool(env: Env, pool_id: u32, lp_token: Address, reward_token: Address, reward_rate: i128);

// Change the reward rate (settles existing rewards first)
fn set_reward_rate(env: Env, pool_id: u32, new_rate: i128);

// Pause or resume a pool
fn set_pool_active(env: Env, pool_id: u32, active: bool);
```

## Nfts

### 01 Basic Nft
[View Source](https://github.com/Soroban-Cookbook/Soroban-Cookbook-/tree/main/examples/nfts/01-basic-nft)

[Live Demo](https://soroban.stellar.org/docs)

```rust
// Code snippet coming soon
```

### 01 Nft Metadata
[View Source](https://github.com/Soroban-Cookbook/Soroban-Cookbook-/tree/main/examples/nfts/02-nft-metadata)

[Live Demo](https://soroban.stellar.org/docs)

```rust
pub fn initialize(
    env: Env,
    admin: Address,
    name: String,
    symbol: String,
    base_uri: String,   // pass "" to use per-token image URIs
) -> Result<(), NftError>
```

### 02 Nft Marketplace
[View Source](https://github.com/Soroban-Cookbook/Soroban-Cookbook-/tree/main/examples/nfts/04-nft-marketplace)

[Live Demo](https://soroban.stellar.org/docs)

```rust
// Code snippet coming soon
```

### 02 Nft Metadata
[View Source](https://github.com/Soroban-Cookbook/Soroban-Cookbook-/tree/main/examples/nfts/02-nft-metadata)

[Live Demo](https://soroban.stellar.org/docs)

```rust
// Code snippet coming soon
```

## Governance

### 01 Voting Time Constraints
[View Source](https://github.com/Soroban-Cookbook/Soroban-Cookbook-/tree/main/examples/governance/03-voting-time-constraints)

[Live Demo](https://soroban.stellar.org/docs)

```rust
// Code snippet coming soon
```

### 04 Proposal Lifecycle
[View Source](https://github.com/Soroban-Cookbook/Soroban-Cookbook-/tree/main/examples/governance/04-proposal-lifecycle)

[Live Demo](https://soroban.stellar.org/docs)

```rust
// Code snippet coming soon
```

## Tokens

### 01 Sep41 Token
[View Source](https://github.com/Soroban-Cookbook/Soroban-Cookbook-/tree/main/examples/tokens/01-sep41-token)

[Live Demo](https://soroban.stellar.org/docs)

```rust
// Code snippet coming soon
```

### 02 Sep41 Extensions
[View Source](https://github.com/Soroban-Cookbook/Soroban-Cookbook-/tree/main/examples/tokens/02-sep41-extensions)

[Live Demo](https://soroban.stellar.org/docs)

```rust
pub struct Transfer {
    pub to: Address,
    pub amount: i128,  // must be > 0
}
```

### 03 Optimized Operations
[View Source](https://github.com/Soroban-Cookbook/Soroban-Cookbook-/tree/main/examples/tokens/03-optimized-operations)

[Live Demo](https://soroban.stellar.org/docs)

```rust
pub fn batch_transfer(
    env: Env,
    user: Address,
    recipients: Vec<BatchTransfer>,
) -> Result<(), OptimizedError> {
    // Process all transfers in ONE contract call
    for recipient_data in recipients.iter() {
        // Update balances
    }
    Ok(())
}
```

### Allowance Pattern
[View Source](https://github.com/Soroban-Cookbook/Soroban-Cookbook-/tree/main/examples/tokens/05-allowance-pattern)

[Live Demo](https://soroban.stellar.org/docs)

```rust
// Code snippet coming soon
```

### Mint Burn
[View Source](https://github.com/Soroban-Cookbook/Soroban-Cookbook-/tree/main/examples/tokens/04-mint-burn)

[Live Demo](https://soroban.stellar.org/docs)

```rust
// Code snippet coming soon
```

### Multi Token Balance Manager
[View Source](https://github.com/Soroban-Cookbook/Soroban-Cookbook-/tree/main/examples/tokens/08-multi-token-balance-manager)

[Live Demo](https://soroban.stellar.org/docs)

```rust
manager.register_token(
    &admin,
    &token_address,
    &TokenMetadata {
        name,
        symbol,
        decimals: 7,
        standard: MetadataStandard::Sep41,
    },
);
```

### Optimized Token Ops
[View Source](https://github.com/Soroban-Cookbook/Soroban-Cookbook-/tree/main/examples/tokens/09-optimized-token-ops)

[Live Demo](https://soroban.stellar.org/docs)

```rust
// Code snippet coming soon
```

### Token Metadata
[View Source](https://github.com/Soroban-Cookbook/Soroban-Cookbook-/tree/main/examples/tokens/07-token-metadata)

[Live Demo](https://soroban.stellar.org/docs)

```rust
// Decimals are set once and never exposed through an update path.
// Changing decimals after tokens are in circulation would mean that
// a balance of 1_000_0000000 (7 decimals = 1000.0) silently becomes
// 1_000_0000000 (6 decimals = 10000.0) â€” a 10Ã— reinterpretation with
// no on-chain record of the change.
pub fn decimals(env: Env) -> Result<u32, MetadataError> {
    read_decimals(&env)
}
```

### Token Wrapper
[View Source](https://github.com/Soroban-Cookbook/Soroban-Cookbook-/tree/main/examples/tokens/06-token-wrapper)

[Live Demo](https://soroban.stellar.org/docs)

```rust
pub fn wrap(env: Env, user: Address, amount: i128) -> Result<i128, WrapperError> {
    user.require_auth();

    let wrapper = env.current_contract_address();
    TokenClient::new(&env, &underlying).transfer(&user, &wrapper, &amount);

    // Mint exactly `amount` wrapped shares after validating arithmetic.
    // The full contract stores per-user balances and total supply.
    Ok(new_balance)
}
```

