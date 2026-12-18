extern crate std;

use super::*;
use soroban_sdk::{
    testutils::{Address as _, Ledger, Events as _},
    Address, Bytes, Env, Symbol, TryFromVal,
};

fn setup() -> (Env, Address, TimelockContractClient<'static>) {
    let env = Env::default();
    env.mock_all_auths();
    let contract_id = env.register_contract(None, TimelockContract);
    let client = TimelockContractClient::new(&env, &contract_id);
    let admin = Address::generate(&env);
    client.initialize(&admin);
    (env, admin, client)
}

fn op_id(env: &Env, s: &[u8]) -> Bytes {
    Bytes::from_slice(env, s)
}

// ── queue ────────────────────────────────────────────────────────────────────

#[test]
fn test_queue_success() {
    let (env, _admin, client) = setup();
    let id = op_id(&env, b"op1");
    client.queue(&id, &MIN_DELAY);
    // should be in Pending state immediately after queuing
    assert_eq!(client.get_state(&id), OperationState::Pending);
}

#[test]
#[should_panic(expected = "Delay out of range")]
fn test_queue_delay_too_short() {
    let (env, _admin, client) = setup();
    client.queue(&op_id(&env, b"op2"), &(MIN_DELAY - 1));
}

#[test]
#[should_panic(expected = "Delay out of range")]
fn test_queue_delay_too_long() {
    let (env, _admin, client) = setup();
    client.queue(&op_id(&env, b"op3"), &(MAX_DELAY + 1));
}

#[test]
#[should_panic(expected = "Operation already queued")]
fn test_queue_duplicate() {
    let (env, _admin, client) = setup();
    let id = op_id(&env, b"op4");
    client.queue(&id, &MIN_DELAY);
    client.queue(&id, &MIN_DELAY); // second call should panic
}

// ── execute ──────────────────────────────────────────────────────────────────

#[test]
fn test_execute_after_delay() {
    let (env, _admin, client) = setup();
    let id = op_id(&env, b"exec1");
    client.queue(&id, &MIN_DELAY);

    // advance ledger time past the delay
    env.ledger().with_mut(|l| l.timestamp += MIN_DELAY + 1);

    assert_eq!(client.get_state(&id), OperationState::Ready);
    client.execute(&id);
    // after execution the operation is gone
    assert_eq!(client.get_state(&id), OperationState::Unknown);
}

#[test]
#[should_panic(expected = "Too early")]
fn test_execute_too_early() {
    let (env, _admin, client) = setup();
    let id = op_id(&env, b"early1");
    client.queue(&id, &MIN_DELAY);
    // do NOT advance time
    client.execute(&id);
}

#[test]
#[should_panic(expected = "Operation not found")]
fn test_execute_nonexistent() {
    let (env, _admin, client) = setup();
    client.execute(&op_id(&env, b"ghost"));
}

#[test]
#[should_panic(expected = "Operation not found")]
fn test_execute_replay() {
    let (env, _admin, client) = setup();
    let id = op_id(&env, b"replay1");
    client.queue(&id, &MIN_DELAY);
    env.ledger().with_mut(|l| l.timestamp += MIN_DELAY + 1);
    client.execute(&id);
    client.execute(&id); // replay — must panic
}

// ── cancel ───────────────────────────────────────────────────────────────────

#[test]
fn test_cancel_success() {
    let (env, _admin, client) = setup();
    let id = op_id(&env, b"cancel1");
    client.queue(&id, &MIN_DELAY);
    client.cancel(&id);
    assert_eq!(client.get_state(&id), OperationState::Unknown);
}

#[test]
#[should_panic(expected = "Operation not found")]
fn test_cancel_nonexistent() {
    let (env, _admin, client) = setup();
    client.cancel(&op_id(&env, b"ghost2"));
}

// ── auth guards ──────────────────────────────────────────────────────────────

#[test]
#[should_panic(expected = "HostError: Error(Auth, InvalidAction)")]
fn test_queue_unauthorized() {
    let env = Env::default();
    // no mock_all_auths
    let contract_id = env.register_contract(None, TimelockContract);
    let client = TimelockContractClient::new(&env, &contract_id);
    let admin = Address::generate(&env);
    env.mock_all_auths();
    client.initialize(&admin);
    env.set_auths(&[]); // strip auths
    client.queue(&op_id(&env, b"unauth"), &MIN_DELAY);
}

// ── state helpers ─────────────────────────────────────────────────────────────

#[test]
fn test_get_execute_at() {
    let (env, _admin, client) = setup();
    let id = op_id(&env, b"ts1");
    let before = env.ledger().timestamp();
    client.queue(&id, &MIN_DELAY);
    let execute_at = client.get_execute_at(&id);
    assert_eq!(execute_at, before + MIN_DELAY);
}

#[test]
fn test_get_state_unknown() {
    let (env, _admin, client) = setup();
    assert_eq!(
        client.get_state(&op_id(&env, b"nope")),
        OperationState::Unknown
    );
}

// ============================================================================
// EVENT EMISSION TESTS
// ============================================================================
// These tests verify that the timelock contract emits correctly structured
// events for queue, execute, and cancel operations, enabling off-chain indexing.
// ============================================================================

#[test]
fn test_queue_emits_queued_event() {
    let (env, _admin, client) = setup();
    let op_id = op_id(&env, b"queue_event1");
    let before_ts = env.ledger().timestamp();

    client.queue(&op_id, &MIN_DELAY);

    let events = env.events().all();
    assert_eq!(events.len(), 1, "queue must emit exactly one event");

    let (_contract_id, topics, data) = events.get(0).unwrap();

    // Verify topic structure: ("queued",)
    assert_eq!(topics.len(), 1, "queued event must have 1 topic");

    let topic0: Symbol = Symbol::try_from_val(&env, &topics.get(0).unwrap()).unwrap();
    assert_eq!(topic0, Symbol::new(&env, "queued"));

    // Verify data payload: (operation_id, execute_at)
    let (data_op_id, execute_at): (Bytes, u64) =
        <(Bytes, u64)>::try_from_val(&env, &data).unwrap();
    assert_eq!(data_op_id, op_id);
    assert_eq!(execute_at, before_ts + MIN_DELAY);
}

#[test]
fn test_execute_emits_executed_event() {
    let (env, _admin, client) = setup();
    let op_id = op_id(&env, b"exec_event1");

    client.queue(&op_id, &MIN_DELAY);
    env.events().all(); // Clear queued event

    // Advance time past delay
    env.ledger()
        .with_mut(|l| l.timestamp += MIN_DELAY + 1);
    let exec_ts = env.ledger().timestamp();

    client.execute(&op_id);

    let events = env.events().all();
    assert_eq!(events.len(), 1, "execute must emit exactly one event");

    let (_contract_id, topics, data) = events.get(0).unwrap();

    // Verify topic structure: ("executed",)
    assert_eq!(topics.len(), 1, "executed event must have 1 topic");

    let topic0: Symbol = Symbol::try_from_val(&env, &topics.get(0).unwrap()).unwrap();
    assert_eq!(topic0, Symbol::new(&env, "executed"));

    // Verify data payload: (operation_id, execution_time)
    let (data_op_id, exec_time): (Bytes, u64) =
        <(Bytes, u64)>::try_from_val(&env, &data).unwrap();
    assert_eq!(data_op_id, op_id);
    assert_eq!(exec_time, exec_ts);
}

#[test]
fn test_cancel_emits_cancelled_event() {
    let (env, _admin, client) = setup();
    let op_id = op_id(&env, b"cancel_event1");

    client.queue(&op_id, &MIN_DELAY);
    env.events().all(); // Clear queued event

    client.cancel(&op_id);

    let events = env.events().all();
    assert_eq!(events.len(), 1, "cancel must emit exactly one event");

    let (_contract_id, topics, data) = events.get(0).unwrap();

    // Verify topic structure: ("cancelled",)
    assert_eq!(topics.len(), 1, "cancelled event must have 1 topic");

    let topic0: Symbol = Symbol::try_from_val(&env, &topics.get(0).unwrap()).unwrap();
    assert_eq!(topic0, Symbol::new(&env, "cancelled"));

    // Verify data payload: just the operation_id
    let data_op_id: Bytes = Bytes::try_from_val(&env, &data).unwrap();
    assert_eq!(data_op_id, op_id);
}

#[test]
fn test_complete_operation_lifecycle_events() {
    // Verifies the full sequence of events: queue → execute
    let (env, _admin, client) = setup();
    let op_id = op_id(&env, b"lifecycle1");
    let queue_ts = env.ledger().timestamp();

    // Queue operation
    client.queue(&op_id, &60u64); // 60 second delay
    let mut events = env.events().all();
    assert_eq!(events.len(), 1);

    let (_cid1, t1, d1) = events.get(0).unwrap();
    let evt_type1: Symbol = Symbol::try_from_val(&env, &t1.get(0).unwrap()).unwrap();
    assert_eq!(evt_type1, Symbol::new(&env, "queued"));

    let (_queued_id, queued_ts): (Bytes, u64) = <(Bytes, u64)>::try_from_val(&env, &d1).unwrap();
    assert_eq!(queued_ts, queue_ts + 60);

    // Advance time and execute
    env.ledger().with_mut(|l| l.timestamp += 61);
    let exec_ts = env.ledger().timestamp();

    client.execute(&op_id);

    events = env.events().all();
    assert_eq!(events.len(), 1);

    let (_cid2, t2, d2) = events.get(0).unwrap();
    let evt_type2: Symbol = Symbol::try_from_val(&env, &t2.get(0).unwrap()).unwrap();
    assert_eq!(evt_type2, Symbol::new(&env, "executed"));

    let (_exec_id, exec_time): (Bytes, u64) = <(Bytes, u64)>::try_from_val(&env, &d2).unwrap();
    assert_eq!(exec_time, exec_ts);
}

#[test]
fn test_queue_cancel_events() {
    // Verifies queue → cancel event sequence
    let (env, _admin, client) = setup();
    let op_id = op_id(&env, b"cancel_seq1");

    client.queue(&op_id, &MIN_DELAY);
    let events = env.events().all();
    assert_eq!(events.len(), 1);

    env.events().all(); // Clear queue event

    client.cancel(&op_id);

    let events = env.events().all();
    assert_eq!(events.len(), 1);

    let (_cid, topics, data) = events.get(0).unwrap();
    let evt_type: Symbol = Symbol::try_from_val(&env, &topics.get(0).unwrap()).unwrap();
    assert_eq!(evt_type, Symbol::new(&env, "cancelled"));

    let cancel_op_id: Bytes = Bytes::try_from_val(&env, &data).unwrap();
    assert_eq!(cancel_op_id, op_id);
}

#[test]
fn test_multiple_queue_events() {
    // Verifies that multiple queue operations each emit their own event
    let (env, _admin, client) = setup();

    let op1 = op_id(&env, b"multi1");
    let op2 = op_id(&env, b"multi2");
    let op3 = op_id(&env, b"multi3");

    client.queue(&op1, &MIN_DELAY);
    client.queue(&op2, &(MIN_DELAY + 10));
    client.queue(&op3, &(MIN_DELAY + 20));

    let events = env.events().all();
    assert_eq!(events.len(), 3, "Three queue calls should emit three events");

    for i in 0..3u32 {
        let (_cid, topics, _data) = events.get(i).unwrap();
        let evt_type: Symbol = Symbol::try_from_val(&env, &topics.get(0).unwrap()).unwrap();
        assert_eq!(evt_type, Symbol::new(&env, "queued"));
    }
}
