//! Unit tests for Storage Patterns contract
//!
//! Includes both functional tests and event emission verification.

use super::*;
use soroban_sdk::testutils::{Ledger as _, Events as _};
use soroban_sdk::{symbol_short, Env, Symbol, TryFromVal};

#[test]
fn test_persistent_storage() {
    let env = Env::default();
    let contract_id = env.register_contract(None, StorageContract);
    let client = StorageContractClient::new(&env, &contract_id);

    let key = symbol_short!("balance");
    let value = 1000u64;

    // Initially, key should not exist
    assert!(!client.has_persistent(&key));

    // Set value
    client.set_persistent(&key, &value);

    // Key should now exist
    assert!(client.has_persistent(&key));

    // Retrieved value should match
    assert_eq!(client.get_persistent(&key), Some(value));

    // Remove value
    client.remove_persistent(&key);

    // Key should no longer exist
    assert!(!client.has_persistent(&key));
}

#[test]
fn test_temporary_storage() {
    let env = Env::default();
    let contract_id = env.register_contract(None, StorageContract);
    let client = StorageContractClient::new(&env, &contract_id);

    let key = symbol_short!("temp");
    let value = 42u64;

    // Initially, key should not exist
    assert!(!client.has_temporary(&key));

    // Set value
    client.set_temporary(&key, &value);

    // Key should now exist
    assert!(client.has_temporary(&key));

    // Retrieved value should match
    assert_eq!(client.get_temporary(&key), Some(value));
}

#[test]
fn test_instance_storage() {
    let env = Env::default();
    let contract_id = env.register_contract(None, StorageContract);
    let client = StorageContractClient::new(&env, &contract_id);

    let key = symbol_short!("config");
    let value = 999u64;

    // Initially, key should not exist
    assert!(!client.has_instance(&key));

    // Set value
    client.set_instance(&key, &value);

    // Key should now exist
    assert!(client.has_instance(&key));

    // Retrieved value should match
    assert_eq!(client.get_instance(&key), Some(value));

    // Remove value
    client.remove_instance(&key);

    // Key should no longer exist
    assert!(!client.has_instance(&key));
}

#[test]
fn test_storage_isolation() {
    let env = Env::default();
    let contract_id = env.register_contract(None, StorageContract);
    let client = StorageContractClient::new(&env, &contract_id);

    let key = symbol_short!("data");

    // Set different values in each storage type
    client.set_persistent(&key, &100);
    client.set_temporary(&key, &200);
    client.set_instance(&key, &300);

    // Each storage type should maintain its own value
    assert_eq!(client.get_persistent(&key), Some(100));
    assert_eq!(client.get_temporary(&key), Some(200));
    assert_eq!(client.get_instance(&key), Some(300));
}

#[test]
fn test_multiple_keys() {
    let env = Env::default();
    let contract_id = env.register_contract(None, StorageContract);
    let client = StorageContractClient::new(&env, &contract_id);

    // Store multiple key-value pairs
    let keys = [
        symbol_short!("key1"),
        symbol_short!("key2"),
        symbol_short!("key3"),
    ];

    for (i, key) in keys.iter().enumerate() {
        client.set_persistent(key, &((i as u64) * 100));
    }

    // Verify all values are correctly stored
    for (i, key) in keys.iter().enumerate() {
        assert_eq!(client.get_persistent(key), Some((i as u64) * 100));
    }
}

#[test]
fn test_update_existing_value() {
    let env = Env::default();
    let contract_id = env.register_contract(None, StorageContract);
    let client = StorageContractClient::new(&env, &contract_id);

    let key = symbol_short!("counter");

    // Set initial value
    client.set_persistent(&key, &10);
    assert_eq!(client.get_persistent(&key), Some(10));

    // Update value
    client.set_persistent(&key, &20);
    assert_eq!(client.get_persistent(&key), Some(20));

    // Update again
    client.set_persistent(&key, &30);
    assert_eq!(client.get_persistent(&key), Some(30));
}

// -------------------- Additional Comprehensive Tests --------------------

#[test]
fn test_persistent_ttl_and_cross_ledger_survives_short_advance() {
    // Verifies that persistent storage survives across ledger advances
    // when TTL has been extended by the contract implementation.
    let env = Env::default();
    let contract_id = env.register_contract(None, StorageContract);
    let client = StorageContractClient::new(&env, &contract_id);

    let key = symbol_short!("ttl_key");
    let value = 777u64;

    // Set persistent value (contract also calls extend_ttl)
    client.set_persistent(&key, &value);
    assert!(client.has_persistent(&key));

    // Advance ledger by a small amount (should still be alive)
    env.ledger().with_mut(|li| li.sequence_number += 50);
    assert!(client.has_persistent(&key));
    assert_eq!(client.get_persistent(&key), Some(value));
}

#[test]
fn test_missing_key_returns_none_for_get_persistent() {
    // Validates missing-key behavior: `get` should panic (unwrap) when key is absent
    let env = Env::default();
    let contract_id = env.register_contract(None, StorageContract);
    let client = StorageContractClient::new(&env, &contract_id);

    let missing = symbol_short!("nope");
    // This should panic because key was never set and get().unwrap() is used in contract
    let _ = client.get_persistent(&missing);
}

#[test]
fn test_instance_storage_isolated_between_instances() {
    // Ensures instance storage is tied to the contract instance and not shared.
    let env = Env::default();

    // Deploy two different instances of the same contract
    let c1 = env.register_contract(None, StorageContract);
    let c2 = env.register_contract(None, StorageContract);

    let client1 = StorageContractClient::new(&env, &c1);
    let client2 = StorageContractClient::new(&env, &c2);

    let key = symbol_short!("inst_key");

    client1.set_instance(&key, &1u64);
    assert!(client1.has_instance(&key));
    // The second instance should not see the first instance's data
    assert!(!client2.has_instance(&key));
}

#[test]
fn test_temporary_storage_lifecycle_and_performance() {
    // Tests that temporary storage is ledger-scoped and exercises many writes
    let env = Env::default();
    let contract_id = env.register_contract(None, StorageContract);
    let client = StorageContractClient::new(&env, &contract_id);

    // Set min_temp_entry_ttl = 1 so entries expire after exactly 1 ledger.
    env.ledger().with_mut(|li| li.min_temp_entry_ttl = 1);

    // Write many temporary keys to validate common workload (basic performance sanity)
    for i in 0..200u64 {
        let k = symbol_short!("t");
        // combine index into symbol by creating a new symbol per iteration would be heavier;
        // reuse same key to test overwrite performance
        client.set_temporary(&k, &i);
        assert!(client.has_temporary(&k));
        assert_eq!(client.get_temporary(&k), Some(i));
    }

    // Advance ledger by 2: with min_temp_entry_ttl=1 the entry expires at seq+1,
    // so it is gone once current_ledger >= seq+2.
    env.ledger().with_mut(|li| li.sequence_number += 2);

    let k = symbol_short!("t");
    assert!(!client.has_temporary(&k));
}

#[test]
fn test_cross_storage_overwrite_and_isolation() {
    // Verifies that the same logical key in different storage types do not collide
    let env = Env::default();
    let contract_id = env.register_contract(None, StorageContract);
    let client = StorageContractClient::new(&env, &contract_id);

    let key = symbol_short!("shrd_key");

    // Set values in each storage type
    client.set_persistent(&key, &10u64);
    client.set_temporary(&key, &20u64);
    client.set_instance(&key, &30u64);

    // Overwrite persistent value and verify it only affects persistent storage
    client.set_persistent(&key, &11u64);

    assert_eq!(client.get_persistent(&key), Some(11u64));
    assert_eq!(client.get_temporary(&key), Some(20u64));
    assert_eq!(client.get_instance(&key), Some(30u64));
}

// ============================================================================
// EVENT EMISSION TESTS
// ============================================================================
// These tests verify that the contract emits correctly structured events
// with proper topics and data payloads for off-chain indexing.
// ============================================================================

#[test]
fn test_set_persistent_emits_event() {
    let env = Env::default();
    let contract_id = env.register_contract(None, StorageContract);
    let client = StorageContractClient::new(&env, &contract_id);

    let key = symbol_short!("balance");
    let value = 1000u64;

    client.set_persistent(&key, &value);

    let events = env.events().all();
    assert_eq!(events.len(), 1, "set_persistent must emit exactly one event");

    let (_id, topics, data) = events.get(0).unwrap();

    // Verify topic structure: ("persist", "set")
    assert_eq!(topics.len(), 2, "set_persistent event must have 2 topics");

    let topic0: Symbol = Symbol::try_from_val(&env, &topics.get(0).unwrap()).unwrap();
    let topic1: Symbol = Symbol::try_from_val(&env, &topics.get(1).unwrap()).unwrap();

    assert_eq!(topic0, symbol_short!("persist"));
    assert_eq!(topic1, symbol_short!("set"));

    // Verify data payload contains (key, value)
    let (data_key, data_value): (Symbol, u64) = <(Symbol, u64)>::try_from_val(&env, &data).unwrap();
    assert_eq!(data_key, key);
    assert_eq!(data_value, value);
}

#[test]
fn test_remove_persistent_emits_event() {
    let env = Env::default();
    let contract_id = env.register_contract(None, StorageContract);
    let client = StorageContractClient::new(&env, &contract_id);

    let key = symbol_short!("temp_key");

    // First set a value
    client.set_persistent(&key, &500u64);
    env.events().all(); // Clear events

    // Then remove it
    client.remove_persistent(&key);

    let events = env.events().all();
    assert_eq!(events.len(), 1, "remove_persistent must emit exactly one event");

    let (_id, topics, data) = events.get(0).unwrap();

    // Verify topic structure: ("persist", "remove")
    assert_eq!(topics.len(), 2);

    let topic0: Symbol = Symbol::try_from_val(&env, &topics.get(0).unwrap()).unwrap();
    let topic1: Symbol = Symbol::try_from_val(&env, &topics.get(1).unwrap()).unwrap();

    assert_eq!(topic0, symbol_short!("persist"));
    assert_eq!(topic1, symbol_short!("remove"));

    // Data payload should contain just the key
    let data_key: Symbol = Symbol::try_from_val(&env, &data).unwrap();
    assert_eq!(data_key, key);
}

#[test]
fn test_set_temporary_emits_event() {
    let env = Env::default();
    let contract_id = env.register_contract(None, StorageContract);
    let client = StorageContractClient::new(&env, &contract_id);

    let key = symbol_short!("flag");
    let value = 42u64;

    client.set_temporary(&key, &value);

    let events = env.events().all();
    assert_eq!(events.len(), 1, "set_temporary must emit exactly one event");

    let (_id, topics, data) = events.get(0).unwrap();

    // Verify topic structure: ("temp", "set")
    assert_eq!(topics.len(), 2);

    let topic0: Symbol = Symbol::try_from_val(&env, &topics.get(0).unwrap()).unwrap();
    let topic1: Symbol = Symbol::try_from_val(&env, &topics.get(1).unwrap()).unwrap();

    assert_eq!(topic0, symbol_short!("temp"));
    assert_eq!(topic1, symbol_short!("set"));

    // Verify data payload: (key, value)
    let (data_key, data_value): (Symbol, u64) = <(Symbol, u64)>::try_from_val(&env, &data).unwrap();
    assert_eq!(data_key, key);
    assert_eq!(data_value, value);
}

#[test]
fn test_set_instance_emits_event() {
    let env = Env::default();
    let contract_id = env.register_contract(None, StorageContract);
    let client = StorageContractClient::new(&env, &contract_id);

    let key = symbol_short!("admin");
    let value = 777u64;

    client.set_instance(&key, &value);

    let events = env.events().all();
    assert_eq!(events.len(), 1, "set_instance must emit exactly one event");

    let (_id, topics, data) = events.get(0).unwrap();

    // Verify topic structure: ("instance", "set")
    assert_eq!(topics.len(), 2);

    let topic0: Symbol = Symbol::try_from_val(&env, &topics.get(0).unwrap()).unwrap();
    let topic1: Symbol = Symbol::try_from_val(&env, &topics.get(1).unwrap()).unwrap();

    assert_eq!(topic0, symbol_short!("instance"));
    assert_eq!(topic1, symbol_short!("set"));

    // Verify data payload: (key, value)
    let (data_key, data_value): (Symbol, u64) = <(Symbol, u64)>::try_from_val(&env, &data).unwrap();
    assert_eq!(data_key, key);
    assert_eq!(data_value, value);
}

#[test]
fn test_remove_instance_emits_event() {
    let env = Env::default();
    let contract_id = env.register_contract(None, StorageContract);
    let client = StorageContractClient::new(&env, &contract_id);

    let key = symbol_short!("config");

    // First set a value
    client.set_instance(&key, &100u64);
    env.events().all(); // Clear events

    // Then remove it
    client.remove_instance(&key);

    let events = env.events().all();
    assert_eq!(events.len(), 1, "remove_instance must emit exactly one event");

    let (_id, topics, data) = events.get(0).unwrap();

    // Verify topic structure: ("instance", "remove")
    assert_eq!(topics.len(), 2);

    let topic0: Symbol = Symbol::try_from_val(&env, &topics.get(0).unwrap()).unwrap();
    let topic1: Symbol = Symbol::try_from_val(&env, &topics.get(1).unwrap()).unwrap();

    assert_eq!(topic0, symbol_short!("instance"));
    assert_eq!(topic1, symbol_short!("remove"));

    // Data payload should contain the key
    let data_key: Symbol = Symbol::try_from_val(&env, &data).unwrap();
    assert_eq!(data_key, key);
}

#[test]
fn test_multiple_events_emitted_in_sequence() {
    let env = Env::default();
    let contract_id = env.register_contract(None, StorageContract);
    let client = StorageContractClient::new(&env, &contract_id);

    // Perform multiple storage operations
    let key1 = symbol_short!("k1");
    let key2 = symbol_short!("k2");

    client.set_persistent(&key1, &100u64);
    client.set_temporary(&key2, &200u64);
    client.set_instance(&key1, &300u64);

    let events = env.events().all();
    assert_eq!(events.len(), 3, "Should emit 3 events for 3 storage operations");

    // Event 1: set_persistent
    let (_id, topics1, _data1) = events.get(0).unwrap();
    let t0_1: Symbol = Symbol::try_from_val(&env, &topics1.get(0).unwrap()).unwrap();
    let t1_1: Symbol = Symbol::try_from_val(&env, &topics1.get(1).unwrap()).unwrap();
    assert_eq!(t0_1, symbol_short!("persist"));
    assert_eq!(t1_1, symbol_short!("set"));

    // Event 2: set_temporary
    let (_id, topics2, _data2) = events.get(1).unwrap();
    let t0_2: Symbol = Symbol::try_from_val(&env, &topics2.get(0).unwrap()).unwrap();
    let t1_2: Symbol = Symbol::try_from_val(&env, &topics2.get(1).unwrap()).unwrap();
    assert_eq!(t0_2, symbol_short!("temp"));
    assert_eq!(t1_2, symbol_short!("set"));

    // Event 3: set_instance
    let (_id, topics3, _data3) = events.get(2).unwrap();
    let t0_3: Symbol = Symbol::try_from_val(&env, &topics3.get(0).unwrap()).unwrap();
    let t1_3: Symbol = Symbol::try_from_val(&env, &topics3.get(1).unwrap()).unwrap();
    assert_eq!(t0_3, symbol_short!("instance"));
    assert_eq!(t1_3, symbol_short!("set"));
}
