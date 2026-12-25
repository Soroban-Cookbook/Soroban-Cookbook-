#![allow(deprecated)]
//! Tests for the Adder facet on its own, without the diamond proxy.

use super::*;
use soroban_sdk::{symbol_short, testutils::Address as _, vec};

fn deploy(env: &Env) -> FacetAdderContractClient<'_> {
    let contract_id = env.register(FacetAdderContract, ());
    FacetAdderContractClient::new(env, &contract_id)
}

#[test]
fn test_init_adder_rejects_second_call() {
    let env = Env::default();
    env.mock_all_auths();
    let client = deploy(&env);
    let diamond = Address::generate(&env);

    client.init_adder(&diamond);
    assert_eq!(
        client.try_init_adder(&diamond),
        Err(Ok(SecurityError::AlreadyInitialized))
    );
}

#[test]
fn test_add_returns_sum_when_called_by_diamond() {
    let env = Env::default();
    env.mock_all_auths();
    let client = deploy(&env);
    let diamond = Address::generate(&env);
    client.init_adder(&diamond);

    assert_eq!(client.add(&diamond, &2, &3), 5);
    assert_eq!(client.add(&diamond, &-7, &4), -3);
}

#[test]
fn test_add_rejects_caller_other_than_diamond() {
    let env = Env::default();
    env.mock_all_auths();
    let client = deploy(&env);
    let diamond = Address::generate(&env);
    let intruder = Address::generate(&env);
    client.init_adder(&diamond);

    assert_eq!(
        client.try_add(&intruder, &2, &3),
        Err(Ok(SecurityError::InvalidCaller))
    );
}

#[test]
fn test_add_fails_before_init() {
    let env = Env::default();
    env.mock_all_auths();
    let client = deploy(&env);
    let caller = Address::generate(&env);

    assert_eq!(
        client.try_add(&caller, &2, &3),
        Err(Ok(SecurityError::NotInitialized))
    );
}

#[test]
fn test_support_reports_add_only() {
    let env = Env::default();
    let client = deploy(&env);

    assert!(client.support(&vec![&env, symbol_short!("add")]));
    assert!(!client.support(&vec![&env, symbol_short!("multiply")]));
    assert!(!client.support(&vec![&env]));
}
