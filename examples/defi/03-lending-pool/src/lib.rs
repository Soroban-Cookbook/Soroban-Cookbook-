#![cfg_attr(target_family = "wasm", no_std)]
#![allow(deprecated)]

use soroban_sdk::{contract, contractimpl, contracttype, token::TokenClient, Address, Env};
use soroban_validation::ttl::{extend_instance, extend_persistent};

#[derive(Clone)]
#[contracttype]
pub struct UserPosition {
    pub deposit: i128,
    pub borrow: i128,
}

/// Per-user storage key: every position lives in its own persistent entry so
/// the number of users can grow without bound. Storing all positions in a
/// single instance-storage `Map` would grow the instance entry until it hits
/// Soroban's per-entry size limit and make every operation more expensive.
#[derive(Clone)]
#[contracttype]
pub enum DataKey {
    Position(Address),
}

#[contract]
pub struct LendingPool;

fn token_client(env: &Env) -> TokenClient<'_> {
    let token: Address = env
        .storage()
        .instance()
        .get(&soroban_sdk::Symbol::new(env, "token"))
        .unwrap();
    TokenClient::new(env, &token)
}

/// Load one user's position from its own persistent entry, refreshing the
/// entry's TTL when it exists. Unknown users get an empty position.
fn load_position(env: &Env, user: &Address) -> UserPosition {
    let key = DataKey::Position(user.clone());
    if let Some(position) = env.storage().persistent().get(&key) {
        extend_persistent(env, &key);
        position
    } else {
        UserPosition {
            deposit: 0,
            borrow: 0,
        }
    }
}

/// Write one user's position to its own persistent entry and refresh the
/// entry's TTL so active positions never expire.
fn save_position(env: &Env, user: &Address, position: &UserPosition) {
    let key = DataKey::Position(user.clone());
    env.storage().persistent().set(&key, position);
    extend_persistent(env, &key);
}

/// Maximum borrow against `deposit`: a hard-coded 80% limit.
///
/// The multiplication is checked so absurdly large deposits trap with a
/// controlled overflow error instead of silently wrapping.
fn max_borrow(deposit: i128) -> i128 {
    deposit.checked_mul(80).expect("overflow") / 100
}

#[contractimpl]
impl LendingPool {
    pub fn initialize(
        env: Env,
        token: Address,
        base_rate: i128,
        kink_rate: i128,
        kink_utilization: i128,
    ) {
        if env
            .storage()
            .instance()
            .has(&soroban_sdk::Symbol::new(&env, "total_deposits"))
        {
            panic!("already initialized");
        }
        env.storage()
            .instance()
            .set(&soroban_sdk::Symbol::new(&env, "token"), &token);
        env.storage()
            .instance()
            .set(&soroban_sdk::Symbol::new(&env, "total_deposits"), &0i128);
        env.storage()
            .instance()
            .set(&soroban_sdk::Symbol::new(&env, "total_borrows"), &0i128);
        env.storage()
            .instance()
            .set(&soroban_sdk::Symbol::new(&env, "base_rate"), &base_rate);
        env.storage()
            .instance()
            .set(&soroban_sdk::Symbol::new(&env, "kink_rate"), &kink_rate);
        env.storage().instance().set(
            &soroban_sdk::Symbol::new(&env, "kink_utilization"),
            &kink_utilization,
        );
        // Pool totals and configuration live in instance storage; per-user
        // positions are created lazily in persistent storage on first use.
        extend_instance(&env);
    }

    pub fn deposit(env: Env, user: Address, amount: i128) {
        user.require_auth();
        if amount <= 0 {
            panic!("amount must be positive");
        }
        let mut position = load_position(&env, &user);
        position.deposit += amount;
        save_position(&env, &user, &position);

        let mut total_deposits: i128 = env
            .storage()
            .instance()
            .get(&soroban_sdk::Symbol::new(&env, "total_deposits"))
            .unwrap();
        total_deposits += amount;

        env.storage().instance().set(
            &soroban_sdk::Symbol::new(&env, "total_deposits"),
            &total_deposits,
        );
        extend_instance(&env);

        token_client(&env).transfer(&user, env.current_contract_address(), &amount);
    }

    pub fn withdraw(env: Env, user: Address, amount: i128) {
        user.require_auth();
        if amount <= 0 {
            panic!("amount must be positive");
        }
        let mut position = load_position(&env, &user);
        if position.deposit < amount {
            panic!("insufficient deposit");
        }
        position.deposit -= amount;
        let limit = max_borrow(position.deposit);
        if position.borrow > limit {
            panic!("insufficient collateral remaining");
        }
        save_position(&env, &user, &position);

        let mut total_deposits: i128 = env
            .storage()
            .instance()
            .get(&soroban_sdk::Symbol::new(&env, "total_deposits"))
            .unwrap();
        total_deposits -= amount;

        env.storage().instance().set(
            &soroban_sdk::Symbol::new(&env, "total_deposits"),
            &total_deposits,
        );
        extend_instance(&env);

        token_client(&env).transfer(&env.current_contract_address(), &user, &amount);
    }

    pub fn borrow(env: Env, user: Address, amount: i128) {
        user.require_auth();
        if amount <= 0 {
            panic!("amount must be positive");
        }
        let total_deposits: i128 = env
            .storage()
            .instance()
            .get(&soroban_sdk::Symbol::new(&env, "total_deposits"))
            .unwrap();
        let total_borrows: i128 = env
            .storage()
            .instance()
            .get(&soroban_sdk::Symbol::new(&env, "total_borrows"))
            .unwrap();
        if total_borrows + amount > total_deposits {
            panic!("insufficient liquidity");
        }
        extend_instance(&env);

        let mut position = load_position(&env, &user);
        let limit = max_borrow(position.deposit);
        if position.borrow + amount > limit {
            panic!("exceeds borrow limit");
        }

        position.borrow += amount;
        save_position(&env, &user, &position);

        let new_total_borrows = total_borrows + amount;
        env.storage().instance().set(
            &soroban_sdk::Symbol::new(&env, "total_borrows"),
            &new_total_borrows,
        );
        extend_instance(&env);

        token_client(&env).transfer(&env.current_contract_address(), &user, &amount);
    }

    pub fn repay(env: Env, user: Address, amount: i128) {
        user.require_auth();
        if amount <= 0 {
            panic!("amount must be positive");
        }
        let mut position = load_position(&env, &user);
        let repay_amount = if amount > position.borrow {
            position.borrow
        } else {
            amount
        };
        position.borrow -= repay_amount;
        save_position(&env, &user, &position);

        let mut total_borrows: i128 = env
            .storage()
            .instance()
            .get(&soroban_sdk::Symbol::new(&env, "total_borrows"))
            .unwrap();
        total_borrows -= repay_amount;

        env.storage().instance().set(
            &soroban_sdk::Symbol::new(&env, "total_borrows"),
            &total_borrows,
        );
        extend_instance(&env);

        if repay_amount > 0 {
            token_client(&env).transfer(&user, env.current_contract_address(), &repay_amount);
        }
    }

    pub fn get_utilization(env: Env) -> i128 {
        let total_deposits: i128 = env
            .storage()
            .instance()
            .get(&soroban_sdk::Symbol::new(&env, "total_deposits"))
            .unwrap();
        let total_borrows: i128 = env
            .storage()
            .instance()
            .get(&soroban_sdk::Symbol::new(&env, "total_borrows"))
            .unwrap();
        extend_instance(&env);
        if total_deposits == 0 {
            0
        } else {
            total_borrows.checked_mul(100).expect("overflow") / total_deposits
        }
    }

    pub fn get_borrow_rate(env: Env) -> i128 {
        let utilization = Self::get_utilization(env.clone());
        let base_rate: i128 = env
            .storage()
            .instance()
            .get(&soroban_sdk::Symbol::new(&env, "base_rate"))
            .unwrap();
        let kink_rate: i128 = env
            .storage()
            .instance()
            .get(&soroban_sdk::Symbol::new(&env, "kink_rate"))
            .unwrap();
        let kink_utilization: i128 = env
            .storage()
            .instance()
            .get(&soroban_sdk::Symbol::new(&env, "kink_utilization"))
            .unwrap();
        extend_instance(&env);

        if utilization <= kink_utilization {
            base_rate + (utilization.checked_mul(kink_rate).expect("overflow") / kink_utilization)
        } else {
            let excess_utilization = utilization - kink_utilization;
            base_rate
                + kink_rate
                + (excess_utilization.checked_mul(200).expect("overflow")
                    / (100 - kink_utilization))
        }
    }

    pub fn get_user_position(env: Env, user: Address) -> UserPosition {
        load_position(&env, &user)
    }
}

#[cfg(test)]
mod test;
