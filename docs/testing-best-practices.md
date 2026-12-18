# Soroban Testing Best Practices

A comprehensive guide to writing effective tests for Soroban smart contracts, with emphasis on event emission verification and off-chain indexing correctness.

## Overview

Testing Soroban contracts requires verifying three key aspects:
1. **Functional correctness** – state changes work as expected
2. **Event emission** – correct events are emitted with proper topics and payloads
3. **Authorization** – only authorized callers can perform restricted actions

This guide focuses on event testing, which is critical for off-chain systems that rely on event indexing.

## Table of Contents

- [Event Emission Testing](#event-emission-testing)
- [Event Topic Design](#event-topic-design)
- [Testing Patterns](#testing-patterns)
- [Complete Example](#complete-example)

---

## Event Emission Testing

### Why Test Events?

Events are the primary mechanism for off-chain indexing in Soroban. Broken or missing event emissions silently corrupt indexers and monitoring systems. Unlike on-chain state, broken events are **impossible to fix retroactively**.

**Key principles:**
- Every state-mutating function should emit events
- Event topics and data must match the documented schema
- Off-chain systems depend on topics being queryable

### The Soroban Event API

Events in Soroban consist of:
- **Topics** (up to 4): discrete, indexed, filterable identifiers (contract name, action, keys)
- **Data**: the rich payload (amounts, timestamps, structs) – not indexed

```rust
env.events().publish(
    (topic_1, topic_2, topic_3, topic_4),  // up to 4 topics
    data_payload,                           // arbitrary SCVal
);
```

### Testing Event Emission

Use the `testutils::Events as _` trait to access event inspection in tests:

```rust
use soroban_sdk::testutils::Events as _;

#[test]
fn test_transfer_emits_event() {
    let env = Env::default();
    let contract_id = env.register_contract(None, MyContract);
    let client = MyContractClient::new(&env, &contract_id);

    let from = Address::generate(&env);
    let to = Address::generate(&env);

    client.transfer(&from, &to, &100);

    // Retrieve all events emitted during the contract invocation
    let events = env.events().all();
    assert_eq!(events.len(), 1);

    let (_contract_id, topics, data) = events.get(0).unwrap();
    
    // Verify topic count and values
    assert_eq!(topics.len(), 3);
    let action: Symbol = Symbol::try_from_val(&env, &topics.get(0).unwrap()).unwrap();
    assert_eq!(action, symbol_short!("transfer"));

    // Verify data payload
    let (amount, memo): (u64, u64) = <(u64, u64)>::try_from_val(&env, &data).unwrap();
    assert_eq!(amount, 100);
}
```

---

## Event Topic Design

### Topic Layout Convention

Use this standard layout to enable efficient off-chain filtering:

| Topic | Purpose | Example | Queryable |
|-------|---------|---------|-----------|
| 0 | Action/event type | `"transfer"` | ✅ Primary filter |
| 1 | Primary entity | `from: Address` | ✅ Secondary filter |
| 2 | Secondary entity | `to: Address` | ✅ Tertiary filter |
| 3 | Sub-type/status | `status: Symbol` | ✅ Optional filter |
| Data | Rich payload | `{ amount, memo }` | ✅ Read after filtering |

### Design Guidelines

**✅ DO:**
- Place the most-commonly filtered field in the earliest topic position
- Use topics for discrete, searchable identifiers (addresses, symbols, small integers)
- Keep topics short and consistent across all events in your contract
- Reserve the data payload for values that are **read after filtering** but not used to filter

**❌ DON'T:**
- Put large arrays or complex types in topics
- Mix topic schemas across events (inconsistent naming/ordering)
- Use topics for values that never need to be filtered
- Emit events with inconsistent topic counts

### Multi-Topic Hierarchy Example

For contracts with multiple sub-systems, use a hierarchical topic structure:

```rust
// Good: category, action, entity hierarchy
env.events().publish(
    (
        symbol_short!("defi"),        // topic[0]: category
        symbol_short!("swap"),        // topic[1]: action
        pool_id,                      // topic[2]: entity being acted upon
    ),
    amount,  // data: amount swapped (read after filtering)
);

// Off-chain queries:
// • All defi events:          topic[0] == "defi"
// • All swaps:                topic[0] == "defi" AND topic[1] == "swap"
// • Swaps on specific pool:   topic[0] == "defi" AND topic[1] == "swap" AND topic[2] == pool_id
```

---

## Testing Patterns

### Pattern 1: Basic Event Emission

Verify that a function emits the expected event.

```rust
#[test]
fn test_transfer_emits_one_event() {
    let env = Env::default();
    let contract_id = env.register_contract(None, TokenContract);
    let client = TokenContractClient::new(&env, &contract_id);
    env.mock_all_auths();

    let from = Address::generate(&env);
    let to = Address::generate(&env);

    client.transfer(&from, &to, &1000);

    let events = env.events().all();
    assert_eq!(events.len(), 1, "transfer must emit exactly one event");
}
```

### Pattern 2: Event Topic Structure Verification

Verify that topics match the documented schema.

```rust
#[test]
fn test_transfer_topic_structure() {
    let env = Env::default();
    let contract_id = env.register_contract(None, TokenContract);
    let client = TokenContractClient::new(&env, &contract_id);
    env.mock_all_auths();

    let from = Address::generate(&env);
    let to = Address::generate(&env);

    client.transfer(&from, &to, &500);

    let (_id, topics, _data) = env.events().all().get(0).unwrap();

    // Verify topic count
    assert_eq!(topics.len(), 3, "transfer event must have 3 topics");

    // Verify topic[0]: action name
    let action: Symbol = Symbol::try_from_val(&env, &topics.get(0).unwrap()).unwrap();
    assert_eq!(action, symbol_short!("transfer"));

    // Verify topic[1]: sender (indexed for filtering)
    let topic_from: Address = Address::try_from_val(&env, &topics.get(1).unwrap()).unwrap();
    assert_eq!(topic_from, from);

    // Verify topic[2]: recipient (indexed for filtering)
    let topic_to: Address = Address::try_from_val(&env, &topics.get(2).unwrap()).unwrap();
    assert_eq!(topic_to, to);
}
```

### Pattern 3: Event Data Payload Verification

Verify that the data payload deserializes correctly with expected values.

```rust
#[test]
fn test_config_update_data_payload() {
    let env = Env::default();
    let contract_id = env.register_contract(None, ConfigContract);
    let client = ConfigContractClient::new(&env, &contract_id);
    env.mock_all_auths();

    client.update_config(&symbol_short!("fee"), &100, &200);

    let (_id, _topics, data) = env.events().all().get(0).unwrap();

    // Deserialize payload struct
    let payload: ConfigUpdateEvent = ConfigUpdateEvent::try_from_val(&env, &data).unwrap();
    assert_eq!(payload.old_value, 100);
    assert_eq!(payload.new_value, 200);
}
```

### Pattern 4: Multiple Events in Sequence

Verify that multiple operations emit multiple distinct events.

```rust
#[test]
fn test_multiple_operations_emit_multiple_events() {
    let env = Env::default();
    let contract_id = env.register_contract(None, TokenContract);
    let client = TokenContractClient::new(&env, &contract_id);
    env.mock_all_auths();

    let user1 = Address::generate(&env);
    let user2 = Address::generate(&env);
    let user3 = Address::generate(&env);

    // Perform three transfers
    client.transfer(&user1, &user2, &100);
    client.transfer(&user2, &user3, &50);
    client.transfer(&user3, &user1, &25);

    let events = env.events().all();
    assert_eq!(events.len(), 3, "Three transfers should emit three events");

    // Verify each event has correct structure
    for i in 0..3u32 {
        let (_id, topics, _data) = events.get(i).unwrap();
        let action: Symbol = Symbol::try_from_val(&env, &topics.get(0).unwrap()).unwrap();
        assert_eq!(action, symbol_short!("transfer"));
    }
}
```

### Pattern 5: Clearing Events Between Operations

Clear emitted events before testing the next operation.

```rust
#[test]
fn test_set_and_remove_events() {
    let env = Env::default();
    let contract_id = env.register_contract(None, StorageContract);
    let client = StorageContractClient::new(&env, &contract_id);

    let key = symbol_short!("config");

    // Set a value – emits event
    client.set(&key, &100);
    let set_events = env.events().all();
    assert_eq!(set_events.len(), 1);

    // Clear events for next operation
    env.events().all();

    // Remove the value – emits event
    client.remove(&key);
    let remove_events = env.events().all();
    assert_eq!(remove_events.len(), 1);

    // Verify they're different event types
    let set_action: Symbol = Symbol::try_from_val(&env, &set_events.get(0).unwrap().1.get(0).unwrap()).unwrap();
    let remove_action: Symbol = Symbol::try_from_val(&env, &remove_events.get(0).unwrap().1.get(0).unwrap()).unwrap();
    
    assert_eq!(set_action, symbol_short!("set"));
    assert_eq!(remove_action, symbol_short!("remove"));
}
```

### Pattern 6: Queryable Topics for Off-Chain Indexing

Verify that multiple events can be distinguished by topic values (simulating off-chain queries).

```rust
#[test]
fn test_events_queryable_by_sender() {
    // This test verifies that an off-chain indexer watching topic[1] == alice
    // would see only events where alice is the sender.
    let env = Env::default();
    let contract_id = env.register_contract(None, TokenContract);
    let client = TokenContractClient::new(&env, &contract_id);
    env.mock_all_auths();

    let alice = Address::generate(&env);
    let bob = Address::generate(&env);
    let carol = Address::generate(&env);

    // Alice sends to Carol
    client.transfer(&alice, &carol, &100);
    // Bob sends to Carol
    client.transfer(&bob, &carol, &200);

    let events = env.events().all();
    assert_eq!(events.len(), 2);

    // Extract senders from topic[1]
    let (_, topics1, _) = events.get(0).unwrap();
    let (_, topics2, _) = events.get(1).unwrap();

    let sender1: Address = Address::try_from_val(&env, &topics1.get(1).unwrap()).unwrap();
    let sender2: Address = Address::try_from_val(&env, &topics2.get(1).unwrap()).unwrap();

    // Verify they're different and match our expected values
    assert_eq!(sender1, alice);
    assert_eq!(sender2, bob);
    assert_ne!(sender1, sender2);
}
```

---

## Complete Example

Here's a complete contract with comprehensive event testing:

### Contract Code

```rust
#![no_std]

use soroban_sdk::{contract, contractimpl, contracttype, symbol_short, Address, Env, Symbol};

#[contracttype]
pub struct TransferEvent {
    pub from: Address,
    pub to: Address,
    pub amount: u64,
}

#[contract]
pub struct TokenContract;

#[contractimpl]
impl TokenContract {
    pub fn transfer(env: Env, from: Address, to: Address, amount: u64) {
        // Emit event with structured topics
        env.events().publish(
            (symbol_short!("transfer"), from.clone(), to.clone()),
            amount,
        );
    }
}

#[cfg(test)]
mod test {
    use super::*;
    use soroban_sdk::testutils::{Address as _, Events as _};
    use soroban_sdk::{Address, Env, Symbol, TryFromVal};

    #[test]
    fn test_transfer_emits_event_with_all_parties() {
        let env = Env::default();
        let contract_id = env.register_contract(None, TokenContract);
        let client = TokenContractClient::new(&env, &contract_id);

        let from = Address::generate(&env);
        let to = Address::generate(&env);
        let amount = 500u64;

        client.transfer(&from, &to, &amount);

        let events = env.events().all();
        assert_eq!(events.len(), 1);

        let (_id, topics, data) = events.get(0).unwrap();

        // Verify topic structure: (action, from, to)
        assert_eq!(topics.len(), 3);

        let action: Symbol = Symbol::try_from_val(&env, &topics.get(0).unwrap()).unwrap();
        assert_eq!(action, symbol_short!("transfer"));

        let topic_from: Address = Address::try_from_val(&env, &topics.get(1).unwrap()).unwrap();
        assert_eq!(topic_from, from);

        let topic_to: Address = Address::try_from_val(&env, &topics.get(2).unwrap()).unwrap();
        assert_eq!(topic_to, to);

        // Verify data: amount
        let data_amount: u64 = u64::try_from_val(&env, &data).unwrap();
        assert_eq!(data_amount, amount);
    }

    #[test]
    fn test_multiple_transfers_queryable_by_sender() {
        let env = Env::default();
        let contract_id = env.register_contract(None, TokenContract);
        let client = TokenContractClient::new(&env, &contract_id);

        let alice = Address::generate(&env);
        let bob = Address::generate(&env);
        let carol = Address::generate(&env);

        client.transfer(&alice, &carol, &100);
        client.transfer(&bob, &carol, &200);

        let events = env.events().all();
        assert_eq!(events.len(), 2);

        // Off-chain indexer can filter by sender (topic[1])
        for (i, expected_sender) in [alice.clone(), bob.clone()].iter().enumerate() {
            let (_id, topics, _) = events.get(i as u32).unwrap();
            let sender: Address = Address::try_from_val(&env, &topics.get(1).unwrap()).unwrap();
            assert_eq!(&sender, expected_sender);
        }
    }
}
```

---

## Checklist for Event Testing

Before deploying a contract, verify:

- [ ] Every state-mutating function emits events
- [ ] Event topics match the documented schema
- [ ] Topics are properly indexed for off-chain queries
- [ ] Data payloads contain complete information
- [ ] Multiple events can be distinguished by topic values
- [ ] Event deserialization works correctly in tests
- [ ] Topic count is consistent across similar operations
- [ ] Events are emitted with the correct values, not stale data

---

## Common Pitfalls

### ❌ Pitfall 1: Not Testing Event Data

```rust
// BAD: Only verifies event exists, not its content
#[test]
fn test_transfer_emits() {
    client.transfer(&from, &to, &100);
    assert!(!env.events().all().is_empty());  // Insufficient!
}

// GOOD: Verify data matches expected values
#[test]
fn test_transfer_emits_with_correct_values() {
    client.transfer(&from, &to, &100);
    let (_id, topics, data) = env.events().all().get(0).unwrap();
    let amount: u64 = u64::try_from_val(&env, &data).unwrap();
    assert_eq!(amount, 100);
}
```

### ❌ Pitfall 2: Inconsistent Topic Ordering

```rust
// BAD: Inconsistent topic ordering breaks off-chain queries
env.events().publish((user, action), amount);     // Transfer event
env.events().publish((action, user), amount);     // Mint event (different order!)

// GOOD: Consistent ordering across all events
env.events().publish((symbol_short!("transfer"), user), amount);
env.events().publish((symbol_short!("mint"), user), amount);
```

### ❌ Pitfall 3: Putting Complex Types in Topics

```rust
// BAD: Vec and struct in topics (not queryable)
env.events().publish(
    (symbol_short!("swap"), vec_of_tokens, swap_struct),
    amount,
);

// GOOD: Simple types in topics, complex payload in data
env.events().publish(
    (symbol_short!("swap"), token_symbol, pool_id),
    amount,
);
```

---

## Related Documentation

- [Event Emission Patterns](./best-practices.md#events-with-auth)
- [Off-Chain Indexing Guide](https://developers.stellar.org/docs/learn/storing-data)
- [Soroban SDK Event API](https://docs.rs/soroban-sdk/latest/soroban_sdk/)
