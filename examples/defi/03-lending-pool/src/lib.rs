#![cfg_attr(target_family = "wasm", no_std)]
#![allow(deprecated)]

use soroban_sdk::{contract, contractimpl, contracttype, token::TokenClient, Address, Env, Map};

#[derive(Clone)]
#[contracttype]
pub struct UserPosition {
    pub deposit: i128,
    pub borrow: i128,
    pub last_accrual_ledger: u32,
}

#[contract]
pub struct LendingPool;

fn empty_position(env: &Env) -> UserPosition {
    UserPosition {
        deposit: 0,
        borrow: 0,
        last_accrual_ledger: env.ledger().sequence(),
    }
}

fn accrue_interest(env: &Env, position: &mut UserPosition) {
    let current_ledger = env.ledger().sequence();
    if position.borrow > 0 && current_ledger > position.last_accrual_ledger {
        let rate = LendingPool::get_borrow_rate(env.clone());
        let elapsed = (current_ledger - position.last_accrual_ledger) as i128;
        let accrued = position.borrow * rate * elapsed / 10_000;
        position.borrow += accrued;
    }
    position.last_accrual_ledger = current_ledger;
}

fn token_client(env: &Env) -> TokenClient<'_> {
    let token: Address = env
        .storage()
        .instance()
        .get(&soroban_sdk::Symbol::new(env, "token"))
        .unwrap();
    TokenClient::new(env, &token)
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
        env.storage().instance().set(
            &soroban_sdk::Symbol::new(&env, "positions"),
            &Map::<Address, UserPosition>::new(&env),
        );
    }

    pub fn deposit(env: Env, user: Address, amount: i128) {
        user.require_auth();
        if amount <= 0 {
            panic!("amount must be positive");
        }
        let mut positions: Map<Address, UserPosition> = env
            .storage()
            .instance()
            .get(&soroban_sdk::Symbol::new(&env, "positions"))
            .unwrap();
        let mut position = positions
            .get(user.clone())
            .unwrap_or_else(|| empty_position(&env));
        accrue_interest(&env, &mut position);
        position.deposit += amount;
        positions.set(user.clone(), position);

        let mut total_deposits: i128 = env
            .storage()
            .instance()
            .get(&soroban_sdk::Symbol::new(&env, "total_deposits"))
            .unwrap();
        total_deposits += amount;

        env.storage()
            .instance()
            .set(&soroban_sdk::Symbol::new(&env, "positions"), &positions);
        env.storage().instance().set(
            &soroban_sdk::Symbol::new(&env, "total_deposits"),
            &total_deposits,
        );

        token_client(&env).transfer(&user, env.current_contract_address(), &amount);
    }

    pub fn withdraw(env: Env, user: Address, amount: i128) {
        user.require_auth();
        if amount <= 0 {
            panic!("amount must be positive");
        }
        let mut positions: Map<Address, UserPosition> = env
            .storage()
            .instance()
            .get(&soroban_sdk::Symbol::new(&env, "positions"))
            .unwrap();
        let mut position = positions
            .get(user.clone())
            .unwrap_or_else(|| empty_position(&env));
        accrue_interest(&env, &mut position);
        if position.deposit < amount {
            panic!("insufficient deposit");
        }
        position.deposit -= amount;
        let max_borrow = position.deposit * 80 / 100;
        if position.borrow > max_borrow {
            panic!("insufficient collateral remaining");
        }
        positions.set(user.clone(), position);

        let mut total_deposits: i128 = env
            .storage()
            .instance()
            .get(&soroban_sdk::Symbol::new(&env, "total_deposits"))
            .unwrap();
        total_deposits -= amount;

        env.storage()
            .instance()
            .set(&soroban_sdk::Symbol::new(&env, "positions"), &positions);
        env.storage().instance().set(
            &soroban_sdk::Symbol::new(&env, "total_deposits"),
            &total_deposits,
        );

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

        let mut positions: Map<Address, UserPosition> = env
            .storage()
            .instance()
            .get(&soroban_sdk::Symbol::new(&env, "positions"))
            .unwrap();
        let mut position = positions
            .get(user.clone())
            .unwrap_or_else(|| empty_position(&env));
        accrue_interest(&env, &mut position);
        let max_borrow = position.deposit * 80 / 100;
        if position.borrow + amount > max_borrow {
            panic!("exceeds borrow limit");
        }

        position.borrow += amount;
        positions.set(user.clone(), position);

        let new_total_borrows = total_borrows + amount;
        env.storage()
            .instance()
            .set(&soroban_sdk::Symbol::new(&env, "positions"), &positions);
        env.storage().instance().set(
            &soroban_sdk::Symbol::new(&env, "total_borrows"),
            &new_total_borrows,
        );

        token_client(&env).transfer(&env.current_contract_address(), &user, &amount);
    }

    pub fn repay(env: Env, user: Address, amount: i128) {
        user.require_auth();
        if amount <= 0 {
            panic!("amount must be positive");
        }
        let mut positions: Map<Address, UserPosition> = env
            .storage()
            .instance()
            .get(&soroban_sdk::Symbol::new(&env, "positions"))
            .unwrap();
        let mut position = positions
            .get(user.clone())
            .unwrap_or_else(|| empty_position(&env));
        accrue_interest(&env, &mut position);
        let repay_amount = if amount > position.borrow {
            position.borrow
        } else {
            amount
        };
        position.borrow -= repay_amount;
        positions.set(user.clone(), position);

        let mut total_borrows: i128 = env
            .storage()
            .instance()
            .get(&soroban_sdk::Symbol::new(&env, "total_borrows"))
            .unwrap();
        total_borrows -= repay_amount;

        env.storage()
            .instance()
            .set(&soroban_sdk::Symbol::new(&env, "positions"), &positions);
        env.storage().instance().set(
            &soroban_sdk::Symbol::new(&env, "total_borrows"),
            &total_borrows,
        );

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
        if total_deposits == 0 {
            0
        } else {
            total_borrows * 100 / total_deposits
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

        if utilization <= kink_utilization {
            base_rate + (utilization * kink_rate / kink_utilization)
        } else {
            let excess_utilization = utilization - kink_utilization;
            base_rate + kink_rate + (excess_utilization * 200 / (100 - kink_utilization))
        }
    }

    pub fn get_user_position(env: Env, user: Address) -> UserPosition {
        let positions: Map<Address, UserPosition> = env
            .storage()
            .instance()
            .get(&soroban_sdk::Symbol::new(&env, "positions"))
            .unwrap();
        positions.get(user).unwrap_or_else(|| empty_position(&env))
    }
}

#[cfg(test)]
mod test;
