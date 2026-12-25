#![allow(deprecated)]
//! Tests for the Multiplier facet on its own, without the diamond proxy.

use super::*;
use soroban_sdk::{symbol_short, testutils::Address as _, vec};

fn deploy(env: &Env) -> FacetMultiplierContractClient<'_> {
    let contract_id = env.register(FacetMultiplierContract, ());
    FacetMultiplierContractClient::new(env, &contract_id)
}

#[test]
fn test_init_multiplier_rejects_second_call() {
    let env = Env::default();
    env.mock_all_auths();
    let client = deploy(&env);
    let diamond = Address::generate(&env);

    client.init_multiplier(&diamond);
    assert_eq!(
        client.try_init_multiplier(&diamond),
        Err(Ok(SecurityError::AlreadyInitialized))
    );
}

#[test]
fn test_multiply_returns_product_when_called_by_diamond() {
    let env = Env::default();
    env.mock_all_auths();
    let client = deploy(&env);
    let diamond = Address::generate(&env);
    client.init_multiplier(&diamond);

    assert_eq!(client.multiply(&diamond, &2, &3), 6);
    assert_eq!(client.multiply(&diamond, &-7, &4), -28);
}

#[test]
fn test_multiply_rejects_caller_other_than_diamond() {
    let env = Env::default();
    env.mock_all_auths();
    let client = deploy(&env);
    let diamond = Address::generate(&env);
    let intruder = Address::generate(&env);
    client.init_multiplier(&diamond);

    assert_eq!(
        client.try_multiply(&intruder, &2, &3),
        Err(Ok(SecurityError::InvalidCaller))
    );
}

#[test]
fn test_multiply_fails_before_init() {
    let env = Env::default();
    env.mock_all_auths();
    let client = deploy(&env);
    let caller = Address::generate(&env);

    assert_eq!(
        client.try_multiply(&caller, &2, &3),
        Err(Ok(SecurityError::NotInitialized))
    );
}

#[test]
fn test_support_reports_multiply_only() {
    let env = Env::default();
    let client = deploy(&env);

    assert!(client.support(&vec![&env, symbol_short!("multiply")]));
    assert!(!client.support(&vec![&env, symbol_short!("add")]));
    assert!(!client.support(&vec![&env]));
}
