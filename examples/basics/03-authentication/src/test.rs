#![allow(deprecated)]
use super::*;
use soroban_sdk::{
    symbol_short,
    testutils::{Address as _, Ledger, MockAuth, MockAuthInvoke},
    vec, Env, IntoVal,
};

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
fn test_admin_action_non_admin_returns_not_admin() {
    // Proves a mocked non-admin signer receives the exact NotAdmin contract error.
    let env = Env::default();
    let (client, _admin) = setup_initialized(&env);
    let attacker = Address::generate(&env);
    assert_eq!(
        client.try_admin_action(&attacker, &10),
        Err(Ok(AuthError::NotAdmin))
    );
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

/// Benchmark the transfer function with authentication.
#[test]
fn test_transfer_benchmark() {
    extern crate std;
    let env = Env::default();
    let (client, admin) = setup_initialized(&env);
    let user1 = Address::generate(&env);
    let user2 = Address::generate(&env);

    client.set_balance(&admin, &user1, &1000);

    std::println!("--- Transfer with Auth Benchmark ---");
    env.budget().reset_default();
    client.transfer(&user1, &user2, &100);
    env.budget().print();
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
// Negative Authentication Tests
// ---------------------------------------------------------------------------

#[test]
#[should_panic(expected = "HostError")]
fn test_transfer_missing_auth() {
    let env = Env::default();
    let (client, admin) = setup_initialized(&env);
    let from = Address::generate(&env);
    let to = Address::generate(&env);

    client.set_balance(&admin, &from, &1000);
    // Disable all-auth-mocking and provide nothing, forcing an auth failure
    env.mock_auths(&[]);
    client.transfer(&from, &to, &300);
}

#[test]
#[should_panic(expected = "HostError")]
fn test_approve_missing_auth() {
    let env = Env::default();
    let (client, admin) = setup_initialized(&env);
    let owner = Address::generate(&env);
    let spender = Address::generate(&env);

    client.set_balance(&admin, &owner, &1000);
    // Disable all-auth-mocking
    env.mock_auths(&[]);
    client.approve(&owner, &spender, &500);
}

#[test]
#[should_panic(expected = "HostError")]
fn test_transfer_from_missing_spender_auth() {
    let env = Env::default();
    let (client, admin) = setup_initialized(&env);
    let owner = Address::generate(&env);
    let spender = Address::generate(&env);
    let recipient = Address::generate(&env);

    client.set_balance(&admin, &owner, &1000);
    client.approve(&owner, &spender, &500);

    // Disable all-auth-mocking
    env.mock_auths(&[]);

    // This requires `spender.require_auth()`
    client.transfer_from(&spender, &owner, &recipient, &200);
}

#[test]
#[should_panic(expected = "HostError")]
fn test_admin_action_missing_auth() {
    let env = Env::default();
    let (client, admin) = setup_initialized(&env);

    // Disable all-auth-mocking
    env.mock_auths(&[]);

    // This requires `admin.require_auth()`
    client.admin_action(&admin, &10);
}

#[test]
#[should_panic(expected = "HostError")]
fn test_multi_sig_missing_one_auth() {
    let env = Env::default();
    let contract_id = env.register_contract(None, AuthContract);
    let client = AuthContractClient::new(&env, &contract_id);
    let signers = vec![
        &env,
        Address::generate(&env),
        Address::generate(&env),
        Address::generate(&env),
        Address::generate(&env),
    ];

    // Setting mock auths to empty causes any require_auth to panic
    env.mock_auths(&[]);

    client.multi_sig_action(&signers, &10);
}

// ---------------------------------------------------------------------------
// Role-Based Access Control Tests
// ---------------------------------------------------------------------------

#[test]
fn test_grant_role() {
    let env = Env::default();
    let (client, admin) = setup_initialized(&env);
    let user = Address::generate(&env);

    client.grant_role(&admin, &user, &Role::Moderator);
    assert_eq!(client.get_role(&user), Role::Moderator as u32);
}

#[test]
fn test_revoke_role() {
    let env = Env::default();
    let (client, admin) = setup_initialized(&env);
    let user = Address::generate(&env);

    client.grant_role(&admin, &user, &Role::Admin);
    assert_eq!(client.get_role(&user), Role::Admin as u32);

    client.revoke_role(&admin, &user);
    assert_eq!(client.get_role(&user), Role::User as u32);
}

#[test]
fn test_has_role() {
    let env = Env::default();
    let (client, admin) = setup_initialized(&env);
    let user = Address::generate(&env);

    client.grant_role(&admin, &user, &Role::Moderator);
    assert!(client.has_role(&user, &Role::Moderator));
    assert!(client.has_role(&user, &Role::User));
    assert!(!client.has_role(&user, &Role::Admin));
}

#[test]
fn test_admin_role_action_success() {
    let env = Env::default();
    let (client, admin) = setup_initialized(&env);
    let user = Address::generate(&env);

    client.grant_role(&admin, &user, &Role::Admin);
    assert_eq!(client.admin_role_action(&user, &10), 20);
}

#[test]
#[should_panic(expected = "Error(Contract, #8)")]
fn test_admin_role_action_insufficient_role() {
    let env = Env::default();
    let (client, admin) = setup_initialized(&env);
    let user = Address::generate(&env);

    client.grant_role(&admin, &user, &Role::User);
    client.admin_role_action(&user, &10);
}

#[test]
fn test_moderator_action_with_moderator() {
    let env = Env::default();
    let (client, admin) = setup_initialized(&env);
    let user = Address::generate(&env);

    client.grant_role(&admin, &user, &Role::Moderator);
    assert_eq!(client.moderator_action(&user, &10), 20);
}

#[test]
fn test_moderator_action_with_admin() {
    let env = Env::default();
    let (client, admin) = setup_initialized(&env);
    let user = Address::generate(&env);

    client.grant_role(&admin, &user, &Role::Admin);
    assert_eq!(client.moderator_action(&user, &10), 20);
}

#[test]
#[should_panic(expected = "Error(Contract, #8)")]
fn test_moderator_action_with_user_fails() {
    let env = Env::default();
    let (client, admin) = setup_initialized(&env);
    let user = Address::generate(&env);

    client.grant_role(&admin, &user, &Role::User);
    client.moderator_action(&user, &10);
}

// ---------------------------------------------------------------------------
// Time-Based Restrictions Tests
// ---------------------------------------------------------------------------

#[test]
fn test_set_time_lock() {
    let env = Env::default();
    let (client, admin) = setup_initialized(&env);

    client.set_time_lock(&admin, &1000);
    // Time lock is set, verified by attempting a time-locked action
}

#[test]
fn test_time_locked_action_before_unlock() {
    let env = Env::default();
    env.ledger().with_mut(|li| li.timestamp = 500);
    let (client, admin) = setup_initialized(&env);
    let user = Address::generate(&env);

    client.set_time_lock(&admin, &1000);

    let result = client.try_time_locked_action(&user);
    assert_eq!(result, Err(Ok(AuthError::TimeLocked)));
}

#[test]
fn test_time_locked_action_after_unlock() {
    let env = Env::default();
    env.ledger().with_mut(|li| li.timestamp = 1500);
    let (client, admin) = setup_initialized(&env);
    let user = Address::generate(&env);

    client.set_time_lock(&admin, &1000);
    assert_eq!(client.time_locked_action(&user), 1500);
}

#[test]
fn test_set_cooldown() {
    let env = Env::default();
    let (client, admin) = setup_initialized(&env);

    client.set_cooldown(&admin, &300);
    // Cooldown is set, verified by attempting a cooldown action
}

#[test]
fn test_cooldown_action_first_call() {
    let env = Env::default();
    env.ledger().with_mut(|li| li.timestamp = 1000);
    let (client, admin) = setup_initialized(&env);
    let user = Address::generate(&env);

    client.set_cooldown(&admin, &300);
    assert_eq!(client.cooldown_action(&user), 1000);
}

#[test]
fn test_cooldown_action_within_period() {
    let env = Env::default();
    env.ledger().with_mut(|li| li.timestamp = 1000);
    let (client, admin) = setup_initialized(&env);
    let user = Address::generate(&env);

    client.set_cooldown(&admin, &300);
    client.cooldown_action(&user);

    env.ledger().with_mut(|li| li.timestamp = 1200);
    let result = client.try_cooldown_action(&user);
    assert_eq!(result, Err(Ok(AuthError::CooldownActive)));
}

#[test]
fn test_cooldown_action_after_period() {
    let env = Env::default();
    env.ledger().with_mut(|li| li.timestamp = 1000);
    let (client, admin) = setup_initialized(&env);
    let user = Address::generate(&env);

    client.set_cooldown(&admin, &300);
    client.cooldown_action(&user);

    env.ledger().with_mut(|li| li.timestamp = 1400);
    assert_eq!(client.cooldown_action(&user), 1400);
}

// ---------------------------------------------------------------------------
// State-Based Authorization Tests
// ---------------------------------------------------------------------------

#[test]
fn test_set_state() {
    let env = Env::default();
    let (client, admin) = setup_initialized(&env);

    client.set_state(&admin, &ContractState::Paused);
    assert_eq!(client.get_state(), ContractState::Paused as u32);
}

#[test]
fn test_active_only_action_when_active() {
    let env = Env::default();
    env.ledger().with_mut(|li| li.timestamp = 1000);
    let (client, admin) = setup_initialized(&env);
    let user = Address::generate(&env);

    client.set_state(&admin, &ContractState::Active);
    assert_eq!(client.active_only_action(&user), 1000);
}

#[test]
fn test_active_only_action_when_paused() {
    let env = Env::default();
    let (client, admin) = setup_initialized(&env);
    let user = Address::generate(&env);

    client.set_state(&admin, &ContractState::Paused);
    let result = client.try_active_only_action(&user);
    assert_eq!(result, Err(Ok(AuthError::InvalidState)));
}

#[test]
fn test_active_only_action_when_frozen() {
    let env = Env::default();
    let (client, admin) = setup_initialized(&env);
    let user = Address::generate(&env);

    client.set_state(&admin, &ContractState::Frozen);
    let result = client.try_active_only_action(&user);
    assert_eq!(result, Err(Ok(AuthError::InvalidState)));
}

#[test]
fn test_default_state_is_active() {
    let env = Env::default();
    env.ledger().with_mut(|li| li.timestamp = 1000);
    let (client, _admin) = setup_initialized(&env);
    let user = Address::generate(&env);

    assert_eq!(client.get_state(), ContractState::Active as u32);
    assert_eq!(client.active_only_action(&user), 1000);
}

// ---------------------------------------------------------------------------
// Negative Amount Tests
// ---------------------------------------------------------------------------

#[test]
fn test_transfer_negative_or_zero_amount_fails() {
    let env = Env::default();
    let (client, admin) = setup_initialized(&env);
    let user1 = Address::generate(&env);
    let user2 = Address::generate(&env);

    client.set_balance(&admin, &user1, &1000);

    let res_zero = client.try_transfer(&user1, &user2, &0);
    assert_eq!(res_zero, Err(Ok(AuthError::InvalidAmount)));

    let res_neg = client.try_transfer(&user1, &user2, &-50);
    assert_eq!(res_neg, Err(Ok(AuthError::InvalidAmount)));
}

#[test]
fn test_transfer_max_amount_succeeds() {
    // Proves the largest positive i128 amount can be transferred without overflow.
    let env = Env::default();
    let (client, admin) = setup_initialized(&env);
    let sender = Address::generate(&env);
    let recipient = Address::generate(&env);

    client.set_balance(&admin, &sender, &i128::MAX);
    client.transfer(&sender, &recipient, &i128::MAX);

    assert_eq!(client.get_balance(&sender), 0);
    assert_eq!(client.get_balance(&recipient), i128::MAX);
}

#[test]
fn test_transfer_recipient_overflow_preserves_balances() {
    // Proves recipient overflow returns Unauthorized without debiting the sender.
    let env = Env::default();
    let (client, admin) = setup_initialized(&env);
    let sender = Address::generate(&env);
    let recipient = Address::generate(&env);

    client.set_balance(&admin, &sender, &1);
    client.set_balance(&admin, &recipient, &i128::MAX);

    assert_eq!(
        client.try_transfer(&sender, &recipient, &1),
        Err(Ok(AuthError::Unauthorized))
    );
    assert_eq!(client.get_balance(&sender), 1);
    assert_eq!(client.get_balance(&recipient), i128::MAX);
}

#[test]
fn test_transfer_rejects_wrong_signer() {
    // Proves a different address cannot authorize a transfer for the account owner.
    let env = Env::default();
    let (client, admin) = setup_initialized(&env);
    let sender = Address::generate(&env);
    let recipient = Address::generate(&env);
    let attacker = Address::generate(&env);
    client.set_balance(&admin, &sender, &100);

    env.set_auths(&[MockAuth {
        address: &attacker,
        invoke: &MockAuthInvoke {
            contract: &client.address,
            fn_name: "transfer",
            args: (&sender, &recipient, &10i128).into_val(&env),
            sub_invokes: &[],
        },
    }
    .into()]);

    assert!(matches!(
        client.try_transfer(&sender, &recipient, &10),
        Err(Err(_))
    ));
    assert_eq!(client.get_balance(&sender), 100);
}

#[test]
fn test_approve_negative_or_zero_amount_fails() {
    let env = Env::default();
    let (client, _admin) = setup_initialized(&env);
    let owner = Address::generate(&env);
    let spender = Address::generate(&env);

    let res_zero = client.try_approve(&owner, &spender, &0);
    assert_eq!(res_zero, Err(Ok(AuthError::InvalidAmount)));

    let res_neg = client.try_approve(&owner, &spender, &-50);
    assert_eq!(res_neg, Err(Ok(AuthError::InvalidAmount)));
}

#[test]
fn test_transfer_from_max_amount_succeeds() {
    // Proves the maximum balance and allowance can be consumed in one transfer.
    let env = Env::default();
    let (client, admin) = setup_initialized(&env);
    let owner = Address::generate(&env);
    let spender = Address::generate(&env);
    let recipient = Address::generate(&env);

    client.set_balance(&admin, &owner, &i128::MAX);
    client.approve(&owner, &spender, &i128::MAX);
    client.transfer_from(&spender, &owner, &recipient, &i128::MAX);

    assert_eq!(client.get_balance(&owner), 0);
    assert_eq!(client.get_balance(&recipient), i128::MAX);
}

#[test]
fn test_multi_sig_empty_signer_list_returns_value() {
    // Proves an empty signer list adds no signers to the returned value.
    let env = Env::default();
    let contract_id = env.register_contract(None, AuthContract);
    let client = AuthContractClient::new(&env, &contract_id);
    env.mock_all_auths();

    assert_eq!(client.multi_sig_action(&vec![&env], &10), 10);
}

#[test]
fn test_secure_operation_rejects_wrong_signer() {
    // Proves a different address cannot authorize a secure operation for the user.
    let env = Env::default();
    let contract_id = env.register_contract(None, AuthContract);
    let client = AuthContractClient::new(&env, &contract_id);
    env.mock_all_auths();
    let user = Address::generate(&env);
    let attacker = Address::generate(&env);
    let operation = symbol_short!("action");

    env.set_auths(&[MockAuth {
        address: &attacker,
        invoke: &MockAuthInvoke {
            contract: &client.address,
            fn_name: "secure_operation",
            args: (&user, &operation).into_val(&env),
            sub_invokes: &[],
        },
    }
    .into()]);

    assert!(matches!(
        client.try_secure_operation(&user, &operation),
        Err(Err(_))
    ));
}

#[test]
fn test_transfer_from_negative_or_zero_amount_fails() {
    let env = Env::default();
    let (client, admin) = setup_initialized(&env);
    let owner = Address::generate(&env);
    let spender = Address::generate(&env);
    let recipient = Address::generate(&env);

    client.set_balance(&admin, &owner, &1000);
    client.approve(&owner, &spender, &500);

    let res_zero = client.try_transfer_from(&spender, &owner, &recipient, &0);
    assert_eq!(res_zero, Err(Ok(AuthError::InvalidAmount)));

    let res_neg = client.try_transfer_from(&spender, &owner, &recipient, &-50);
    assert_eq!(res_neg, Err(Ok(AuthError::InvalidAmount)));
}
