#![cfg_attr(target_family = "wasm", no_std)]
#![allow(deprecated)]

use soroban_sdk::{
    contract, contracterror, contractimpl, contracttype, token::TokenClient, Address, Env, Map,
};

#[contracterror]
#[derive(Copy, Clone, Debug, Eq, PartialEq, PartialOrd, Ord)]
#[repr(u32)]
pub enum Error {
    AlreadyInitialized = 1,
    NotInitialized = 2,
    AmountMustBePositive = 3,
    InsufficientDeposit = 4,
    InsufficientCollateral = 5,
    InsufficientLiquidity = 6,
    ExceedsBorrowLimit = 7,
    ArithmeticOverflow = 8,
}

#[derive(Clone)]
#[contracttype]
pub struct UserPosition {
    pub deposit: i128,
    pub borrow: i128,
}

#[contract]
pub struct LendingPool;

fn token_client(env: &Env) -> Result<TokenClient<'_>, Error> {
    let token: Address = env
        .storage()
        .instance()
        .get(&soroban_sdk::Symbol::new(env, "token"))
        .ok_or(Error::NotInitialized)?;
    Ok(TokenClient::new(env, &token))
}

#[contractimpl]
impl LendingPool {
    pub fn initialize(
        env: Env,
        token: Address,
        base_rate: i128,
        kink_rate: i128,
        kink_utilization: i128,
    ) -> Result<(), Error> {
        if env
            .storage()
            .instance()
            .has(&soroban_sdk::Symbol::new(&env, "total_deposits"))
        {
            return Err(Error::AlreadyInitialized);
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
        Ok(())
    }

    pub fn deposit(env: Env, user: Address, amount: i128) -> Result<(), Error> {
        user.require_auth();
        if amount <= 0 {
            return Err(Error::AmountMustBePositive);
        }
        let mut positions: Map<Address, UserPosition> = env
            .storage()
            .instance()
            .get(&soroban_sdk::Symbol::new(&env, "positions"))
            .ok_or(Error::NotInitialized)?;
        let mut position = positions.get(user.clone()).unwrap_or(UserPosition {
            deposit: 0,
            borrow: 0,
        });
        position.deposit = position
            .deposit
            .checked_add(amount)
            .ok_or(Error::ArithmeticOverflow)?;
        positions.set(user.clone(), position);

        let mut total_deposits: i128 = env
            .storage()
            .instance()
            .get(&soroban_sdk::Symbol::new(&env, "total_deposits"))
            .ok_or(Error::NotInitialized)?;
        total_deposits = total_deposits
            .checked_add(amount)
            .ok_or(Error::ArithmeticOverflow)?;

        env.storage()
            .instance()
            .set(&soroban_sdk::Symbol::new(&env, "positions"), &positions);
        env.storage().instance().set(
            &soroban_sdk::Symbol::new(&env, "total_deposits"),
            &total_deposits,
        );

        token_client(&env)?.transfer(&user, env.current_contract_address(), &amount);
        Ok(())
    }

    pub fn withdraw(env: Env, user: Address, amount: i128) -> Result<(), Error> {
        user.require_auth();
        if amount <= 0 {
            return Err(Error::AmountMustBePositive);
        }
        let mut positions: Map<Address, UserPosition> = env
            .storage()
            .instance()
            .get(&soroban_sdk::Symbol::new(&env, "positions"))
            .ok_or(Error::NotInitialized)?;
        let mut position = positions.get(user.clone()).unwrap_or(UserPosition {
            deposit: 0,
            borrow: 0,
        });
        if position.deposit < amount {
            return Err(Error::InsufficientDeposit);
        }
        position.deposit -= amount;
        let max_borrow = position.deposit * 80 / 100;
        if position.borrow > max_borrow {
            return Err(Error::InsufficientCollateral);
        }
        positions.set(user.clone(), position);

        let mut total_deposits: i128 = env
            .storage()
            .instance()
            .get(&soroban_sdk::Symbol::new(&env, "total_deposits"))
            .ok_or(Error::NotInitialized)?;
        total_deposits -= amount;

        env.storage()
            .instance()
            .set(&soroban_sdk::Symbol::new(&env, "positions"), &positions);
        env.storage().instance().set(
            &soroban_sdk::Symbol::new(&env, "total_deposits"),
            &total_deposits,
        );

        token_client(&env)?.transfer(&env.current_contract_address(), &user, &amount);
        Ok(())
    }

    pub fn borrow(env: Env, user: Address, amount: i128) -> Result<(), Error> {
        user.require_auth();
        if amount <= 0 {
            return Err(Error::AmountMustBePositive);
        }
        let total_deposits: i128 = env
            .storage()
            .instance()
            .get(&soroban_sdk::Symbol::new(&env, "total_deposits"))
            .ok_or(Error::NotInitialized)?;
        let total_borrows: i128 = env
            .storage()
            .instance()
            .get(&soroban_sdk::Symbol::new(&env, "total_borrows"))
            .ok_or(Error::NotInitialized)?;
        let new_total_borrows = total_borrows
            .checked_add(amount)
            .ok_or(Error::ArithmeticOverflow)?;
        if new_total_borrows > total_deposits {
            return Err(Error::InsufficientLiquidity);
        }

        let mut positions: Map<Address, UserPosition> = env
            .storage()
            .instance()
            .get(&soroban_sdk::Symbol::new(&env, "positions"))
            .ok_or(Error::NotInitialized)?;
        let mut position = positions.get(user.clone()).unwrap_or(UserPosition {
            deposit: 0,
            borrow: 0,
        });
        let max_borrow = position.deposit * 80 / 100;
        let next_borrow = position
            .borrow
            .checked_add(amount)
            .ok_or(Error::ArithmeticOverflow)?;
        if next_borrow > max_borrow {
            return Err(Error::ExceedsBorrowLimit);
        }

        position.borrow = next_borrow;
        positions.set(user.clone(), position);

        env.storage()
            .instance()
            .set(&soroban_sdk::Symbol::new(&env, "positions"), &positions);
        env.storage().instance().set(
            &soroban_sdk::Symbol::new(&env, "total_borrows"),
            &new_total_borrows,
        );

        token_client(&env)?.transfer(&env.current_contract_address(), &user, &amount);
        Ok(())
    }

    pub fn repay(env: Env, user: Address, amount: i128) -> Result<(), Error> {
        user.require_auth();
        if amount <= 0 {
            return Err(Error::AmountMustBePositive);
        }
        let mut positions: Map<Address, UserPosition> = env
            .storage()
            .instance()
            .get(&soroban_sdk::Symbol::new(&env, "positions"))
            .ok_or(Error::NotInitialized)?;
        let mut position = positions.get(user.clone()).unwrap_or(UserPosition {
            deposit: 0,
            borrow: 0,
        });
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
            .ok_or(Error::NotInitialized)?;
        total_borrows -= repay_amount;

        env.storage()
            .instance()
            .set(&soroban_sdk::Symbol::new(&env, "positions"), &positions);
        env.storage().instance().set(
            &soroban_sdk::Symbol::new(&env, "total_borrows"),
            &total_borrows,
        );

        if repay_amount > 0 {
            token_client(&env)?.transfer(&user, env.current_contract_address(), &repay_amount);
        }
        Ok(())
    }

    pub fn get_utilization(env: Env) -> Result<i128, Error> {
        let total_deposits: i128 = env
            .storage()
            .instance()
            .get(&soroban_sdk::Symbol::new(&env, "total_deposits"))
            .ok_or(Error::NotInitialized)?;
        let total_borrows: i128 = env
            .storage()
            .instance()
            .get(&soroban_sdk::Symbol::new(&env, "total_borrows"))
            .ok_or(Error::NotInitialized)?;
        if total_deposits == 0 {
            Ok(0)
        } else {
            Ok(total_borrows * 100 / total_deposits)
        }
    }

    pub fn get_borrow_rate(env: Env) -> Result<i128, Error> {
        let utilization = Self::get_utilization(env.clone())?;
        let base_rate: i128 = env
            .storage()
            .instance()
            .get(&soroban_sdk::Symbol::new(&env, "base_rate"))
            .ok_or(Error::NotInitialized)?;
        let kink_rate: i128 = env
            .storage()
            .instance()
            .get(&soroban_sdk::Symbol::new(&env, "kink_rate"))
            .ok_or(Error::NotInitialized)?;
        let kink_utilization: i128 = env
            .storage()
            .instance()
            .get(&soroban_sdk::Symbol::new(&env, "kink_utilization"))
            .ok_or(Error::NotInitialized)?;

        if utilization <= kink_utilization {
            Ok(base_rate + (utilization * kink_rate / kink_utilization))
        } else {
            let excess_utilization = utilization - kink_utilization;
            Ok(base_rate + kink_rate + (excess_utilization * kink_rate / (100 - kink_utilization)))
        }
    }

    pub fn get_user_position(env: Env, user: Address) -> Result<UserPosition, Error> {
        let positions: Map<Address, UserPosition> = env
            .storage()
            .instance()
            .get(&soroban_sdk::Symbol::new(&env, "positions"))
            .ok_or(Error::NotInitialized)?;
        Ok(positions.get(user).unwrap_or(UserPosition {
            deposit: 0,
            borrow: 0,
        }))
    }

    pub fn get_total_deposits(env: Env) -> Result<i128, Error> {
        env.storage()
            .instance()
            .get(&soroban_sdk::Symbol::new(&env, "total_deposits"))
            .ok_or(Error::NotInitialized)
    }

    pub fn get_total_borrows(env: Env) -> Result<i128, Error> {
        env.storage()
            .instance()
            .get(&soroban_sdk::Symbol::new(&env, "total_borrows"))
            .ok_or(Error::NotInitialized)
    }
}

#[cfg(test)]
mod test;
