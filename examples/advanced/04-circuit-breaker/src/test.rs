use super::*;
use soroban_sdk::{
    testutils::{Address as _, Ledger},
    Address, Env,
};

fn setup() -> (Env, Address, CircuitBreakerContractClient<'static>) {
    let env = Env::default();
    env.mock_all_auths();
    let contract_id = env.register_contract(None, CircuitBreakerContract);
    let client = CircuitBreakerContractClient::new(&env, &contract_id);
    let admin = Address::generate(&env);
    client.initialize(&admin);
    (env, admin, client)
}

#[test]
fn test_initialize_and_defaults() {
    let (_env, _admin, client) = setup();
    assert_eq!(client.get_state(), CircuitState::Active);
    assert_eq!(client.get_failure_count(), 0);
    assert_eq!(client.get_failure_threshold(), 3);
    assert_eq!(client.get_recovery_window(), 100);
}

#[test]
fn test_unauthorized_initialize_fails() {
    let env = Env::default();
    let contract_id = env.register_contract(None, CircuitBreakerContract);
    let client = CircuitBreakerContractClient::new(&env, &contract_id);
    let admin = Address::generate(&env);
    // Do not mock auths - this should fail with Abort since auth is not provided
    let result = client.try_initialize(&admin);
    assert!(matches!(result, Err(Err(_))));
}

#[test]
fn test_pause_and_resume_manual() {
    let (_env, _admin, client) = setup();
    client.set_pause(&true);
    assert_eq!(client.get_state(), CircuitState::Paused);
    client.set_pause(&false);
    assert_eq!(client.get_state(), CircuitState::Active);
}

#[test]
fn test_configure_rejects_invalid_values() {
    let (_env, _admin, client) = setup();
    let result = client.try_configure(&0, &10);
    assert_eq!(result, Err(Ok(CircuitError::InvalidThreshold)));
    let result = client.try_configure(&2, &0);
    assert_eq!(result, Err(Ok(CircuitError::InvalidRecoveryWindow)));
}

#[test]
fn test_auto_pause_after_threshold_failures() {
    let (_env, admin, client) = setup();
    client.fail(&admin);
    client.fail(&admin);
    client.fail(&admin);
    assert_eq!(client.get_state(), CircuitState::Paused);
    assert_eq!(client.get_failure_count(), 3);
}

#[test]
fn test_execute_is_blocked_when_paused() {
    let (_env, admin, client) = setup();
    client.fail(&admin);
    client.fail(&admin);
    client.fail(&admin);
    let result = client.try_execute(&admin);
    assert_eq!(result, Err(Ok(CircuitError::CircuitPaused)));
}

#[test]
fn test_recovery_window_measured_in_ledgers() {
    let (env, admin, client) = setup();
    client.configure(&2, &100);
    client.fail(&admin);
    client.fail(&admin);
    assert_eq!(client.get_state(), CircuitState::Paused);
    let trip_ledger = client.get_last_failure_ledger();

    // Advancing the ledger timestamp alone must NOT recover the circuit,
    // because the recovery window is counted in ledger sequence numbers.
    env.ledger().with_mut(|l| l.timestamp += 1_000);
    assert_eq!(
        client.try_execute(&admin),
        Err(Ok(CircuitError::CircuitPaused))
    );
    assert_eq!(client.get_state(), CircuitState::Paused);

    // One ledger short of the window: still paused.
    env.ledger().with_mut(|l| l.sequence = trip_ledger + 99);
    assert_eq!(
        client.try_execute(&admin),
        Err(Ok(CircuitError::CircuitPaused))
    );
    assert_eq!(client.get_state(), CircuitState::Paused);

    // Exactly the recovery window in ledgers: the circuit reopens.
    env.ledger().with_mut(|l| l.sequence = trip_ledger + 100);
    client.execute(&admin);
    assert_eq!(client.get_state(), CircuitState::Active);
    assert_eq!(client.get_failure_count(), 0);
    assert_eq!(client.get_last_failure_ledger(), 0);
}

#[test]
fn test_recovery_window_reopens_circuit() {
    let (env, admin, client) = setup();
    client.fail(&admin);
    client.fail(&admin);
    client.fail(&admin);
    env.ledger().with_mut(|l| l.sequence += 101);
    client.execute(&admin);
    assert_eq!(client.get_state(), CircuitState::Active);
    assert_eq!(client.get_failure_count(), 0);
}

#[test]
fn test_success_resets_failure_count() {
    let (_env, admin, client) = setup();
    client.fail(&admin);
    client.fail(&admin);
    client.execute(&admin);
    assert_eq!(client.get_failure_count(), 0);
}
