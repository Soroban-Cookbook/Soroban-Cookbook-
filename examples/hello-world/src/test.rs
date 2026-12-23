#![cfg(test)]
#![allow(deprecated)]

use super::*;
use soroban_sdk::{symbol_short, vec, Env, Symbol};

fn setup_client(env: &Env) -> HelloContractClient<'_> {
    let contract_id = env.register_contract(None, HelloContract);
    env.mock_all_auths();
    HelloContractClient::new(env, &contract_id)
}

#[test]
fn test_hello() {
    // 1. Initialize the environment.
    // The `Env::default()` gives us an empty execution environment for testing.
    let env = Env::default();

    // 2. Register the contract and create a client.
    // The `HelloContractClient` is generated automatically by the `#[contractimpl]` macro.
    // It provides a convenient way to call contract functions in our tests.
    let client = setup_client(&env);

    // 3. Invoke the contract function.
    // We call the `hello` function, passing a short symbol "World".
    // We don't need to pass the `env` explicitly through the client.
    let words = client.hello(&symbol_short!("World"));

    // 4. Assert the expected outcome.
    // We check if the returned vector matches our expected vector of ["Hello", "World"].
    assert_eq!(
        words,
        vec![&env, symbol_short!("Hello"), symbol_short!("World")]
    );
}

#[test]
fn test_hello_with_empty_symbol() {
    // Proves an empty symbol is preserved as the greeting target.
    let env = Env::default();
    let client = setup_client(&env);
    let empty = Symbol::new(&env, "");

    assert_eq!(
        client.hello(&empty),
        vec![&env, symbol_short!("Hello"), empty]
    );
}

#[test]
fn test_hello_with_single_character_symbol() {
    // Proves the smallest non-empty target symbol is returned unchanged.
    let env = Env::default();
    let client = setup_client(&env);
    let target = symbol_short!("A");

    assert_eq!(
        client.hello(&target),
        vec![&env, symbol_short!("Hello"), target]
    );
}

#[test]
fn test_hello_with_nine_character_symbol() {
    // Proves a symbol at the short-symbol macro limit is accepted.
    let env = Env::default();
    let client = setup_client(&env);
    let target = symbol_short!("123456789");

    assert_eq!(
        client.hello(&target),
        vec![&env, symbol_short!("Hello"), target]
    );
}

#[test]
fn test_hello_with_ten_character_symbol() {
    // Proves symbols longer than the short-symbol macro limit remain supported.
    let env = Env::default();
    let client = setup_client(&env);
    let target = Symbol::new(&env, "1234567890");

    assert_eq!(
        client.hello(&target),
        vec![&env, symbol_short!("Hello"), target]
    );
}

#[test]
fn test_hello_with_maximum_length_symbol() {
    // Proves the maximum 32-character symbol is accepted without truncation.
    let env = Env::default();
    let client = setup_client(&env);
    let target = Symbol::new(&env, "12345678901234567890123456789012");

    assert_eq!(
        client.hello(&target),
        vec![&env, symbol_short!("Hello"), target]
    );
}

#[test]
fn test_hello_with_hello_symbol() {
    // Proves a target equal to the greeting is retained as a separate vector element.
    let env = Env::default();
    let client = setup_client(&env);
    let target = symbol_short!("Hello");

    assert_eq!(
        client.hello(&target),
        vec![&env, symbol_short!("Hello"), symbol_short!("Hello")]
    );
}
