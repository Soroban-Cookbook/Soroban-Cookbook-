use super::*;
use soroban_sdk::{symbol_short, testutils::{Address as _, Events as _}, vec, Env, Symbol, TryFromVal};

// ---------------------------------------------------------------------------
// Helpers
// ---------------------------------------------------------------------------

fn setup_initialized(env: &Env) -> (AuthContractClient<'_>, Address) {
    let contract_id = env.register_contract(None, AuthContract);
    let client = AuthContractClient::new(env, &contract_id);
    let admin = Address::generate(env);
    env.mock_all_auths();
    client.initialize(&admin);
    (client, admin)
}

// ---------------------------------------------------------------------------
// Initialization
// ---------------------------------------------------------------------------

#[test]
fn test_initialize_sets_admin() {
    let env = Env::default();
    let (client, admin) = setup_initialized(&env);
    assert_eq!(client.get_admin(), Some(admin));
}

#[test]
#[should_panic(expected = "Error(Contract, #3)")]
fn test_initialize_twice_fails() {
    let env = Env::default();
    let (client, admin) = setup_initialized(&env);
    client.initialize(&admin);
}

// ---------------------------------------------------------------------------
// Admin-only actions
// ---------------------------------------------------------------------------

#[test]
fn test_admin_action_doubles_value() {
    let env = Env::default();
    let (client, admin) = setup_initialized(&env);
    assert_eq!(client.admin_action(&admin, &10), 20);
}

#[test]
#[should_panic(expected = "Error(Contract, #2)")]
fn test_admin_action_non_admin_fails() {
    let env = Env::default();
    let (client, _admin) = setup_initialized(&env);
    let attacker = Address::generate(&env);
    client.admin_action(&attacker, &10);
}

#[test]
fn test_set_balance_admin_only() {
    let env = Env::default();
    let (client, admin) = setup_initialized(&env);
    let user = Address::generate(&env);
    client.set_balance(&admin, &user, &5000);
    assert_eq!(client.get_balance(&user), 5000);
}

#[test]
#[should_panic(expected = "Error(Contract, #2)")]
fn test_set_balance_non_admin_fails() {
    let env = Env::default();
    let (client, _admin) = setup_initialized(&env);
    let non_admin = Address::generate(&env);
    let user = Address::generate(&env);
    client.set_balance(&non_admin, &user, &5000);
}

// ---------------------------------------------------------------------------
// Transfer
// ---------------------------------------------------------------------------

#[test]
fn test_transfer_updates_balances() {
    let env = Env::default();
    let (client, admin) = setup_initialized(&env);
    let user1 = Address::generate(&env);
    let user2 = Address::generate(&env);

    client.set_balance(&admin, &user1, &1000);
    client.transfer(&user1, &user2, &300);

    assert_eq!(client.get_balance(&user1), 700);
    assert_eq!(client.get_balance(&user2), 300);
}

#[test]
#[should_panic(expected = "Error(Contract, #4)")]
fn test_transfer_insufficient_balance_fails() {
    let env = Env::default();
    let (client, admin) = setup_initialized(&env);
    let user1 = Address::generate(&env);
    let user2 = Address::generate(&env);

    client.set_balance(&admin, &user1, &100);
    client.transfer(&user1, &user2, &500);
}

// ---------------------------------------------------------------------------
// Allowance (approve + transfer_from)
// ---------------------------------------------------------------------------

#[test]
fn test_approve_and_transfer_from() {
    let env = Env::default();
    let (client, admin) = setup_initialized(&env);
    let owner = Address::generate(&env);
    let spender = Address::generate(&env);
    let recipient = Address::generate(&env);

    client.set_balance(&admin, &owner, &1000);
    client.approve(&owner, &spender, &500);
    client.transfer_from(&spender, &owner, &recipient, &200);

    assert_eq!(client.get_balance(&owner), 800);
    assert_eq!(client.get_balance(&recipient), 200);
}

#[test]
#[should_panic(expected = "Error(Contract, #1)")]
fn test_transfer_from_exceeds_allowance() {
    let env = Env::default();
    let (client, admin) = setup_initialized(&env);
    let owner = Address::generate(&env);
    let spender = Address::generate(&env);
    let recipient = Address::generate(&env);

    client.set_balance(&admin, &owner, &1000);
    client.approve(&owner, &spender, &100);
    client.transfer_from(&spender, &owner, &recipient, &200);
}

// ---------------------------------------------------------------------------
// Multi-sig
// ---------------------------------------------------------------------------

#[test]
fn test_multi_sig_adds_signer_count() {
    let env = Env::default();
    let contract_id = env.register_contract(None, AuthContract);
    let client = AuthContractClient::new(&env, &contract_id);
    env.mock_all_auths();

    let signers = vec![
        &env,
        Address::generate(&env),
        Address::generate(&env),
        Address::generate(&env),
    ];
    assert_eq!(client.multi_sig_action(&signers, &10), 13);
}

// ---------------------------------------------------------------------------
// Secure operation
// ---------------------------------------------------------------------------

#[test]
fn test_secure_operation_success() {
    let env = Env::default();
    let contract_id = env.register_contract(None, AuthContract);
    let client = AuthContractClient::new(&env, &contract_id);
    env.mock_all_auths();

    let user = Address::generate(&env);
    let result = client.secure_operation(&user, &symbol_short!("action"));
    assert_eq!(result.get(0).unwrap(), symbol_short!("success"));
}

#[test]
#[should_panic(expected = "Error(Contract, #1)")]
fn test_secure_operation_invalid_fails() {
    let env = Env::default();
    let contract_id = env.register_contract(None, AuthContract);
    let client = AuthContractClient::new(&env, &contract_id);
    env.mock_all_auths();

    let user = Address::generate(&env);
    client.secure_operation(&user, &symbol_short!("invalid"));
}

// ---------------------------------------------------------------------------
// Emit event
// ---------------------------------------------------------------------------

#[test]
fn test_emit_event() {
    let env = Env::default();
    let contract_id = env.register_contract(None, AuthContract);
    let client = AuthContractClient::new(&env, &contract_id);
    env.mock_all_auths();

    let user = Address::generate(&env);
    // Should not panic.
    client.emit_event(&user, &symbol_short!("hello"));
}

// ---------------------------------------------------------------------------
// EVENT EMISSION TESTS
// ---------------------------------------------------------------------------
// These tests verify that authentication patterns correctly emit events
// with proper topics and payloads for off-chain indexing and monitoring.
// ---------------------------------------------------------------------------

#[test]
fn test_emit_event_emits_event_with_proper_structure() {
    let env = Env::default();
    let contract_id = env.register_contract(None, AuthContract);
    let client = AuthContractClient::new(&env, &contract_id);
    env.mock_all_auths();

    let user = Address::generate(&env);
    let message = symbol_short!("action");

    client.emit_event(&user, &message);

    let events = env.events().all();
    assert_eq!(events.len(), 1, "emit_event must emit exactly one event");

    let (_contract_id, topics, data) = events.get(0).unwrap();

    // Verify topic structure: ("event", user_address)
    assert_eq!(topics.len(), 2, "emit_event event must have 2 topics");

    let topic0: Symbol = Symbol::try_from_val(&env, &topics.get(0).unwrap()).unwrap();
    assert_eq!(topic0, symbol_short!("event"));

    // Topic 1 should be the user address (indexed for off-chain querying)
    let topic1: Address = Address::try_from_val(&env, &topics.get(1).unwrap()).unwrap();
    assert_eq!(topic1, user);

    // Data payload should contain the message
    let data_message: Symbol = Symbol::try_from_val(&env, &data).unwrap();
    assert_eq!(data_message, message);
}

#[test]
fn test_emit_event_different_users_distinct_topics() {
    // Verifies that different users result in different topic values,
    // enabling off-chain indexers to filter events by user
    let env = Env::default();
    let contract_id = env.register_contract(None, AuthContract);
    let client = AuthContractClient::new(&env, &contract_id);
    env.mock_all_auths();

    let user1 = Address::generate(&env);
    let user2 = Address::generate(&env);

    client.emit_event(&user1, &symbol_short!("action1"));
    client.emit_event(&user2, &symbol_short!("action2"));

    let events = env.events().all();
    assert_eq!(events.len(), 2);

    // Both events have same event topic[0]
    let (_cid1, topics1, _) = events.get(0).unwrap();
    let (_cid2, topics2, _) = events.get(1).unwrap();

    let t0_1: Symbol = Symbol::try_from_val(&env, &topics1.get(0).unwrap()).unwrap();
    let t0_2: Symbol = Symbol::try_from_val(&env, &topics2.get(0).unwrap()).unwrap();
    assert_eq!(t0_1, symbol_short!("event"));
    assert_eq!(t0_2, symbol_short!("event"));

    // But topic[1] differs (user address)
    let t1_1: Address = Address::try_from_val(&env, &topics1.get(1).unwrap()).unwrap();
    let t1_2: Address = Address::try_from_val(&env, &topics2.get(1).unwrap()).unwrap();
    assert_ne!(
        t1_1, t1_2,
        "Different users must have different topic[1] values"
    );
}

#[test]
fn test_emit_event_different_messages_in_data() {
    // Verifies that different messages appear in data payload
    let env = Env::default();
    let contract_id = env.register_contract(None, AuthContract);
    let client = AuthContractClient::new(&env, &contract_id);
    env.mock_all_auths();

    let user = Address::generate(&env);

    client.emit_event(&user, &symbol_short!("login"));
    let events1 = env.events().all();

    client.emit_event(&user, &symbol_short!("logout"));
    let events2 = env.events().all();

    // Extract data from both events
    let (_cid1, _topics1, data1) = events1.get(0).unwrap();
    let (_cid2, _topics2, data2) = events2.get(0).unwrap();

    let msg1: Symbol = Symbol::try_from_val(&env, &data1).unwrap();
    let msg2: Symbol = Symbol::try_from_val(&env, &data2).unwrap();

    assert_eq!(msg1, symbol_short!("login"));
    assert_eq!(msg2, symbol_short!("logout"));
}
