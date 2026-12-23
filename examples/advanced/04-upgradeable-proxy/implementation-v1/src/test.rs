#![allow(deprecated)]
//! Tests for the v1 implementation on its own, without the proxy.

use super::*;
use soroban_sdk::Env;

fn deploy(env: &Env) -> ImplementationV1Client<'_> {
    let contract_id = env.register(ImplementationV1, ());
    ImplementationV1Client::new(env, &contract_id)
}

#[test]
fn test_add_returns_sum() {
    let env = Env::default();
    let client = deploy(&env);

    assert_eq!(client.add(&2, &3), 5);
    assert_eq!(client.add(&-10, &4), -6);
}

#[test]
fn test_sub_returns_difference() {
    let env = Env::default();
    let client = deploy(&env);

    assert_eq!(client.sub(&10, &4), 6);
    assert_eq!(client.sub(&4, &10), -6);
}

#[test]
fn test_add_overflow_is_rejected() {
    let env = Env::default();
    let client = deploy(&env);

    assert!(client.try_add(&i128::MAX, &1).is_err());
}

#[test]
fn test_sub_underflow_is_rejected() {
    let env = Env::default();
    let client = deploy(&env);

    assert!(client.try_sub(&i128::MIN, &1).is_err());
}
